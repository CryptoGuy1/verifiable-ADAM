use veri_adam_decision::{calibration::*, fixtures, reasoner::RuleReasoner, *};
struct Fixed;
impl Clock for Fixed {
    fn now_ms(&self) -> u64 {
        1000
    }
}

#[test]
fn exact_new_version_preserves_legacy_tie_behavior_and_bytes() {
    let legacy = fixtures::policy();
    assert_eq!(
        legacy.id(),
        "a341bdec0811c4568168464602dbfa5f7cbe0dd0f03c17138b35d8c75779d923"
    );
    assert!(
        !serde_json::to_string(&legacy)
            .unwrap()
            .contains("exact_rule")
    );
    let exact = fixtures::exact_policy();
    assert_eq!(legacy.record_version(), 2);
    assert_eq!(exact.record_version(), 3);
    assert_ne!(legacy.id(), exact.id());
    let calibration = calibrate(&fixtures::calibration_data()).unwrap();
    for (readings, expected_old, expected_exact) in [
        ([32, 0], false, false),
        ([33, 0], true, false),
        ([34, 0], false, false),
        ([3, 7], false, false),
        ([3, 8], false, false),
        ([3, 9], true, true),
    ] {
        let event = fixtures::event(
            "exact-boundary",
            1000,
            &[("sensor-a", readings[0]), ("sensor-b", readings[1])],
        );
        for (policy, expected) in [(&legacy, expected_old), (&exact, expected_exact)] {
            let stage = DecisionEngine::new()
                .evaluate(
                    &event,
                    policy,
                    &calibration,
                    &mut RuleReasoner { confidence: 0.8 },
                    &Fixed,
                )
                .unwrap();
            assert_eq!(
                stage
                    .local_recommendation
                    .unwrap()
                    .recommendation
                    .requires_human_review,
                expected
            );
            assert_eq!(
                stage.fusion.unwrap().threshold_class,
                Classification::Normal
            );
        }
    }
}

#[test]
fn exact_full_bounded_arithmetic_and_configuration_validation() {
    let profile = calibrate(&fixtures::calibration_data()).unwrap();
    for a in [0, 1, 799, 800, 801, 39999, 40000] {
        for b in [0, 1, 799, 800, 801, 39999, 40000] {
            let event = fixtures::event("exact-grid", 1000, &[("sensor-a", a), ("sensor-b", b)]);
            let actual = fuse_exact(&event.readings, &profile, 800).unwrap();
            let s = 800000u128 * u128::from(a) + 200000u128 * u128::from(b);
            let variance = 800000u128 * 200000u128 * u128::from(a.abs_diff(b)).pow(2);
            assert_eq!(actual.exact_review, Some(4 * variance > s * s));
        }
    }
    let mut p = fixtures::exact_policy();
    p.exact_rule.as_mut().unwrap().version = 2;
    assert!(p.validate().is_err());
    p.exact_rule.as_mut().unwrap().version = 1;
    p.exact_rule.as_mut().unwrap().confidence = f64::NAN;
    assert!(p.validate().is_err());
}
