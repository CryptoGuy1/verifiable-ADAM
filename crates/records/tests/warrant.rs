use std::{collections::BTreeMap, path::PathBuf};
use veri_adam_decision::{calibration::calibrate, fixtures, reasoner::RuleReasoner, *};
use veri_adam_records::{warrant::*, warrant_state::Verifier, *};
struct Fixed(u64);
impl Clock for Fixed {
    fn now_ms(&self) -> u64 {
        self.0
    }
}
fn temp(label: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "veri-adam-{label}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&p).unwrap();
    p
}
fn trust() -> (Trust, Keyring) {
    let (keys, registry) = Keyring::local().unwrap();
    (
        Trust {
            registry,
            policy: fixtures::exact_policy(),
            calibration: calibrate(&fixtures::calibration_data()).unwrap(),
            voters: BTreeMap::from([
                (VotingRole::Sensor, "sensor-role".into()),
                (VotingRole::Aggregator, "aggregator-role".into()),
                (VotingRole::Decision, "decision-role".into()),
            ]),
            coordinator: "coordinator".into(),
        },
        keys,
    )
}
fn accept(v: &Verifier, e: &Evidence, t: &Trust, q: &Request) -> Result<Advisory, String> {
    v.accept_with_clock(e, t, q, &Fixed(q.now_ms))
}
fn record(
    t: &Trust,
    keys: &Keyring,
    name: &str,
    time: u64,
    values: [u32; 2],
) -> (Record, Disclosure, Request) {
    let event = fixtures::event(
        name,
        time,
        &[("sensor-a", values[0]), ("sensor-b", values[1])],
    );
    let stage = DecisionEngine::new()
        .evaluate(
            &event,
            &t.policy,
            &t.calibration,
            &mut RuleReasoner { confidence: 0.8 },
            &Fixed(time),
        )
        .unwrap();
    let (r, d) = attest(&event, &stage, t, keys).unwrap();
    let q = Request {
        context: Context::from(&event),
        now_ms: time,
        current: true,
        heads: r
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
        checker::check(&r, Some(&d), t, &q)
            .outcome
            .starts_with("verified_")
    );
    (r, d, q)
}

