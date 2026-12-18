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
            "veri-adam-state-contract-{}-{}",
            std::process::id(),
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
            assert!(outcome.is_ok());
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
