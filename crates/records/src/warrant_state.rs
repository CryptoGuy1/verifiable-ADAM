use crate::{Request, Trust, canonical, warrant::*};
use rand_core::{OsRng, RngCore};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct State {
    version: u16,
    next_counter: u64,
    latest_time_ms: u64,
    pending: BTreeMap<u64, Challenge>,
    used_events: BTreeSet<String>,
    event_records: BTreeMap<String, String>,
    nonce_events: BTreeMap<String, String>,
    source_sequences: BTreeMap<String, u64>,
    active_configuration: Option<String>,
}
struct Lock {
    path: PathBuf,
    release: bool,
}
impl Drop for Lock {
    fn drop(&mut self) {
        if self.release {
            let _ = fs::remove_file(&self.path);
        }
    }
}
pub struct Verifier {
    directory: PathBuf,
}
impl Verifier {
    pub fn open(path: &Path) -> Result<Self, String> {
        fs::create_dir_all(path).map_err(|e| e.to_string())?;
        Ok(Self {
            directory: path.into(),
        })
    }
    fn transaction<T>(
        &self,
        now: u64,
        action: impl FnOnce(&mut State) -> Result<T, String>,
    ) -> Result<T, String> {
        self.transaction_with_observation(now, action, None)
            .map(|(result, _)| result)
    }
    fn transaction_with_observation<T>(
        &self,
        now: u64,
        action: impl FnOnce(&mut State) -> Result<T, String>,
        final_observation: Option<(&dyn veri_adam_decision::Clock, u64)>,
    ) -> Result<(T, u64), String> {
        let lock = self.directory.join("reuse-state.lock");
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&lock)
            .map_err(|e| {
                format!("exclusive reuse state unavailable; no unsafe lock recovery: {e}")
            })?;
        let mut lock = Lock {
            path: lock,
            release: true,
        };
        let state_path = self.directory.join("reuse-state.json");
        let mut state: State = if state_path.exists() {
            if fs::metadata(&state_path).map_err(|e| e.to_string())?.len() > 16_000_000 {
                return Err("reuse state exceeds bounded local pilot storage".into());
            }
            serde_json::from_slice(&fs::read(&state_path).map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?
        } else {
            State {
                version: 2,
                ..State::default()
            }
        };
        if state.version != 2 || now < state.latest_time_ms {
            return Err("reuse state version/time rollback".into());
        }
        lock.release = false;
        let mut result = action(&mut state);
        state.latest_time_ms = state.latest_time_ms.max(now);
        self.persist(&state)?;
        if result.is_ok()
            && let Some((clock, expiry)) = final_observation
        {
            let completed = clock.now_ms();
            let previous = state.latest_time_ms;
            state.latest_time_ms = previous.max(completed);
            if completed < previous || completed >= expiry {
                result = Err(
                    "warrant expired or clock changed during durable replay-state commit".into(),
                );
            }
            if state.latest_time_ms != previous {
                self.persist(&state)?;
            }
        }
        lock.release = true;
        result.map(|value| (value, state.latest_time_ms))
    }
    fn persist(&self, state: &State) -> Result<(), String> {
        let mut random = [0u8; 16];
        OsRng.fill_bytes(&mut random);
        let temp = self
            .directory
            .join(format!("state-{}.tmp", hex::encode(random)));
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)
            .map_err(|e| e.to_string())?;
        f.write_all(&serde_json::to_vec(state).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        f.sync_all().map_err(|e| e.to_string())?;
        fs::rename(temp, self.directory.join("reuse-state.json")).map_err(|e| e.to_string())?;
        File::open(&self.directory)
            .and_then(|f| f.sync_all())
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    pub fn activate(
        &self,
        envelope: &crate::Signed<Envelope>,
        trust: &Trust,
        now: u64,
    ) -> Result<(), String> {
        super::warrant::check_envelope(envelope, trust)?;
        if now < envelope.payload.valid_from_ms || now >= envelope.payload.expires_at_ms {
            return Err("cannot activate an invalid-time envelope".into());
        }
        self.transaction(now, |s| {
            let id = active_config_id(trust, envelope);
            if s.active_configuration.as_ref() != Some(&id) {
                s.pending.clear();
                s.active_configuration = Some(id);
            }
            Ok(())
        })
    }
    pub fn challenge(
        &self,
        recipient: &str,
        registration_id: &str,
        current: &crate::Context,
        now: u64,
        expiry: u64,
    ) -> Result<Challenge, String> {
        crate::identifier(recipient)?;
        crate::decode::<32>(registration_id)?;
        current.validate()?;
        if expiry <= now || current.started_at_ms > now {
            return Err("invalid challenge deadline/context".into());
        }
        self.transaction(now, |s| {
            if s.active_configuration.is_none() {
                return Err("no trusted active envelope configuration".into());
            }
            s.pending.retain(|_, c| now < c.expires_at_ms);
            if s.pending.len() >= 1024 || s.used_events.len() >= 100_000 {
                return Err("bounded replay-state capacity exhausted".into());
            }
            let mut nonce = [0u8; 32];
            OsRng.fill_bytes(&mut nonce);
            let c = Challenge {
                recipient: recipient.into(),
                nonce: hex::encode(nonce),
                counter: s.next_counter,
                current: current.clone(),
                registration_id: registration_id.into(),
                expires_at_ms: expiry,
            };
            s.next_counter = s
                .next_counter
                .checked_add(1)
                .ok_or("challenge counter exhausted")?;
            s.pending.insert(c.counter, c.clone());
            Ok(c)
        })
    }
    pub fn accept(&self, e: &Evidence, t: &Trust, q: &Request) -> Result<Advisory, String> {
        struct ElapsedClock {
            start: std::time::Instant,
            base: u64,
        }
        impl veri_adam_decision::Clock for ElapsedClock {
            fn now_ms(&self) -> u64 {
                self.base
                    .saturating_add(self.start.elapsed().as_millis() as u64)
            }
        }
        self.accept_with_clock(
            e,
            t,
            q,
            &ElapsedClock {
                start: std::time::Instant::now(),
                base: q.now_ms,
            },
        )
    }
    pub fn accept_with_clock(
        &self,
        e: &Evidence,
        t: &Trust,
        q: &Request,
        clock: &dyn veri_adam_decision::Clock,
    ) -> Result<Advisory, String> {
        let started = clock.now_ms();
        if started < q.now_ms {
            return Err("trusted verifier clock rollback".into());
        }
        let mut current = q.clone();
        current.now_ms = started;
        self.transaction_with_observation(
            started,
            |s| {
                if s.active_configuration.as_ref() != Some(&active_config_id(t, &e.envelope)) {
                    return Err("trusted active envelope/configuration changed".into());
                }
                let c = &e.warrant.statement.challenge;
                if s.pending.get(&c.counter) != Some(c) {
                    return Err("unknown/replayed/mutated relying-party challenge".into());
                }
                let event = canonical::id(
                    "reuse-consumed-event",
                    &(&q.context.session_id, &q.context.event_id),
                );
                let nonce = canonical::id(
                    "reuse-consumed-nonce",
                    &(&q.context.session_id, &q.context.nonce),
                );
                if s.used_events.contains(&event) || s.used_events.contains(&nonce) {
                    return Err("cross-event nonce or event replay".into());
                }
                let prior = &e.prior.proposal.payload.context;
                let prior_event = canonical::id(
                    "reuse-consumed-event",
                    &(&prior.session_id, &prior.event_id),
                );
                let prior_nonce =
                    canonical::id("reuse-consumed-nonce", &(&prior.session_id, &prior.nonce));
                let prior_record = record_id(&e.prior);
                if s.nonce_events
                    .get(&prior_nonce)
                    .is_some_and(|id| id != &prior_event)
                    || s.event_records
                        .get(&prior_event)
                        .is_some_and(|id| id != &prior_record)
                {
                    return Err(
                        "historical nonce/event identity conflicts with observed record".into(),
                    );
                }
                for o in e
                    .current
                    .observations
                    .iter()
                    .filter(|o| o.payload.purpose == crate::Purpose::Fusion)
                {
                    let sequence = o.payload.sequence.ok_or("missing source sequence")?;
                    if s.source_sequences
                        .get(&o.payload.source_id)
                        .is_some_and(|old| sequence <= *old)
                    {
                        return Err("consumed source sequence replay".into());
                    }
                }
                let result = super::warrant::verify(e, t, &current)?;
                let completed = clock.now_ms();
                s.latest_time_ms = s.latest_time_ms.max(completed);
                if completed < started || completed >= e.warrant.statement.expires_at_ms {
                    return Err("warrant expired or clock changed during proof verification".into());
                }
                s.pending.remove(&c.counter);
                s.nonce_events.insert(nonce.clone(), event.clone());
                s.nonce_events
                    .insert(prior_nonce.clone(), prior_event.clone());
                s.event_records.insert(event.clone(), record_id(&e.current));
                s.event_records.insert(prior_event.clone(), prior_record);
                s.used_events
                    .extend([event, nonce, prior_event, prior_nonce]);
                for o in e
                    .current
                    .observations
                    .iter()
                    .filter(|o| o.payload.purpose == crate::Purpose::Fusion)
                {
                    s.source_sequences
                        .insert(o.payload.source_id.clone(), o.payload.sequence.unwrap());
                }
                Ok(result)
            },
            Some((clock, e.warrant.statement.expires_at_ms)),
        )
        .map(|(mut report, checked_at_ms)| {
            report.checked_at_ms = checked_at_ms;
            report
        })
    }
}

pub struct OrdinaryVerifier {
    pub verifier: Verifier,
    prior_index: BTreeMap<String, crate::Record>,
}
impl OrdinaryVerifier {
    pub fn open(path: &Path) -> Result<Self, String> {
        Ok(Self {
            verifier: Verifier::open(path)?,
            prior_index: BTreeMap::new(),
        })
    }
    pub fn accept(&mut self, e: &Evidence, t: &Trust, q: &Request) -> Result<Advisory, String> {
        let id = record_id(&e.prior);
        let mut entry = e.clone();
        if let Some(prior) = self.prior_index.get(&id) {
            entry.prior = prior.clone();
        }
        let report = self.verifier.accept(&entry, t, q)?;
        if self.prior_index.len() >= 128 {
            self.prior_index.pop_first();
        }
        self.prior_index.insert(id, e.prior.clone());
        Ok(report)
    }
}