#[test]
fn complete_private_relation_fresh_ballots_and_persistent_single_use() {
    let (t, keys) = trust();
    let (a, da, qa) = record(&t, &keys, "old-exact", 10000, [600, 620]);
    let (b, db, qb) = record(&t, &keys, "new-exact", 11000, [601, 619]);
    let envelope = register_envelope(&t, &keys, [1, 1], 9000, 39000).unwrap();
    let reg = register(&a, &da, &t, &keys, &envelope, &qa).unwrap();
    let path = temp("complete-warrant");
    let verifier = Verifier::open(&path).unwrap();
    verifier.activate(&envelope, &t, 11000).unwrap();
    let mut presenter_chosen = envelope.clone();
    presenter_chosen.payload.delta_ppm = [2, 2];
    assert!(verifier.activate(&presenter_chosen, &t, 11000).is_err());
    let mut forged_registration = reg.clone();
    forged_registration.payload.projection.dispersion_review = true;
    assert!(
        prove(
            (&a, &da),
            (&b, &db),
            &t,
            &envelope,
            &forged_registration,
            &Challenge {
                recipient: "auditor".into(),
                nonce: "44".repeat(32),
                counter: 0,
                current: qb.context.clone(),
                registration_id: registration_id(&forged_registration),
                expires_at_ms: 38000
            },
            &qb
        )
        .is_err()
    );
    let c = verifier
        .challenge(
            "restricted-auditor",
            &registration_id(&reg),
            &qb.context,
            11000,
            38000,
        )
        .unwrap();
    let evidence = prove((&a, &da), (&b, &db), &t, &envelope, &reg, &c, &qb).unwrap();
    let exported = serde_json::to_value(&evidence).unwrap();
    fn no_internal(v: &serde_json::Value) {
        match v {
            serde_json::Value::Object(m) => {
                for (k, v) in m {
                    assert!(
                        ![
                            "co2_ppm",
                            "blinding",
                            "openings",
                            "weighted_sum",
                            "dispersion_ppm",
                            "reasoning",
                            "trace_salt",
                            "reasoner_salt"
                        ]
                        .contains(&k.as_str()),
                        "{k}"
                    );
                    no_internal(v);
                }
            }
            serde_json::Value::Array(a) => {
                for v in a {
                    no_internal(v);
                }
            }
            _ => {}
        }
    }
    no_internal(&exported);
    for change in 0..4 {
        let mut changed = t.clone();
        match change {
            0 => changed.policy.exact_rule.as_mut().unwrap().confidence = 0.9,
            1 => changed.policy.threshold_ppm += 1,
            2 => changed.calibration.version += 1,
            _ => changed.registry.version += 1,
        }
        assert!(accept(&verifier, &evidence, &changed, &qb).is_err());
    }
    let mut changed_head = qb.clone();
    changed_head
        .heads
        .insert("sensor-a".into(), "00".repeat(32));
    assert!(accept(&verifier, &evidence, &t, &changed_head).is_err());
    for mutate in 0..7 {
        let mut bad = evidence.clone();
        match mutate {
            0 => bad.envelope.payload.delta_ppm = [0, 0],
            1 => bad.warrant.statement.challenge.recipient = "other-auditor".into(),
            2 => bad.warrant.statement.projection.dispersion_review = true,
            3 => bad.warrant.proof.auxiliary[0] = bad.warrant.proof.auxiliary[1].clone(),
            4 => {
                bad.current.observations[0].payload.commitment =
                    bad.current.observations[1].payload.commitment.clone()
            }
            5 => bad.current.proposal.payload.weights[0].units += 1,
            _ => bad.warrant.proof.integer_proof.replace_range(..2, "ff"),
        }
        assert!(accept(&verifier, &bad, &t, &qb).is_err());
    }
    let expiry_path = temp("expiry-fork");
    std::fs::copy(
        path.join("reuse-state.json"),
        expiry_path.join("reuse-state.json"),
    )
    .unwrap();
    let expiry_verifier = Verifier::open(&expiry_path).unwrap();
    let crossing_path = temp("verification-expiry-fork");
    std::fs::copy(
        path.join("reuse-state.json"),
        crossing_path.join("reuse-state.json"),
    )
    .unwrap();
    struct Crossing(std::cell::Cell<u8>);
    impl Clock for Crossing {
        fn now_ms(&self) -> u64 {
            let n = self.0.get();
            self.0.set(n + 1);
            if n == 0 { 11000 } else { 39000 }
        }
    }
    assert!(
        Verifier::open(&crossing_path)
            .unwrap()
            .accept_with_clock(&evidence, &t, &qb, &Crossing(std::cell::Cell::new(0)))
            .unwrap_err()
            .contains("during proof verification")
    );
    let rollback_path = temp("postcommit-clock-rollback-fork");
    std::fs::copy(
        path.join("reuse-state.json"),
        rollback_path.join("reuse-state.json"),
    )
    .unwrap();
    struct PostCommitRollback(std::cell::Cell<usize>);
    impl Clock for PostCommitRollback {
        fn now_ms(&self) -> u64 {
            let n = self.0.get();
            self.0.set(n + 1);
            [11000, 12000, 11500][n.min(2)]
        }
    }
    let rollback_verifier = Verifier::open(&rollback_path).unwrap();
    assert!(
        rollback_verifier
            .accept_with_clock(
                &evidence,
                &t,
                &qb,
                &PostCommitRollback(std::cell::Cell::new(0))
            )
            .unwrap_err()
            .contains("during durable replay-state commit")
    );
    let mut after_consumption = qb.clone();
    after_consumption.now_ms = 12000;
    assert!(
        accept(&rollback_verifier, &evidence, &t, &after_consumption)
            .unwrap_err()
            .contains("replayed")
    );
    let mut expired = qb.clone();
    expired.now_ms = evidence.warrant.statement.expires_at_ms;
    assert!(
        accept(&expiry_verifier, &evidence, &t, &expired)
            .unwrap_err()
            .contains("expired")
    );
    assert!(
        accept(&expiry_verifier, &evidence, &t, &qb)
            .unwrap_err()
            .contains("rollback")
    );
    let result = accept(&verifier, &evidence, &t, &qb).unwrap();
    assert_eq!(result.projection.fused, Classification::Normal);
    assert!(!result.full_decision_processing_verified && !result.action_released);
    assert!(accept(&Verifier::open(&path).unwrap(), &evidence, &t, &qb).is_err());
    let mut legacy = t.clone();
    legacy.policy = fixtures::policy();
    assert!(accept(&verifier, &evidence, &legacy, &qb).is_err());
    let next = verifier
        .challenge(
            "restricted-auditor",
            &registration_id(&reg),
            &qb.context,
            11000,
            38000,
        )
        .unwrap();
    assert_eq!(next.counter, c.counter + 1);
    let mut same_event = evidence.clone();
    same_event.warrant.statement.challenge = next;
    assert!(
        accept(&verifier, &same_event, &t, &qb)
            .unwrap_err()
            .contains("nonce or event replay")
    );
    let wider = register_envelope(&t, &keys, [2, 2], 9000, 39000).unwrap();
    verifier.activate(&wider, &t, 11000).unwrap();
    assert!(
        accept(&verifier, &evidence, &t, &qb)
            .unwrap_err()
            .contains("active envelope/configuration changed")
    );
    verifier.activate(&envelope, &t, 12000).unwrap();
    let mut old_nonce = qb.clone();
    old_nonce.now_ms = 12000;
    old_nonce.context.event_id = "third-event-reusing-historical-nonce".into();
    old_nonce.context.started_at_ms = 12000;
    old_nonce.context.nonce = a.proposal.payload.context.nonce.clone();
    let third_challenge = verifier
        .challenge(
            "restricted-auditor",
            &registration_id(&reg),
            &old_nonce.context,
            12000,
            38000,
        )
        .unwrap();
    let mut historical_nonce_replay = evidence.clone();
    historical_nonce_replay.warrant.statement.challenge = third_challenge;
    assert!(
        accept(&verifier, &historical_nonce_replay, &t, &old_nonce)
            .unwrap_err()
            .contains("nonce or event replay")
    );
    std::fs::remove_dir_all(path).unwrap();
    std::fs::remove_dir_all(expiry_path).unwrap();
    std::fs::remove_dir_all(crossing_path).unwrap();
    std::fs::remove_dir_all(rollback_path).unwrap();
}

