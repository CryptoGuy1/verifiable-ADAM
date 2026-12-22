use std::{collections::BTreeMap, fs, path::Path, sync::Mutex};
use veri_adam_decision::{calibration::calibrate, fixtures, reasoner::RuleReasoner, *};
use veri_adam_records::{audit::*, canonical, checker, private, *};

struct Times(Mutex<Vec<u64>>);
impl Clock for Times {
    fn now_ms(&self) -> u64 {
        self.0.lock().unwrap().pop().unwrap()
    }
}

struct Case {
    keys: Keyring,
    trust: Trust,
    record: Record,
    disclosure: Disclosure,
    request: Request,
    attempt: Event,
}

fn fixture(ttl: u64) -> Case {
    let (keys, registry) = Keyring::local().unwrap();
    let mut policy = fixtures::policy();
    policy.evidence_ttl_ms = ttl;
    let trust = Trust {
        registry,
        policy,
        calibration: calibrate(&fixtures::calibration_data()).unwrap(),
        voters: BTreeMap::from([
            (VotingRole::Sensor, "sensor-role".into()),
            (VotingRole::Aggregator, "aggregator-role".into()),
            (VotingRole::Decision, "decision-role".into()),
        ]),
        coordinator: "coordinator".into(),
    };
    let mut input = fixtures::event("27", 100000, &[("sensor-a", 740), ("sensor-b", 840)]);
    input.temporal_window.push(PastReading {
        evidence_id: "prior-27".into(),
        source_id: "sensor-a".into(),
        captured_at_ms: 95000,
        co2_ppm: 600,
    });
    let stage = DecisionEngine::new()
        .evaluate(
            &input,
            &trust.policy,
            &trust.calibration,
            &mut RuleReasoner { confidence: 0.8 },
            &Fixed,
        )
        .unwrap();
    let (mut record, disclosure) = attest(&input, &stage, &trust, &keys).unwrap();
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
        context: Context::from(&input),
        current: true,
        now_ms: 102000,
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
    let report = checker::check(&record, Some(&disclosure), &trust, &request);
    assert_eq!(report.outcome, "verified_current_awaiting_recording");
    let proof = private::prove(&record, &disclosure, &trust, &request).unwrap();
    let result = private::check(&record, &proof, &trust, &request);
    assert!(result.accepted && !result.action_released);
    assert_eq!(
        record.proposal.payload.fusion_classification,
        Classification::Normal
    );
    let attempt = Event {
        kind: Kind::Attempt,
        context: request.context.clone(),
        proposal_id: Some(canonical::id("proposal", &record.proposal.payload)),
        outcome: report.outcome,
        at_ms: 102000,
    };
    Case {
        keys,
        trust,
        record,
        disclosure,
        request,
        attempt,
    }
}

struct Fixed;
impl Clock for Fixed {
    fn now_ms(&self) -> u64 {
        100000
    }
}

fn refusal_path(dir: &Path) -> std::path::PathBuf {
    fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| {
            p.file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with("refusal-")
        })
        .unwrap()
}

#[test]
fn mismatched_reopen_signer_cannot_confirm_a_refusal() {
    let c = fixture(20000);
    let dir = std::env::temp_dir().join(fresh_nonce().unwrap());
    let mut j = Journal::open(&dir, &c.trust, &c.keys, None).unwrap();
    let ack = j.append(c.attempt.clone()).unwrap();
    drop(j);
    let (other, _) = Keyring::local().unwrap();
    let mut j = Journal::open(&dir, &c.trust, &other, Some(&ack)).unwrap();
    fs::write(dir.join("checkpoint.next"), b"occupied").unwrap();
    assert!(matches!(
        j.authorize_detailed(
            &c.record,
            &c.disclosure,
            &c.request,
            &Times(Mutex::new(vec![102000]))
        ),
        Err(AuthorizationError::Checkpoint {
            stage: CheckpointStage::CheckpointCreate,
            evidence: Evidence::RefusalUnconfirmed(RefusalStage::Sign, _),
            ..
        })
    ));
    assert_eq!(j.checkpoint.payload, ack.payload);
    drop(j);
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 3);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn occupied_temp_withholds_and_records_without_acknowledging_or_repairing() {
    let c = fixture(20000);
    let dir = std::env::temp_dir().join(fresh_nonce().unwrap());
    let mut j = Journal::open(&dir, &c.trust, &c.keys, None).unwrap();
    let ack = j.append(c.attempt.clone()).unwrap();
    let temp = dir.join("checkpoint.next");
    fs::write(&temp, b"occupied by failure fixture").unwrap();
    let clock = Times(Mutex::new(vec![102000]));
    let gate = |j: &mut Journal| j.authorize_detailed(&c.record, &c.disclosure, &c.request, &clock);
    assert!(matches!(
        gate(&mut j),
        Err(AuthorizationError::Checkpoint {
            stage: CheckpointStage::CheckpointCreate,
            evidence: Evidence::RefusalSynced,
            ..
        })
    ));
    assert_eq!(j.checkpoint.payload, ack.payload);
    assert!(j.append(c.attempt.clone()).is_err());
    assert!(matches!(
        gate(&mut j),
        Err(AuthorizationError::Recording(_))
    ));
    let path = refusal_path(&dir);
    let expected = c.attempt.proposal_id.as_ref().unwrap();
    let check =
        |id: &str| verify_refusal(&path, &c.trust, &c.request.context, id, Some(&ack), None);
    assert!(check(expected).is_err());
    drop(j);
    assert_eq!(fs::read(temp).unwrap(), b"occupied by failure fixture");
    assert!(verify(&dir, &c.trust, Some(&ack)).is_err());
    assert!(Journal::open(&dir, &c.trust, &c.keys, Some(&ack)).is_err());
    assert!(check(&"00".repeat(32)).is_err());
    for _ in 0..2 {
        assert_eq!(
            check(expected).unwrap(),
            RefusalBinding::VerifiedPrefixOnly(CheckpointStage::CheckpointCreate)
        );
    }
    let mut signed: Signed<serde_json::Value> =
        serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    signed.payload["reservation_at_ms"] = serde_json::json!(102001);
    let inconsistent = c
        .keys
        .signed(
            "coordinator",
            "audit-reservation-refusal-v1",
            signed.payload,
        )
        .unwrap();
    fs::write(&path, serde_json::to_vec(&inconsistent).unwrap()).unwrap();
    assert!(check(expected).is_err());
    fs::remove_file(&path).unwrap();
    assert_eq!(check(expected).unwrap(), RefusalBinding::Unknown);
    fs::remove_dir_all(dir).unwrap();
}
