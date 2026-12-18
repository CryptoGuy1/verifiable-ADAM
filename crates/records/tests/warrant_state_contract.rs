use std::{cell::Cell, collections::BTreeMap, path::PathBuf};
use veri_adam_decision::{calibration::calibrate, fixtures, reasoner::RuleReasoner, *};
use veri_adam_records::{warrant::*, warrant_state::Verifier, *};

struct Script {
    samples: [u64; 3],
    index: Cell<usize>,
}
impl Script {
    fn new(samples: [u64; 3]) -> Self {
        Self {
            samples,
            index: Cell::new(0),
        }
    }
}
impl Clock for Script {
    fn now_ms(&self) -> u64 {
        let i = self.index.get();
        self.index.set(i + 1);
        self.samples[i.min(2)]
    }
}
struct Round {
    record: Record,
    disclosure: Disclosure,
    request: Request,
}
struct Fixture {
    trust: Trust,
    keys: Keyring,
    envelope: Signed<Envelope>,
    path: PathBuf,
    verifier: Verifier,
}
impl Fixture {
    fn new() -> Self {
        static NEXT_DIRECTORY: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let (keys, registry) = Keyring::local().unwrap();
        let trust = Trust {
            registry,
            policy: fixtures::exact_policy(),
            calibration: calibrate(&fixtures::calibration_data()).unwrap(),
            voters: BTreeMap::from([
                (VotingRole::Sensor, "sensor-role".into()),
                (VotingRole::Aggregator, "aggregator-role".into()),
                (VotingRole::Decision, "decision-role".into()),
            ]),
            coordinator: "coordinator".into(),
        };
        let envelope = register_envelope(&trust, &keys, [1, 1], 9000, 39000).unwrap();
        let path = std::env::temp_dir().join(format!(
            "veri-adam-state-contract-{}-{}-{}",
            std::process::id(),
            NEXT_DIRECTORY.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let verifier = Verifier::open(&path).unwrap();
        verifier.activate(&envelope, &trust, 11000).unwrap();
        Self {
            trust,
            keys,
            envelope,
            path,
            verifier,
        }
    }
    fn round(&self, name: &str, at: u64, nonce: Option<String>) -> Round {
        let mut event = fixtures::event(name, at, &[("sensor-a", 600), ("sensor-b", 620)]);
        if let Some(nonce) = nonce {
            event.nonce = nonce;
        }
        let stage = DecisionEngine::new()
            .evaluate(
                &event,
                &self.trust.policy,
                &self.trust.calibration,
                &mut RuleReasoner { confidence: 0.8 },
                &Script::new([at; 3]),
            )
            .unwrap();
        let (record, disclosure) = attest(&event, &stage, &self.trust, &self.keys).unwrap();
        let request = Request {
            context: Context::from(&event),
            now_ms: at,
            current: true,
            heads: record
                .observations
                .iter()
                .filter(|o| o.payload.purpose == Purpose::Fusion)
                .map(|o| {
                    (
                        o.payload.source_id.clone(),
                        canonical::id("observation", &o.payload),
                    )
                })
                .collect(),
        };
        assert!(
            checker::check(&record, Some(&disclosure), &self.trust, &request)
                .outcome
                .starts_with("verified_")
        );
        Round {
            record,
            disclosure,
            request,
        }
    }
    fn packet(&self, prior: &Round, current: &Round) -> Evidence {
        let registration = register(
            &prior.record,
            &prior.disclosure,
            &self.trust,
            &self.keys,
            &self.envelope,
            &prior.request,
        )
        .unwrap();
        let challenge = self
            .verifier
            .challenge(
                "local-contract-fixture",
                &registration_id(&registration),
                &current.request.context,
                current.request.now_ms,
                38000,
            )
            .unwrap();
        prove(
            (&prior.record, &prior.disclosure),
            (&current.record, &current.disclosure),
            &self.trust,
            &self.envelope,
            &registration,
            &challenge,
            &current.request,
        )
        .unwrap()
    }
    fn accept(&self, evidence: &Evidence, current: &Round) -> Result<Advisory, String> {
        self.verifier.accept_with_clock(
            evidence,
            &self.trust,
            &current.request,
            &Script::new([current.request.now_ms; 3]),
        )
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.path).unwrap();
    }
}

#[test]
fn historical_nonce_identity_and_legitimate_references_survive_restart() {
    let f = Fixture::new();
    let a = f.round("state-a", 10000, None);
    let b = f.round("state-b", 11000, None);
    f.accept(&f.packet(&a, &b), &b).unwrap();
    let c = f.round("state-c", 14000, Some(b.request.context.nonce.clone()));
    let d = f.round("state-d", 15000, None);
    let alias = f.packet(&c, &d);
    let reopened = Verifier::open(&f.path).unwrap();
    assert!(
        reopened
            .accept_with_clock(&alias, &f.trust, &d.request, &Script::new([15000; 3]))
            .unwrap_err()
            .contains("historical nonce/event identity")
    );
    let e = f.round("state-e", 16000, None);
    f.accept(&f.packet(&a, &e), &e).unwrap();
    let next = f.round("state-next", 17000, None);
    let chain = f.packet(&e, &next);
    let report = reopened
        .accept_with_clock(&chain, &f.trust, &next.request, &Script::new([17000; 3]))
        .unwrap();
    assert!(!report.action_released && !report.full_decision_processing_verified);
    let changed = f.round("state-a", 17500, Some(a.request.context.nonce.clone()));
    let later = f.round("state-later", 18000, None);
    assert!(
        f.accept(&f.packet(&changed, &later), &later)
            .unwrap_err()
            .contains("historical nonce/event identity")
    );
}

#[test]
fn final_clock_observation_is_durable_for_success_and_expiry() {
    let f = Fixture::new();
    let a = f.round("clock-a", 10000, None);
    let b = f.round("clock-b", 11000, None);
    let evidence = f.packet(&a, &b);
    let initial = std::fs::read(f.path.join("reuse-state.json")).unwrap();
    for (final_time, succeeds, watermark) in [
        (13000, true, 13000),
        (
            evidence.warrant.statement.expires_at_ms,
            false,
            evidence.warrant.statement.expires_at_ms,
        ),
        (11500, false, 12000),
    ] {
        std::fs::write(f.path.join("reuse-state.json"), &initial).unwrap();
        let outcome = f.verifier.accept_with_clock(
            &evidence,
            &f.trust,
            &b.request,
            &Script::new([11000, 12000, final_time]),
        );
        if succeeds {
            let report = outcome.unwrap();
            assert_eq!(report.checked_at_ms, final_time);
            assert_eq!(
                report.expires_at_ms,
                evidence.warrant.statement.expires_at_ms
            );
            assert_eq!(report.validity, "recorded-check-instant-only");
            assert!(report.requires_currentness_and_authorization_before_use);
            assert!(!report.action_released && !report.full_decision_processing_verified);
            let serialized = serde_json::to_value(&report).unwrap();
            assert_eq!(serialized["checked_at_ms"], final_time);
            assert_eq!(serialized["expires_at_ms"], report.expires_at_ms);
            let fields: std::collections::BTreeSet<_> = serialized
                .as_object()
                .unwrap()
                .keys()
                .map(String::as_str)
                .collect();
            assert_eq!(
                fields,
                [
                    "validity",
                    "checked_at_ms",
                    "expires_at_ms",
                    "requires_currentness_and_authorization_before_use",
                    "projection",
                    "authenticated_current_crew",
                    "full_decision_processing_verified",
                    "action_released",
                ]
                .into_iter()
                .collect()
            );
        } else {
            assert!(
                outcome
                    .unwrap_err()
                    .contains("during durable replay-state commit")
            );
        }
        let state: serde_json::Value =
            serde_json::from_slice(&std::fs::read(f.path.join("reuse-state.json")).unwrap())
                .unwrap();
        assert_eq!(state["latest_time_ms"], watermark);
        let reopened = Verifier::open(&f.path).unwrap();
        for verifier in [&f.verifier, &reopened] {
            assert!(
                verifier
                    .challenge(
                        "local-contract-fixture",
                        &evidence.warrant.statement.challenge.registration_id,
                        &b.request.context,
                        watermark - 1,
                        watermark + 1000,
                    )
                    .unwrap_err()
                    .contains("rollback")
            );
            assert!(
                verifier
                    .challenge(
                        "local-contract-fixture",
                        &evidence.warrant.statement.challenge.registration_id,
                        &b.request.context,
                        watermark,
                        watermark + 1000,
                    )
                    .is_ok()
            );
        }
        let mut used = b.request.clone();
        used.now_ms = watermark;
        assert!(
            reopened
                .accept_with_clock(&evidence, &f.trust, &used, &Script::new([watermark; 3]))
                .unwrap_err()
                .contains("replayed")
        );
    }
}

#[test]
fn final_watermark_write_failure_leaves_consumption_locked() {
    let f = Fixture::new();
    let a = f.round("storage-a", 10000, None);
    let b = f.round("storage-b", 11000, None);
    let evidence = f.packet(&a, &b);
    struct StorageFailure {
        directory: PathBuf,
        clock: Script,
    }
    impl Clock for StorageFailure {
        fn now_ms(&self) -> u64 {
            let now = self.clock.now_ms();
            if self.clock.index.get() == 3 {
                assert!(self.directory.join("reuse-state.lock").exists());
                let path = self.directory.join("reuse-state.json");
                let state: serde_json::Value =
                    serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
                assert_eq!(state["latest_time_ms"], 12000);
                assert!(state["pending"].as_object().unwrap().is_empty());
                assert!(!state["used_events"].as_array().unwrap().is_empty());
                std::fs::rename(&path, self.directory.join("consumed-state.json")).unwrap();
                std::fs::create_dir(path).unwrap();
            }
            now
        }
    }
    let clock = StorageFailure {
        directory: f.path.clone(),
        clock: Script::new([11000, 12000, 13000]),
    };
    assert!(
        f.verifier
            .accept_with_clock(&evidence, &f.trust, &b.request, &clock)
            .is_err()
    );
    assert_eq!(clock.clock.index.get(), 3);
    std::fs::remove_dir(f.path.join("reuse-state.json")).unwrap();
    std::fs::rename(
        f.path.join("consumed-state.json"),
        f.path.join("reuse-state.json"),
    )
    .unwrap();
    assert!(f.path.join("reuse-state.lock").exists());
    assert!(
        Verifier::open(&f.path)
            .unwrap()
            .challenge(
                "local-contract-fixture",
                &evidence.warrant.statement.challenge.registration_id,
                &b.request.context,
                12500,
                38000,
            )
            .unwrap_err()
            .contains("exclusive reuse state")
    );
}

#[test]
fn legacy_unpaired_state_is_refused_without_erasing_history() {
    let f = Fixture::new();
    let path = f.path.join("reuse-state.json");
    let mut legacy: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    let fields = legacy.as_object_mut().unwrap();
    fields.insert("version".into(), 1.into());
    fields.remove("event_records");
    fields.remove("nonce_events");
    fields.insert("used_events".into(), serde_json::json!(["ab".repeat(32)]));
    let bytes = serde_json::to_vec(&legacy).unwrap();
    std::fs::write(&path, &bytes).unwrap();
    assert!(f.verifier.activate(&f.envelope, &f.trust, 11000).is_err());
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}

#[test]
fn old_return_time_guarantee_fails_while_authorized_check_time_contract_holds() {
    let f = Fixture::new();
    let a = f.round("check-time-boundary-a", 10000, None);
    let b = f.round("check-time-boundary-b", 11000, None);
    let evidence = f.packet(&a, &b);
    let path = f.path.join("reuse-state.json");
    let mut state: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    let mut used = state["used_events"].as_array().unwrap().clone();
    for i in 0..20000u64 {
        let event = format!("{i:064x}");
        let nonce = format!("{:064x}", i + 100000);
        state["event_records"][&event] = serde_json::json!(format!("{:064x}", i + 200000));
        state["nonce_events"][&nonce] = serde_json::json!(event.clone());
        used.extend([event.into(), nonce.into()]);
    }
    state["used_events"] = used.into();
    let bytes = serde_json::to_vec(&state).unwrap();
    assert!(bytes.len() < 16_000_000);
    std::fs::write(&path, bytes).unwrap();
    struct NearExpiry {
        index: Cell<usize>,
        final_sample: Cell<Option<std::time::Instant>>,
        expiry: u64,
    }
    impl Clock for NearExpiry {
        fn now_ms(&self) -> u64 {
            let i = self.index.get();
            self.index.set(i + 1);
            match i {
                0 => 11000,
                1 => 11200,
                2 => {
                    self.final_sample.set(Some(std::time::Instant::now()));
                    self.expiry - 1
                }
                _ => {
                    self.expiry - 1 + self.final_sample.get().unwrap().elapsed().as_millis() as u64
                }
            }
        }
    }
    let clock = NearExpiry {
        index: Cell::new(0),
        final_sample: Cell::new(None),
        expiry: evidence.warrant.statement.expires_at_ms,
    };
    let report = f
        .verifier
        .accept_with_clock(&evidence, &f.trust, &b.request, &clock)
        .unwrap();
    let elapsed_at_return_ms = clock.final_sample.get().unwrap().elapsed().as_millis();
    assert_eq!(clock.index.get(), 3);
    assert!(
        elapsed_at_return_ms >= 1,
        "synthetic state-size fixture did not cross expiry"
    );
    let return_time_lower_bound = clock.expiry - 1 + elapsed_at_return_ms as u64;
    let old_return_time_guarantee_holds = return_time_lower_bound < report.expires_at_ms;
    assert!(!old_return_time_guarantee_holds);
    assert_eq!(report.validity, "recorded-check-instant-only");
    assert_eq!(report.checked_at_ms, clock.expiry - 1);
    assert!(report.checked_at_ms < report.expires_at_ms);
    assert!(report.requires_currentness_and_authorization_before_use);
    assert!(!report.action_released && !report.full_decision_processing_verified);
    let durable: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(durable["latest_time_ms"], report.checked_at_ms);
    println!(
        "OLD_RETURN_TIME_GUARANTEE=false; AUTHORIZED_CHECK_TIME_CONTRACT=true; checked_at_ms={}; expires_at_ms={}; return_time_lower_bound={return_time_lower_bound}; elapsed_after_sample_ms={elapsed_at_return_ms}; seeded_association_pairs=20000 (synthetic state-size fixture, not authenticated executions)",
        report.checked_at_ms, report.expires_at_ms
    );
}