#[test]
fn both_quadratic_branches_and_configured_floor_guard_are_proved() {
    for (old, new, delta, weighted, expected_class, expected_review, expected_guard) in [
        (
            [400, 2200],
            [401, 2199],
            [1, 1],
            false,
            Classification::Normal,
            true,
            false,
        ),
        (
            [6000, 6200],
            [6001, 6199],
            [1, 1],
            false,
            Classification::Anomaly,
            false,
            true,
        ),
        (
            [4998, 5001],
            [4998, 5002],
            [0, 1],
            true,
            Classification::Anomaly,
            false,
            false,
        ),
        (
            [5003, 5000],
            [5004, 5000],
            [1, 0],
            true,
            Classification::Anomaly,
            false,
            true,
        ),
    ] {
        let (mut t, keys) = trust();
        if weighted {
            t.policy.high_concentration_source = GovernanceConcentration::WeightedFusion;
        }
        let (a, da, qa) = record(&t, &keys, "old-branches", 10000, old);
        let (b, db, qb) = record(&t, &keys, "new-branches", 11000, new);
        let env = register_envelope(&t, &keys, delta, 9000, 39000).unwrap();
        let reg = register(&a, &da, &t, &keys, &env, &qa).unwrap();
        assert_eq!(reg.payload.projection.fused, expected_class);
        assert_eq!(reg.payload.projection.dispersion_review, expected_review);
        assert_eq!(reg.payload.projection.high_guard, expected_guard);
        let path = temp("branches");
        let verifier = Verifier::open(&path).unwrap();
        verifier.activate(&env, &t, 11000).unwrap();
        let c = verifier
            .challenge("auditor", &registration_id(&reg), &qb.context, 11000, 38000)
            .unwrap();
        let proof = prove((&a, &da), (&b, &db), &t, &env, &reg, &c, &qb).unwrap();
        assert!(accept(&verifier, &proof, &t, &qb).is_ok());
        std::fs::remove_dir_all(path).unwrap();
    }
}

