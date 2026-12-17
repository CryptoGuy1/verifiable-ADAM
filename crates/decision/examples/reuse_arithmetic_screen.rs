use serde::Serialize;
use veri_adam_decision::{calibration::*, fixtures, reasoner::RuleReasoner, *};

#[derive(Serialize)]
struct Mismatch {
    weights: [u32; 2],
    readings_ppm: [u32; 2],
    reversed_order: bool,
    exact_difference: i128,
    production_flag: bool,
    reference_flag: bool,
    fused_bits: u64,
    dispersion_bits: u64,
}

#[derive(Default, Serialize)]
struct Screen {
    statement: &'static str,
    data_kind: &'static str,
    grid: &'static str,
    cases: u64,
    exact_ties: u64,
    mismatches: u64,
    tie_mismatches: u64,
    non_tie_mismatches: u64,
    samples: Vec<Mismatch>,
}

fn exact_difference(weights: [u32; 2], readings: [u32; 2]) -> i128 {
    let w = weights.map(i128::from);
    let r = readings.map(i128::from);
    let total = w[0] + w[1];
    let sum = w[0] * r[0] + w[1] * r[1];
    let squares = w[0] * r[0] * r[0] + w[1] * r[1] * r[1];
    4 * total * squares - 5 * sum * sum
}

fn check(screen: &mut Screen, profile: &CalibrationProfile, readings: [u32; 2]) {
    let weights = [
        profile.weights[0].weight_units,
        profile.weights[1].weight_units,
    ];
    let difference = exact_difference(weights, readings);
    for reversed_order in [false, true] {
        let mut event = fixtures::event(
            "synthetic-reuse-arithmetic",
            1000,
            &[("sensor-a", readings[0]), ("sensor-b", readings[1])],
        );
        if reversed_order {
            event.readings.reverse();
        }
        let fusion = fuse(&event.readings, profile, 800).unwrap();
        let production_flag = fusion.dispersion_ppm > fusion.fused_ppm / 2.0;
        let reference_flag = difference > 0;
        screen.cases += 1;
        screen.exact_ties += u64::from(difference == 0);
        if production_flag != reference_flag {
            screen.mismatches += 1;
            screen.tie_mismatches += u64::from(difference == 0);
            screen.non_tie_mismatches += u64::from(difference != 0);
            if screen.samples.len() < 16 {
                screen.samples.push(Mismatch {
                    weights,
                    readings_ppm: readings,
                    reversed_order,
                    exact_difference: difference,
                    production_flag,
                    reference_flag,
                    fused_bits: fusion.fused_ppm.to_bits(),
                    dispersion_bits: fusion.dispersion_ppm.to_bits(),
                });
            }
        }
    }
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--minimal") {
        minimal();
        return;
    }
    let mut screen = Screen {
        statement: "verifiable-adam/reuse-p2-arithmetic-screen/v1",
        data_kind: "explicitly synthetic public arithmetic fixtures; no sensing or proof",
        grid: "five weight pairs (1/999999,200000/800000,500000/500000,800000/200000,999999/1); all readings 0..64; Cartesian edges {0,1,2,3,799,800,801,4999,5000,5001,39999,40000}; 8/2 and 2/8 exact-tie rays (3k,8k), k=0..5000 and (a,0), a=0..40000, with each coordinate +/-1 when in range; every case in both input orders; duplicates retained",
        ..Screen::default()
    };
    for weights in [
        [1, 999999],
        [200000, 800000],
        [500000, 500000],
        [800000, 200000],
        [999999, 1],
    ] {
        let mut profile = calibrate(&fixtures::calibration_data()).unwrap();
        profile.provenance =
            "Synthetic arithmetic screen with explicitly assigned weights; not calibration evidence."
                .into();
        for (weight, units) in profile.weights.iter_mut().zip(weights) {
            weight.weight_units = units;
            weight.normalized_inverse_variance = f64::from(units) / 1_000_000.0;
        }
        profile.validate().unwrap();
        for a in 0..=64 {
            for b in 0..=64 {
                check(&mut screen, &profile, [a, b]);
            }
        }
        let edges = [0, 1, 2, 3, 799, 800, 801, 4999, 5000, 5001, 39999, 40000];
        for a in edges {
            for b in edges {
                check(&mut screen, &profile, [a, b]);
            }
        }
        if weights == [800000, 200000] || weights == [200000, 800000] {
            let swap = weights[0] == 200000;
            let rays = (0..=5000)
                .map(|k| [3 * k, 8 * k])
                .chain((0..=40000).map(|a| [a, 0]));
            for pair in rays {
                for delta in [[0, 0], [-1, 0], [1, 0], [0, -1], [0, 1]] {
                    let changed = [i64::from(pair[0]) + delta[0], i64::from(pair[1]) + delta[1]];
                    if changed.iter().all(|r| (0..=40000).contains(r)) {
                        let mut readings = changed.map(|r| r as u32);
                        if swap {
                            readings.swap(0, 1);
                        }
                        check(&mut screen, &profile, readings);
                    }
                }
            }
        }
    }
    println!("{}", serde_json::to_string_pretty(&screen).unwrap());
    if screen.mismatches != 0 {
        std::process::exit(2);
    }
}

