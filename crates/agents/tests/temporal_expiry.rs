use serde_json::{Value, json};
use std::{cell::Cell, collections::BTreeMap, fs, path::Path};
use veri_adam_agents::weighted::Runtime;
use veri_adam_decision::{calibration::calibrate, fixtures, reasoner::RuleReasoner, *};
use veri_adam_records::{warrant, warrant_state::Verifier, *};

struct CheckClock {
    samples: [u64; 3],
    index: Cell<usize>,
}

impl Clock for CheckClock {
    fn now_ms(&self) -> u64 {
        let i = self.index.get();
        self.index.set(i + 1);
        self.samples[i]
    }
}

fn state(dir: &Path) -> Value {
    serde_json::from_slice(&fs::read(dir.join("reuse-state.json")).unwrap()).unwrap()
}

#[test]
fn prior_temporal_observation_limits_v3_advisory_at_the_final_check() {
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
    let mut runtime = Runtime::new(
        trust.clone(),
        keys,
        Box::new(RuleReasoner { confidence: 0.8 }),
    )
    .unwrap();
    let mut round = |name: &str, start: u64, a, b, mean: f64, dispersion: f64| {
        let mut event = fixtures::event(name, start, &[("sensor-a", a), ("sensor-b", b)]);
        event.temporal_window.push(PastReading {
            evidence_id: format!("prior-{name}"),
            source_id: "sensor-a".into(),
            captured_at_ms: start - 5000,
            co2_ppm: 600,
        });
        let round = runtime.round(event, false).unwrap();
        let stage = round.stage.as_ref().unwrap();
        let fusion = stage.fusion.as_ref().unwrap();
        assert!((fusion.fused_ppm - mean).abs() < 1e-9);
        assert!((fusion.dispersion_ppm - dispersion).abs() < 1e-9);
        assert_eq!(stage.crew_support, Some(1.0));
        assert_eq!(stage.quorum, 2);
        assert_eq!(
            round.verification.as_ref().unwrap().outcome,
            "verified_current_awaiting_recording"
        );
        let mut historical = round.request.clone().unwrap();
        historical.current = false;
        historical.heads.clear();
        historical.now_ms = start + 40001;
        assert_eq!(
            checker::check(
                round.record.as_ref().unwrap(),
                round.disclosure.as_ref(),
                &trust,
                &historical
            )
            .outcome,
            "verified_historical_awaiting_recording"
        );
        round
    };
    let old = round("v3-a2-old", 100000, 740, 840, 760.0, 40.0);
    let new = round("v3-a2-new", 110000, 741, 839, 760.6, 39.2);
    let (envelope, registration) = runtime.register_reuse(&old, [1, 1], 90000, 129000).unwrap();
    let dir = std::env::temp_dir().join(format!("adam-temporal-{}", fresh_nonce().unwrap()));
    let issuer = Verifier::open(&dir).unwrap();
    issuer.activate(&envelope, &trust, 111000).unwrap();
    let mut request = new.request.clone().unwrap();
    assert!(request.now_ms <= 111000);
    request.now_ms = 112000;
    let challenge = issuer
        .challenge(
            "synthetic-auditor",
            &warrant::registration_id(&registration),
            &request.context,
            111000,
            128000,
        )
        .unwrap();
    let evidence = runtime
        .certify_reuse(&old, &new, &envelope, &registration, &challenge)
        .unwrap();
    let packet = serde_json::to_vec(&evidence).unwrap();
    let evidence: warrant::Evidence = serde_json::from_slice(&packet).unwrap();
    assert_eq!(trust.policy.evidence_ttl_ms, 30000);
    assert_eq!(evidence.prior.observations.len(), 3);
    assert_eq!(evidence.current.observations.len(), 3);
    let expiry = 95000 + 30000;
    assert_eq!(evidence.warrant.statement.expires_at_ms, expiry);
    println!(
        "{}",
        json!({"evidence":evidence, "trust":trust, "request":request, "pending":state(&dir)})
    );
    for last in [expiry - 1, expiry] {
        let fork = dir.join(last.to_string());
        let verifier = Verifier::open(&fork).unwrap();
        fs::copy(dir.join("reuse-state.json"), fork.join("reuse-state.json")).unwrap();
        let clock = CheckClock {
            samples: [112000, 113000, last],
            index: Cell::new(0),
        };
        let result = verifier.accept_with_clock(&evidence, &trust, &request, &clock);
        let persisted = state(&fork);
        let reopened = Verifier::open(&fork).unwrap();
        let replay_clock = CheckClock {
            samples: [last; 3],
            index: Cell::new(0),
        };
        let replay = reopened.accept_with_clock(
            &serde_json::from_slice(&packet).unwrap(),
            &trust,
            &request,
            &replay_clock,
        );
        println!(
            "{}",
            json!({"times":clock.samples,"result":result,"persisted":persisted,"replay":replay,"after_replay":state(&fork)})
        );
        assert_eq!(clock.index.get(), 3);
        assert_eq!(persisted["latest_time_ms"], last);
        assert_eq!(persisted["pending"], json!({}));
        assert_eq!(persisted, state(&fork));
        assert!(replay.unwrap_err().contains("replayed"));
        if last < expiry {
            let advisory = result.unwrap();
            assert_eq!(advisory.validity, "recorded-check-instant-only");
            assert_eq!(advisory.checked_at_ms, last);
            assert_eq!(advisory.expires_at_ms, expiry);
            assert_eq!(
                advisory.authenticated_current_crew,
                Some(Classification::Normal)
            );
            assert!(advisory.requires_currentness_and_authorization_before_use);
            assert!(!advisory.action_released && !advisory.full_decision_processing_verified);
        } else {
            assert!(result.unwrap_err().contains("expired"));
        }
    }
    fs::remove_dir_all(dir).unwrap();
}