#[test]
fn strict_touching_margins_and_actual_drift_refuse_without_semantic_downgrade() {
    for (old, new, delta, reason) in [
        ([799, 805], [799, 804], [0, 1], "P1"),
        ([600, 1], [600, 2], [0, 1], "P2"),
        ([4999, 4999], [4999, 4999], [1, 0], "P3"),
        ([600, 620], [602, 620], [1, 1], "range"),
    ] {
        let (t, keys) = trust();
        let (a, da, qa) = record(&t, &keys, "old-refusal", 10000, old);
        let (b, db, qb) = record(&t, &keys, "new-refusal", 11000, new);
        let env = register_envelope(&t, &keys, delta, 9000, 39000).unwrap();
        let reg = register(&a, &da, &t, &keys, &env, &qa).unwrap();
        let c = Challenge {
            recipient: "auditor".into(),
            nonce: "22".repeat(32),
            counter: 0,
            current: qb.context.clone(),
            registration_id: registration_id(&reg),
            expires_at_ms: 38000,
        };
        let error = prove((&a, &da), (&b, &db), &t, &env, &reg, &c, &qb).unwrap_err();
        assert!(error.contains(reason), "{reason}: {error}");
    }
}

#[test]
fn version_isolation_and_noncertifiable_margins_do_not_issue_warrants() {
    let (t, keys) = trust();
    let (a, da, qa) = record(&t, &keys, "old-tie", 10000, [32, 0]);
    let (b, db, qb) = record(&t, &keys, "new-tie", 11000, [33, 0]);
    let envelope = register_envelope(&t, &keys, [1, 0], 9000, 39000).unwrap();
    let reg = register(&a, &da, &t, &keys, &envelope, &qa).unwrap();
    let c = Challenge {
        recipient: "auditor".into(),
        nonce: "11".repeat(32),
        counter: 0,
        current: qb.context.clone(),
        registration_id: registration_id(&reg),
        expires_at_ms: 38000,
    };
    assert!(prove((&a, &da), (&b, &db), &t, &envelope, &reg, &c, &qb).is_err());
    let mut legacy = t.clone();
    legacy.policy = fixtures::policy();
    assert_eq!(
        checker::check(&a, Some(&da), &legacy, &qa).outcome,
        "rejected"
    );
    assert!(register_envelope(&legacy, &keys, [1, 1], 0, 39000).is_err());
    assert!(register_envelope(&t, &keys, [0, 0], 0, 39000).is_err());
    let proof = private::prove(&a, &da, &t, &qa).unwrap();
    assert!(private::check(&a, &proof, &t, &qa).accepted);
    assert!(!private::check(&a, &proof, &legacy, &qa).accepted);
}

