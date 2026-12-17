use std::collections::BTreeMap;
use veri_adam_agents::weighted::Runtime;
use veri_adam_decision::{calibration::calibrate, fixtures, reasoner::RuleReasoner, *};
use veri_adam_records::*;

#[test]
fn exact_version_actor_independently_checks_the_same_fusion_context() {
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
    let mut runtime =
        Runtime::new(trust, keys, Box::new(RuleReasoner { confidence: 0.8 })).unwrap();
    for (name, time, a, b) in [
        ("exact-tie-actors", 10000, 33, 0),
        ("exact-safe-actors", 11000, 600, 620),
    ] {
        let round = runtime
            .round(
                fixtures::event(name, time, &[("sensor-a", a), ("sensor-b", b)]),
                false,
            )
            .unwrap();
        assert_eq!(
            round.verification.unwrap().outcome,
            "verified_current_awaiting_recording"
        );
        let record = round.record.unwrap();
        assert_eq!(record.proposal.payload.protocol_version, 3);
        assert_eq!(record.ballots.len(), 3);
        assert!(
            !record
                .proposal
                .payload
                .exact_local_rule
                .unwrap()
                .requires_human_review
        );
        assert!(
            round
                .messages
                .iter()
                .filter(|m| m.message == "signed-role-ballot")
                .all(|m| m.accepted)
        );
    }
}
