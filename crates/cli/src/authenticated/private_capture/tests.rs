use super::*;
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs};
use veri_adam_decision::{
    Classification, Clock, DecisionEngine, VotingRole, calibration::calibrate, fixtures,
    reasoner::RuleReasoner,
};
use veri_adam_records::{Keyring, PRIVATE_STATEMENT, attest, fresh_nonce};

struct Fixed;
impl Clock for Fixed {
    fn now_ms(&self) -> u64 {
        10_000
    }
}

fn fixture() -> (Round, Trust) {
    let (keys, registry) = Keyring::local().unwrap();
    let trust = Trust {
        registry,
        policy: fixtures::policy(),
        calibration: calibrate(&fixtures::calibration_data()).unwrap(),
        voters: BTreeMap::from([
            (VotingRole::Sensor, "sensor-role".into()),
            (VotingRole::Aggregator, "aggregator-role".into()),
            (VotingRole::Decision, "decision-role".into()),
        ]),
        coordinator: "coordinator".into(),
    };
    let event = fixtures::event(
        "capture-normal",
        10_000,
        &[("sensor-a", 790), ("sensor-b", 830)],
    );
    let stage = DecisionEngine::new()
        .evaluate(
            &event,
            &trust.policy,
            &trust.calibration,
            &mut RuleReasoner { confidence: 0.8 },
            &Fixed,
        )
        .unwrap();
    let (mut record, disclosure) = attest(&event, &stage, &trust, &keys).unwrap();
    assert_eq!(
        record.proposal.payload.fusion_classification,
        Classification::Normal
    );
    let mut proposal = record.proposal.payload;
    proposal.proof_statement = PRIVATE_STATEMENT.into();
    let id = canonical::id("proposal", &proposal);
    record.proposal = keys.signed("coordinator", "proposal", proposal).unwrap();
    for ballot in &mut record.ballots {
        ballot.payload.proposal_id = id.clone();
        *ballot = keys
            .signed(&ballot.payload.voter_id, "ballot", ballot.payload.clone())
            .unwrap();
    }
    let request = Request {
        context: Context::from(&event),
        now_ms: 10_000,
        current: true,
        heads: record
            .observations
            .iter()
            .map(|o| {
                (
                    o.payload.source_id.clone(),
                    canonical::id("observation", &o.payload),
                )
            })
            .collect(),
    };
    let round = Round {
        received_evidence: record.observations.clone(),
        event,
        stage: Some(stage),
        record: Some(record),
        disclosure: Some(disclosure),
        request: Some(request),
        verification: None,
        private_proof: None,
        private_verification: None,
        ordinary_verification: None,
        dependency_verification: None,
        invalidations: vec![],
        messages: vec![],
        reason: String::new(),
    };
    (round, trust)
}

#[test]
fn controlled_check_and_independent_disk_replay_preserve_query_and_result() {
    let (round, trust) = fixture();
    let root = std::env::temp_dir().join(format!("private-capture-{}", fresh_nonce().unwrap()));
    fs::create_dir(&root).unwrap();
    write(&root, "trust.json", &trust).unwrap();
    let record = round.record.as_ref().unwrap();
    let base = round.request.as_ref().unwrap();
    let proof = private::prove(record, round.disclosure.as_ref().unwrap(), &trust, base).unwrap();
    for (id, delta, expected) in [
        ("C1", 1, true),
        ("C2", 29_999, true),
        ("C3", 30_000, false),
        ("C4", 30_001, false),
        ("C5", 1, false),
        ("C6", 1, false),
        ("C7", 30_001, true),
    ] {
        let case = root.join(id);
        fs::create_dir(&case).unwrap();
        let mut sample = round.clone();
        let q = sample.request.as_mut().unwrap();
        match id {
            "C5" => {
                q.heads.remove("sensor-a");
            }
            "C6" => {
                q.heads.insert("sensor-a".into(), "ab".repeat(32));
            }
            "C7" => {
                q.current = false;
                q.heads.clear();
            }
            _ => {}
        }
        let checked = check(
            record,
            &proof,
            &trust,
            q.clone(),
            ClockSource::ControlledBasePlusSuppliedMs(delta),
        );
        assert_eq!(checked.result.accepted, expected, "{id}");
        if !expected {
            assert_eq!(checked.result.reason, "private support expired or replaced");
        }
        write(&case, "record.json", record).unwrap();
        write(&case, "private-proof.json", &proof).unwrap();
        write(&case, "request.json", q).unwrap();
        write(&case, "private-verification.json", &checked.result).unwrap();
        let mut exact = json!(q);
        exact["now_ms"] = json!(10_000 + delta);
        sample.private_proof = Some(proof.clone());
        save(&case, &sample, &trust, Attempt::Checked(Box::new(checked))).unwrap();
        let file: Value = load(&case.join(FILE)).unwrap();
        assert_eq!(file["attempt"]["request"], exact);
        assert_eq!(
            file["attempt"]["clock"]["controlled_base_plus_supplied_ms"],
            delta
        );
        let replay = recheck(&case).unwrap();
        assert_eq!(replay.accepted, expected, "{id}");
        assert_eq!(replay.private_fusion_verified, expected);
        assert!(!replay.full_decision_processing_verified && !replay.action_released);
        assert_eq!(file["attempt"]["result"], json!(replay));
        assert!(!case.join("advisory-authorization.json").exists());
        println!(
            "{id} now={} current={} heads={} accepted={expected} replay=match",
            exact["now_ms"],
            exact["current"],
            exact["heads"].as_object().unwrap().len()
        );
    }
    let earlier: Request = load(&root.join("C3/request.json")).unwrap();
    assert_eq!(earlier.now_ms, 10_000);
    assert!(private::check(record, &proof, &trust, &earlier).accepted);
    assert!(!recheck(&root.join("C3")).unwrap().accepted);

    let mut expired = round.clone();
    expired.request.as_mut().unwrap().now_ms = 40_000;
    let attempt = run(&mut expired, &trust);
    assert!(expired.private_proof.is_none() && expired.private_verification.is_none());
    let case = root.join("C8");
    fs::create_dir(&case).unwrap();
    save(&case, &expired, &trust, attempt).unwrap();
    let file: Value = load(&case.join(FILE)).unwrap();
    assert_eq!(
        file["attempt"],
        json!({"stage":"proof_unavailable", "reason":"private support expired or replaced"})
    );
    assert!(recheck(&case).unwrap_err().contains("unavailable"));

    let legacy = root.join("C1");
    fs::remove_file(legacy.join(FILE)).unwrap();
    assert!(recheck(&legacy).unwrap_err().contains("unavailable"));
    let case = root.join("C2");
    let mut file: Value = load(&case.join(FILE)).unwrap();
    file["schema_version"] = json!(2);
    fs::write(case.join(FILE), file.to_string()).unwrap();
    assert!(recheck(&case).unwrap_err().contains("unsupported"));
    file["schema_version"] = json!(1);
    file["attempt"]["request"]["now_ms"] = json!(39_998);
    fs::write(case.join(FILE), file.to_string()).unwrap();
    assert!(recheck(&case).unwrap_err().contains("mismatch"));
    fs::copy(
        legacy.join("private-verification.json"),
        root.join("C3/private-verification.json"),
    )
    .unwrap();
    assert!(
        recheck(&root.join("C3"))
            .unwrap_err()
            .contains("association")
    );
    fs::remove_dir_all(root).unwrap();
}