#[test]
fn unit_adjacent_p1_margins_are_independently_checked() {
    let (mut t, keys) = trust();
    t.calibration.provenance = "Synthetic assigned integer weights for exact unit-margin vectors, not physical calibration.".into();
    for (w, units) in t.calibration.weights.iter_mut().zip([999999, 1]) {
        w.weight_units = units;
        w.normalized_inverse_variance = f64::from(units) / 1_000_000.0;
    }
    for light in [800, 801, 802] {
        let (a, da, qa) = record(&t, &keys, "old-unit-margin", 10000, [800, light]);
        let (b, db, qb) = record(&t, &keys, "new-unit-margin", 11000, [800, light + 1]);
        let env = register_envelope(&t, &keys, [0, 1], 9000, 39000).unwrap();
        let reg = register(&a, &da, &t, &keys, &env, &qa).unwrap();
        let path = temp("unit-margin");
        let verifier = Verifier::open(&path).unwrap();
        verifier.activate(&env, &t, 11000).unwrap();
        let c = verifier
            .challenge("auditor", &registration_id(&reg), &qb.context, 11000, 38000)
            .unwrap();
        let result = prove((&a, &da), (&b, &db), &t, &env, &reg, &c, &qb);
        if light == 802 {
            assert!(accept(&verifier, &result.unwrap(), &t, &qb).is_ok());
        } else {
            assert!(result.unwrap_err().contains("P1 strict margin"));
        }
        std::fs::remove_dir_all(path).unwrap();
    }
}

