use veri_adam_decision::{calibration::*, fixtures, reasoner::RuleReasoner, *};
struct Fixed;
impl Clock for Fixed {
    fn now_ms(&self) -> u64 {
        1000
    }
}
fn check(profile: &CalibrationProfile, values: [u32; 2], counts: &mut [u64; 3]) {
    let u = u128::from(profile.weights[0].weight_units);
    let v = u128::from(profile.weights[1].weight_units);
    let a = u128::from(values[0]);
    let b = u128::from(values[1]);
    let s = u * a + v * b;
    let reference = 4 * u * v * a.abs_diff(b).pow(2) > s * s;
    let class = Classification::from_anomaly(s >= 800 * (u + v));
    let policy = fixtures::exact_policy();
    for reverse in [false, true] {
        let mut event = fixtures::event(
            "synthetic-exact-grid",
            1000,
            &[("sensor-a", values[0]), ("sensor-b", values[1])],
        );
        if reverse {
            event.readings.reverse();
        }
        let stage = DecisionEngine::new()
            .evaluate(
                &event,
                &policy,
                profile,
                &mut RuleReasoner { confidence: 0.8 },
                &Fixed,
            )
            .unwrap();
        let fusion = stage.fusion.unwrap();
        let local = stage.local_recommendation.unwrap().recommendation;
        counts[0] += 1;
        counts[1] += u64::from(4 * u * v * a.abs_diff(b).pow(2) == s * s);
        counts[2] += u64::from(
            fusion.exact_review != Some(reference)
                || local.requires_human_review != reference
                || fusion.threshold_class != class
                || local.classification != class
                || stage.final_classification != Some(class),
        );
    }
}
fn main() {
    let mut counts = [0u64; 3];
    for weights in [
        [1, 999999],
        [200000, 800000],
        [500000, 500000],
        [800000, 200000],
        [999999, 1],
    ] {
        let mut profile = calibrate(&fixtures::calibration_data()).unwrap();
        profile.provenance =
            "Synthetic assigned-weight exact-version arithmetic grid; not sensor calibration."
                .into();
        for (w, units) in profile.weights.iter_mut().zip(weights) {
            w.weight_units = units;
            w.normalized_inverse_variance = f64::from(units) / 1_000_000.0;
        }
        for a in 0..=64 {
            for b in 0..=64 {
                check(&profile, [a, b], &mut counts);
            }
        }
        let edges = [0, 1, 2, 3, 799, 800, 801, 4999, 5000, 5001, 39999, 40000];
        for a in edges {
            for b in edges {
                check(&profile, [a, b], &mut counts);
            }
        }
        if weights == [800000, 200000] || weights == [200000, 800000] {
            for pair in (0..=5000)
                .map(|k| [3 * k, 8 * k])
                .chain((0..=40000).map(|a| [a, 0]))
            {
                for delta in [[0, 0], [-1, 0], [1, 0], [0, -1], [0, 1]] {
                    let changed = [i64::from(pair[0]) + delta[0], i64::from(pair[1]) + delta[1]];
                    if changed.iter().all(|v| (0..=40000).contains(v)) {
                        let mut values = changed.map(|v| v as u32);
                        if weights[0] == 200000 {
                            values.swap(0, 1);
                        }
                        check(&profile, values, &mut counts);
                    }
                }
            }
        }
    }
    println!("{}", serde_json::to_string_pretty(&serde_json::json!({
        "statement": "exact-p2-v1/actual-engine-reference-grid",
        "data_kind": "synthetic",
        "grid": "Same five assigned weight pairs, 0..64 square, boundary Cartesian grid and tie rays/coordinate neighbors as the frozen VERA-15 legacy screen; duplicates and both input orders retained",
        "engine_calls": counts[0], "exact_ties": counts[1], "mismatches": counts[2],
        "reference": "independent two-source factorization; exact strict comparison; equality false",
        "legacy_agreement_claim": false
    })).unwrap());
    if counts[2] != 0 {
        std::process::exit(1);
    }
}