fn minimal() {
    struct FixedClock;
    impl Clock for FixedClock {
        fn now_ms(&self) -> u64 {
            1000
        }
    }
    let profile = calibrate(&fixtures::calibration_data()).unwrap();
    let policy = fixtures::policy();
    let mut rows = Vec::new();
    let mut disagrees = false;
    for readings in [[32, 0], [33, 0], [34, 0]] {
        let event = fixtures::event(
            "synthetic-minimal-p2",
            1000,
            &[("sensor-a", readings[0]), ("sensor-b", readings[1])],
        );
        let stage = DecisionEngine::new()
            .evaluate(
                &event,
                &policy,
                &profile,
                &mut RuleReasoner { confidence: 0.8 },
                &FixedClock,
            )
            .unwrap();
        let fusion = stage.fusion.as_ref().unwrap();
        let difference = exact_difference([800000, 200000], readings);
        let production_flag = fusion.dispersion_ppm > fusion.fused_ppm / 2.0;
        let reference_flag = difference > 0;
        disagrees |= production_flag != reference_flag;
        rows.push(serde_json::json!({
            "readings_ppm": readings,
            "exact_difference": difference,
            "weighted_sum": fusion.weighted_sum,
            "weight_sum": fusion.weight_sum,
            "fused_ppm": fusion.fused_ppm,
            "fused_half_bits": (fusion.fused_ppm / 2.0).to_bits(),
            "dispersion_ppm": fusion.dispersion_ppm,
            "dispersion_bits": fusion.dispersion_ppm.to_bits(),
            "production_p2_flag": production_flag,
            "reference_p2_flag": reference_flag,
            "fused_classification": fusion.threshold_class,
            "local_rule_classification": stage.local_recommendation.as_ref().unwrap().recommendation.classification,
            "local_rule_requires_human_review": stage.local_recommendation.as_ref().unwrap().recommendation.requires_human_review,
            "crew_classification": stage.final_classification,
            "action_released": stage.action_released
        }));
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "statement": "verifiable-adam/reuse-p2-minimal-counterexample/v1",
            "data_kind": "explicitly synthetic public fixtures; not sensing",
            "weights": [800000, 200000],
            "threshold_ppm": policy.threshold_ppm,
            "rule_confidence": 0.8,
            "engine_path": "DecisionEngine::evaluate -> calibration::fuse -> RuleReasoner::infer -> rule_recommendation",
            "rows": rows,
            "warrant_implemented": false
        }))
        .unwrap()
    );
    if disagrees {
        std::process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_reference_preserves_strict_ties_and_adjacent_sides() {
        let w = [800000, 200000];
        assert_eq!(exact_difference(w, [3, 8]), 0);
        assert!(exact_difference(w, [3, 7]) < 0);
        assert!(exact_difference(w, [3, 9]) > 0);
        assert_eq!(exact_difference(w, [1, 0]), 0);
        assert_eq!(exact_difference(w, [40000, 0]), 0);
        assert_eq!(exact_difference(w, [0, 0]), 0);
    }

    #[test]
    fn exact_reference_agrees_with_independent_two_source_factorization() {
        for a in 0..=64i128 {
            for b in 0..=64i128 {
                for u in [1i128, 200000, 500000, 800000, 999999] {
                    let v = 1_000_000 - u;
                    let independent = 4 * u * v * (a - b).pow(2) - (u * a + v * b).pow(2);
                    assert_eq!(
                        exact_difference([u as u32, v as u32], [a as u32, b as u32]),
                        independent
                    );
                }
            }
        }
    }
}