#[test]
fn authentic_majority_disagreement_remains_separate_from_forged_quorum() {
    let (t, keys) = trust();
    let make = |name: &str, time: u64, values: [u32; 2]| {
        let mut event = fixtures::event(
            name,
            time,
            &[("sensor-a", values[0]), ("sensor-b", values[1])],
        );
        event.temporal_window.push(PastReading {
            evidence_id: veri_adam_protocol::digest(format!("{name}/baseline").as_bytes()),
            source_id: "sensor-a".into(),
            captured_at_ms: time - 1000,
            co2_ppm: 100,
        });
        event.competing.push(Candidate {
            source_event_id: format!("{name}-competing"),
            location_id: event.location_id.clone(),
            event_started_at_ms: time,
            recommended_at_ms: time,
            recommendation: Recommendation {
                classification: Classification::Anomaly,
                confidence: 0.9,
                severity: Severity::High,
                reasoning: "Synthetic authentic competing recommendation; not a proved model."
                    .into(),
                recommended_action: "VentilationAdvisory".into(),
                contributing_factors: vec!["synthetic-competition".into()],
                requires_human_review: true,
            },
            backend: "synthetic-competing-reasoner".into(),
        });
        let stage = DecisionEngine::new()
            .evaluate(
                &event,
                &t.policy,
                &t.calibration,
                &mut RuleReasoner { confidence: 0.8 },
                &Fixed(time),
            )
            .unwrap();
        assert_eq!(
            stage.fusion.as_ref().unwrap().threshold_class,
            Classification::Normal
        );
        assert_eq!(stage.final_classification, Some(Classification::Anomaly));
        let (r, d) = attest(&event, &stage, &t, &keys).unwrap();
        let q = Request {
            context: Context::from(&event),
            now_ms: time,
            current: true,
            heads: r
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
            checker::check(&r, Some(&d), &t, &q)
                .outcome
                .starts_with("verified_")
        );
        (r, d, q)
    };
    let (a, da, qa) = make("old-disagreement", 10000, [600, 620]);
    let (b, db, qb) = make("new-disagreement", 11000, [601, 619]);
    let env = register_envelope(&t, &keys, [1, 1], 9000, 39000).unwrap();
    let reg = register(&a, &da, &t, &keys, &env, &qa).unwrap();
    let path = temp("disagreement");
    let verifier = Verifier::open(&path).unwrap();
    verifier.activate(&env, &t, 11000).unwrap();
    let c = verifier
        .challenge("auditor", &registration_id(&reg), &qb.context, 11000, 38000)
        .unwrap();
    let evidence = prove((&a, &da), (&b, &db), &t, &env, &reg, &c, &qb).unwrap();
    let report = accept(&verifier, &evidence, &t, &qb).unwrap();
    assert_eq!(report.projection.fused, Classification::Normal);
    assert_eq!(
        report.authenticated_current_crew,
        Some(Classification::Anomaly)
    );
    let mut forged = b.clone();
    forged.proposal.payload.quorum = 1;
    forged.proposal = keys
        .signed("coordinator", "proposal", forged.proposal.payload.clone())
        .unwrap();
    let id = canonical::id("proposal", &forged.proposal.payload);
    for ballot in &mut forged.ballots {
        ballot.payload.proposal_id = id.clone();
        *ballot = keys
            .signed(&ballot.payload.voter_id, "ballot", ballot.payload.clone())
            .unwrap();
    }
    assert_eq!(
        checker::check(&forged, Some(&db), &t, &qb).outcome,
        "rejected"
    );
    assert!(prove((&a, &da), (&forged, &db), &t, &env, &reg, &c, &qb).is_err());
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn authenticated_dropout_and_stale_locks_fail_closed() {
    let (t, keys) = trust();
    let (a, da, qa) = record(&t, &keys, "old-dropout", 10000, [600, 620]);
    let mut event = fixtures::event("new-dropout", 11000, &[("sensor-a", 601)]);
    event.availability.aggregator = true;
    let stage = DecisionEngine::new()
        .evaluate(
            &event,
            &t.policy,
            &t.calibration,
            &mut RuleReasoner { confidence: 0.8 },
            &Fixed(11000),
        )
        .unwrap();
    let (b, db) = attest(&event, &stage, &t, &keys).unwrap();
    let qb = Request {
        context: Context::from(&event),
        now_ms: 11000,
        current: true,
        heads: b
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
    assert!(
        checker::check(&b, Some(&db), &t, &qb)
            .outcome
            .starts_with("verified_")
    );
    let env = register_envelope(&t, &keys, [1, 1], 9000, 39000).unwrap();
    let reg = register(&a, &da, &t, &keys, &env, &qa).unwrap();
    let c = Challenge {
        recipient: "auditor".into(),
        nonce: "33".repeat(32),
        counter: 0,
        current: qb.context.clone(),
        registration_id: registration_id(&reg),
        expires_at_ms: 38000,
    };
    assert!(
        prove((&a, &da), (&b, &db), &t, &env, &reg, &c, &qb)
            .unwrap_err()
            .contains("exactly two")
    );
    let path = temp("stale-lock");
    let verifier = Verifier::open(&path).unwrap();
    std::fs::write(path.join("reuse-state.lock"), b"synthetic held lock").unwrap();
    assert!(
        verifier
            .activate(&env, &t, 11000)
            .unwrap_err()
            .contains("exclusive reuse state")
    );
    assert!(path.join("reuse-state.lock").exists());
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn exact_record_uses_the_existing_separate_journal_authorization_gate() {
    let (t, keys) = trust();
    let (r, d, q) = record(&t, &keys, "exact-journal", 11000, [600, 620]);
    let path = temp("exact-journal");
    let mut journal = audit::Journal::open(&path, &t, &keys, None).unwrap();
    journal
        .append(audit::Event {
            kind: audit::Kind::Attempt,
            context: q.context.clone(),
            proposal_id: Some(canonical::id("proposal", &r.proposal.payload)),
            outcome: "verified_current_awaiting_recording".into(),
            at_ms: 11000,
        })
        .unwrap();
    let mut wrong_head = q.clone();
    wrong_head.heads.insert("sensor-a".into(), "00".repeat(32));
    assert!(
        journal
            .authorize(&r, &d, &wrong_head, &Fixed(11001))
            .is_err()
    );
    let receipt = journal.authorize(&r, &d, &q, &Fixed(11001)).unwrap();
    assert_eq!(receipt.payload.checkpoint.payload.sequence, 2);
    assert!(journal.authorize(&r, &d, &q, &Fixed(11002)).is_err());
    let pin = journal.checkpoint.clone();
    drop(journal);
    audit::verify(&path, &t, Some(&pin)).unwrap();
    audit::verify_release(&receipt, &r, &t, &path, Some(&pin)).unwrap();
    std::fs::remove_dir_all(path).unwrap();
}
