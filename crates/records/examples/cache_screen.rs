//! Local acceptance and conventional-cache screen, not confirmatory Pi evidence.
mod screen_support;
use screen_support::*;
use serde::Serialize;
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
    time::Instant,
};
use veri_adam_decision::Classification::{self, Anomaly, Normal};
use veri_adam_records::{Request, Trust, audit, checker, reuse};

#[derive(Clone, Debug, PartialEq, Serialize)]
struct Expected {
    outcome: String,
    fusion: Option<Classification>,
    crew: Option<Classification>,
}
fn ok(f: Classification, c: Classification) -> Expected {
    Expected {
        outcome: "verified_current_awaiting_recording".into(),
        fusion: Some(f),
        crew: Some(c),
    }
}
fn no(outcome: &str) -> Expected {
    Expected {
        outcome: outcome.into(),
        fusion: None,
        crew: None,
    }
}
fn projection(r: &checker::Report) -> Expected {
    Expected {
        outcome: r.outcome.clone(),
        fusion: r.fusion_classification,
        crew: r.crew_classification,
    }
}
#[derive(Default, Serialize)]
struct Timing {
    queries: u64,
    updates: u64,
    query_ns: u128,
    update_ns: u128,
}
struct Candidate {
    name: &'static str,
    engine: reuse::Dependencies,
    timing: Timing,
}
struct Runner {
    candidates: Vec<Candidate>,
    oracle: Oracle,
    errors: Vec<serde_json::Value>,
    b1: Timing,
    checks: u64,
    updates: u64,
    rotation: usize,
}
impl Runner {
    fn new(capacity: usize, rotation: usize) -> Self {
        let variants = [
            (
                "current_b3_equals_ordinary_indexed",
                reuse::Dependencies::new(capacity),
            ),
            (
                "ordinary_minimum_expiry",
                reuse::Dependencies::conventional(capacity, 0, false),
            ),
            (
                "ordinary_scheduled_expiry",
                reuse::Dependencies::conventional(capacity, 0, true),
            ),
            (
                "ordinary_positive_signatures",
                reuse::Dependencies::conventional(capacity, 1024, false),
            ),
            (
                "ordinary_scheduled_and_signatures",
                reuse::Dependencies::conventional(capacity, 1024, true),
            ),
        ];
        Self {
            candidates: variants
                .into_iter()
                .map(|(name, engine)| Candidate {
                    name,
                    engine,
                    timing: Timing::default(),
                })
                .collect(),
            oracle: Oracle::new(capacity),
            errors: vec![],
            b1: Timing::default(),
            checks: 0,
            updates: 0,
            rotation,
        }
    }
    fn update(&mut self, label: &str, t: &Trust, h: &BTreeMap<String, String>, now: u64) {
        let expected = self.oracle.update(t, h, now);
        let active = self.oracle.ids();
        for k in 0..self.candidates.len() {
            let i = (k + self.rotation) % self.candidates.len();
            let c = &mut self.candidates[i];
            let start = Instant::now();
            let actual = c
                .engine
                .update(t, h, now)
                .into_iter()
                .map(|v| v.claim_id)
                .collect::<BTreeSet<_>>();
            c.timing.update_ns += start.elapsed().as_nanos();
            c.timing.updates += 1;
            if actual != expected
                || c.engine.active_ids() != active
                || c.engine.expiry_entries() > active.len()
            {
                self.errors.push(json!({"phase":"update","label":label,"candidate":c.name,"expected":expected,
                    "actual":actual,"expected_active":active,"actual_active":c.engine.active_ids()}));
            }
        }
        self.updates += 1;
        self.rotation += 1;
    }
    fn query(&mut self, label: &str, c: &Case, t: &Trust, q: &Request, expected: Expected) {
        let start = Instant::now();
        let reference = checker::check(&c.r, Some(&c.d), t, q);
        self.b1.query_ns += start.elapsed().as_nanos();
        self.b1.queries += 1;
        if projection(&reference) != expected
            || reference.private_proof_verified
            || reference.action_released
        {
            self.errors
                .push(json!({"phase":"b1","label":label,"expected":expected,"actual":reference}));
        }
        self.oracle
            .register(c, expected.outcome == "verified_current_awaiting_recording");
        let active = self.oracle.ids();
        for k in 0..self.candidates.len() {
            let i = (k + self.rotation) % self.candidates.len();
            let candidate = &mut self.candidates[i];
            let start = Instant::now();
            let actual = candidate.engine.check(&c.r, &c.d, t, q);
            candidate.timing.query_ns += start.elapsed().as_nanos();
            candidate.timing.queries += 1;
            if projection(&actual) != expected
                || actual.private_proof_verified
                || actual.action_released
                || candidate.engine.active_ids() != active
            {
                self.errors.push(json!({"phase":"query","label":label,"candidate":candidate.name,"expected":expected,
                    "actual":actual,"expected_active":active,"actual_active":candidate.engine.active_ids()}));
            }
        }
        self.checks += 1;
        self.rotation += 1;
    }
    fn report(&self) -> serde_json::Value {
        json!({"passed":self.errors.is_empty(),"checks":self.checks,"updates":self.updates,"b1":self.b1,"errors":self.errors,
            "candidates":self.candidates.iter().map(|c|json!({"name":c.name,"timing":c.timing,
                "cache_work":c.engine.cache.work,"index_work":c.engine.work,
                "signature_cache_hits_bytes_entries":c.engine.cache.signature_work(),
                "active":c.engine.active_claims(),"expiry_entries":c.engine.expiry_entries()})).collect::<Vec<_>>()})
    }
}
fn write(path: &Path, v: &impl Serialize) {
    let f = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
        .unwrap();
    serde_json::to_writer_pretty(f, v).unwrap();
}

fn acceptance(keys: &veri_adam_records::Keyring, t: &Trust) -> serde_json::Value {
    let normal = make(keys, t, 0, (790, 830), Normal, false, false, false);
    let mut rows = vec![];
    let mut test = |name: &str, c: Case, trust: Trust, expected: Expected| {
        let mut r = Runner::new(4, rows.len());
        r.update(name, &trust, &c.q.heads, c.q.now_ms);
        r.query(name, &c, &trust, &c.q, expected.clone());
        r.query(
            &format!("{name}-repeat"),
            &c,
            &trust,
            &c.q,
            expected.clone(),
        );
        rows.push(
            json!({"name":name,"input":c,"trust":trust,"expected":expected,"report":r.report()}),
        );
    };
    test("normal", normal.clone(), t.clone(), ok(Normal, Normal));
    test(
        "weighted-anomaly",
        make(keys, t, 0, (900, 500), Anomaly, false, false, false),
        t.clone(),
        ok(Anomaly, Anomaly),
    );
    test(
        "authentic-majority-anomaly-disagrees",
        make(keys, t, 0, (700, 400), Anomaly, true, false, false),
        t.clone(),
        ok(Normal, Anomaly),
    );
    test(
        "authentic-majority-normal-disagrees",
        make(keys, t, 0, (700, 1300), Normal, false, false, false),
        t.clone(),
        ok(Anomaly, Normal),
    );
    test(
        "degraded-agree",
        make(keys, t, 0, (900, 850), Anomaly, false, true, false),
        t.clone(),
        ok(Anomaly, Anomaly),
    );
    test(
        "degraded-split",
        make(keys, t, 0, (900, 850), Normal, false, true, false),
        t.clone(),
        no("unconfirmed"),
    );
    test(
        "missing-ballot-agreeing-pair",
        make(keys, t, 0, (900, 500), Anomaly, false, false, true),
        t.clone(),
        ok(Anomaly, Anomaly),
    );
    test(
        "fixed-quorum-missing-ballot-split",
        make(keys, t, 0, (790, 900), Anomaly, false, false, true),
        t.clone(),
        no("unconfirmed"),
    );
    for attack in [
        "signature",
        "observation",
        "opening",
        "duplicate",
        "impersonation",
        "cross-event",
        "nonce",
        "signed-quorum",
        "signed-action",
        "signed-fusion",
        "signed-governance",
        "trace",
        "missing-support",
    ] {
        let mut c = normal.clone();
        match attack {
            "signature" => c.r.ballots[0].signature = "00".repeat(64),
            "observation" => c.r.observations[0].payload.sequence = Some(999),
            "opening" => c.d.openings[0].co2_ppm += 1,
            "duplicate" => c.r.ballots.push(c.r.ballots[0].clone()),
            "impersonation" => c.r.ballots[0].payload.voter_id = "unknown-role".into(),
            "cross-event" => c.q.context.event_id = "other-event".into(),
            "nonce" => c.q.context.nonce = "ab".repeat(32),
            "signed-quorum" => {
                c.r.proposal.payload.quorum = 1;
                resign(&mut c, keys, t);
            }
            "signed-action" => {
                c.r.proposal
                    .payload
                    .final_decision
                    .as_mut()
                    .unwrap()
                    .recommended_action = "UnapprovedAction".into();
                resign(&mut c, keys, t);
            }
            "signed-fusion" => {
                c.r.proposal.payload.fusion_classification = Anomaly;
                resign(&mut c, keys, t);
            }
            "signed-governance" => {
                c.r.proposal.payload.governance_accepted = false;
                resign(&mut c, keys, t);
            }
            "trace" => {
                c.d.stage
                    .local_recommendation
                    .as_mut()
                    .unwrap()
                    .recommendation
                    .reasoning = "forged text".into()
            }
            "missing-support" => {
                c.r.observations.pop();
            }
            _ => unreachable!(),
        }
        test(attack, c, t.clone(), no("rejected"));
    }
    for change in [
        "policy-version",
        "policy-content",
        "registry-version",
        "revocation",
        "calibration-version",
        "calibration-content",
        "role-assignment",
    ] {
        let mut trust = t.clone();
        match change {
            "policy-version" => trust.policy.version += 1,
            "policy-content" => trust.policy.threshold_ppm += 1,
            "registry-version" => trust.registry.version += 1,
            "revocation" => trust.registry.members[0].revoked = true,
            "calibration-version" => trust.calibration.version += 1,
            "calibration-content" => trust.calibration.provenance.push_str(" changed"),
            "role-assignment" => {
                trust.voters.insert(
                    veri_adam_decision::VotingRole::Sensor,
                    "decision-role".into(),
                );
            }
            _ => unreachable!(),
        }
        test(change, normal.clone(), trust, no("rejected"));
    }
    for (name, time, current, missing, tamper, expected) in [
        (
            "before-expiry",
            39999,
            true,
            false,
            false,
            ok(Normal, Normal),
        ),
        ("at-expiry", 40000, true, false, false, no("unconfirmed")),
        ("after-expiry", 40001, true, false, false, no("unconfirmed")),
        (
            "historical-expired",
            40001,
            false,
            true,
            false,
            Expected {
                outcome: "verified_historical_awaiting_recording".into(),
                fusion: Some(Normal),
                crew: Some(Normal),
            },
        ),
        (
            "before-completion",
            9999,
            true,
            false,
            false,
            no("rejected"),
        ),
        ("dropout", 10001, true, true, false, no("unconfirmed")),
        (
            "invalid-signature-and-expired",
            40000,
            true,
            false,
            true,
            no("rejected"),
        ),
        (
            "invalid-signature-and-dropout",
            10001,
            true,
            true,
            true,
            no("rejected"),
        ),
    ] {
        let mut c = normal.clone();
        c.q.now_ms = time;
        c.q.current = current;
        if missing {
            c.q.heads.clear();
        }
        if tamper {
            c.r.ballots[0].signature = "00".repeat(64);
        }
        test(name, c, t.clone(), expected);
    }
    // Warm genuine certificates before perturbations: signature hits must never
    // hide changes to keys, payload, policy, openings, quorum or event binding.
    for mutation in ["signature", "key", "policy", "opening", "context"] {
        let mut r = Runner::new(4, 0);
        r.update("warm", t, &normal.q.heads, 10000);
        r.query("warm", &normal, t, &normal.q, ok(Normal, Normal));
        let mut c = normal.clone();
        let mut trust = t.clone();
        match mutation {
            "signature" => c.r.observations[0].signature = "00".repeat(64),
            "key" => {
                trust.registry.members[0].public_key = trust.registry.members[1].public_key.clone()
            }
            "policy" => trust.policy.threshold_ppm += 1,
            "opening" => c.d.openings[0].co2_ppm += 1,
            "context" => c.q.context.event_id = "replay".into(),
            _ => unreachable!(),
        }
        r.update(mutation, &trust, &c.q.heads, 10001);
        r.query(mutation, &c, &trust, &c.q, no("rejected"));
        rows.push(json!({"name":format!("warm-{mutation}"),"original":normal,"input":c,"trust":trust,"report":r.report()}));
    }
    let other = make(keys, t, 1, (790, 830), Normal, false, false, false);
    let mut r = Runner::new(4, 0);
    let mut h = normal.q.heads.clone();
    h.extend(other.q.heads.clone());
    r.update("both-groups", t, &h, 10000);
    for c in [&normal, &other] {
        let mut q = c.q.clone();
        q.heads = h.clone();
        r.query("both-accepted", c, t, &q, ok(Normal, Normal));
    }
    h.insert("unrelated-light".into(), "ff".repeat(32));
    r.update("unrelated-retain", t, &h, 10001);
    // A genuinely new event/sample sequence, not substitution into an old claim.
    let mut event = normal.d.event.clone();
    event.event_id = "renewed-event".into();
    event.nonce = veri_adam_records::fresh_nonce().unwrap();
    event.started_at_ms = 20000;
    for reading in &mut event.readings {
        reading.captured_at_ms = 20000;
        reading.sequence += 1;
        reading.evidence_id = format!("renewed-{}", reading.source_id);
    }
    let stage = veri_adam_decision::DecisionEngine::new()
        .evaluate(
            &event,
            &t.policy,
            &t.calibration,
            &mut Chosen(Normal),
            &Fixed(20000),
        )
        .unwrap();
    let (record, disclosure) = veri_adam_records::attest(&event, &stage, t, keys).unwrap();
    let new = Case {
        q: Request {
            context: veri_adam_records::Context::from(&event),
            now_ms: 20000,
            current: true,
            heads: heads(&record),
        },
        r: record,
        d: disclosure,
    };
    h.extend(new.q.heads.clone());
    r.update("new-authenticated-support", t, &h, 20000);
    for (label, c, expected) in [
        ("old-withdrawn", &normal, no("unconfirmed")),
        ("disjoint-retained", &other, ok(Normal, Normal)),
        ("new-supported", &new, ok(Normal, Normal)),
    ] {
        let mut q = c.q.clone();
        q.heads = h.clone();
        q.now_ms = 20000;
        r.query(label, c, t, &q, expected);
    }
    let mut changed = t.clone();
    changed.policy.version += 1;
    r.update("configuration-withdraws-all", &changed, &h, 20001);
    for c in [&other, &new] {
        let mut q = c.q.clone();
        q.heads = h.clone();
        q.now_ms = 20001;
        r.query("config-reject", c, &changed, &q, no("rejected"));
    }
    rows.push(json!({"name":"selective-renewal-configuration","original":normal,"disjoint":other,"renewed":new,"report":r.report()}));
    let mut restarted = Runner::new(4, 0);
    restarted.update("restart", t, &normal.q.heads, 10000);
    restarted.query(
        "restart-rechecks",
        &normal,
        t,
        &normal.q,
        ok(Normal, Normal),
    );
    let fresh_signatures = restarted
        .candidates
        .iter()
        .all(|c| c.engine.cache.work.signatures_verified == 6);
    if !fresh_signatures {
        restarted.errors.push(
            json!({"phase":"restart","reason":"fresh instance did not perform all six signatures"}),
        );
    }
    rows.push(json!({"name":"restart-discards-all-reuse","report":restarted.report()}));
    json!({"passed":rows.iter().all(|r|r["report"]["passed"]==true),"scenarios":rows})
}

fn publication(output: &Path, keys: &veri_adam_records::Keyring, t: &Trust) -> serde_json::Value {
    use veri_adam_decision::Clock;
    struct Sequence {
        times: Vec<u64>,
        index: std::cell::Cell<usize>,
    }
    impl Clock for Sequence {
        fn now_ms(&self) -> u64 {
            let i = self.index.get();
            self.index.set(i + 1);
            self.times[i.min(self.times.len() - 1)]
        }
    }
    let c = make(keys, t, 0, (790, 830), Normal, false, false, false);
    let mut rows = vec![];
    for (name, times, expected) in [
        ("valid-and-duplicate", vec![10000, 10001, 10002], true),
        ("ack-at-expiry", vec![39999, 40000], false),
        ("sign-at-expiry", vec![39998, 39999, 40000], false),
        ("clock-rollback", vec![10001, 10000], false),
        ("historical", vec![10000], false),
        ("replacement-before-publication", vec![10000], false),
    ] {
        let mut q = c.q.clone();
        if name == "historical" {
            q.current = false;
        }
        if name == "replacement-before-publication" {
            q.heads.insert("sensor-a".into(), "ab".repeat(32));
        }
        let dir = output.join(format!("journal-{name}"));
        let mut j = audit::Journal::open(&dir, t, keys, None).unwrap();
        let result = j.authorize(
            &c.r,
            &c.d,
            &q,
            &Sequence {
                times,
                index: std::cell::Cell::new(0),
            },
        );
        let mut passed = result.is_ok() == expected;
        if let Ok(receipt) = &result {
            write(&dir.join("receipt.json"), receipt);
        }
        if expected {
            passed &= j.authorize(&c.r, &c.d, &q, &Fixed(10003)).is_err();
        }
        let checkpoint = j.checkpoint.clone();
        drop(j);
        let receipt_verification = result
            .as_ref()
            .ok()
            .map(|receipt| audit::verify_release(receipt, &c.r, t, &dir, Some(&checkpoint)));
        passed &= receipt_verification.as_ref().is_none_or(|v| v.is_ok());
        passed &= audit::verify(&dir, t, Some(&checkpoint)).is_ok();
        let reopened = audit::Journal::open(&dir, t, keys, Some(&checkpoint));
        passed &= reopened.is_ok();
        rows.push(json!({"name":name,"passed":passed,"expected_authorization":expected,"authorized":result.is_ok(),"reason":result.err(),"receipt_verification":receipt_verification,"checkpoint":checkpoint}));
    }
    write(&output.join("publication-input.json"), &c);
    json!({"passed":rows.iter().all(|r|r["passed"]==true),"scenarios":rows,
        "live_remote_head_change_during_publication":{"status":"blocked-incomplete","reason":"authorize owns a serial local gate and a cloned trusted head snapshot; authenticated concurrent remote update transport and version recheck are absent"}})
}

fn main() -> std::process::ExitCode {
    let args = std::env::args().collect::<Vec<_>>();
    let publication_only = args.len() == 3 && args[1] == "--publication-only";
    if args.len() != 2 && !publication_only {
        eprintln!("usage: cache_screen [--publication-only] NEW_OUTPUT_DIRECTORY");
        return std::process::ExitCode::FAILURE;
    }
    let output = Path::new(if publication_only { &args[2] } else { &args[1] });
    fs::create_dir(output).unwrap();
    let (keys, t) = trust();
    if publication_only {
        write(&output.join("trust.json"), &t);
        let p = publication(output, &keys, &t);
        write(&output.join("publication.json"), &p);
        println!("publication-only regression: passed={}", p["passed"]);
        return if p["passed"] == true {
            std::process::ExitCode::SUCCESS
        } else {
            std::process::ExitCode::FAILURE
        };
    }
    let a = make(&keys, &t, 0, (790, 830), Normal, false, false, false);
    let b = make(&keys, &t, 1, (790, 830), Normal, false, false, false);
    let claims = (0..128)
        .map(|i| variant(if i % 2 == 0 { &a } else { &b }, &keys, &t))
        .collect::<Vec<_>>();
    write(&output.join("trust.json"), &t);
    write(&output.join("synthetic-claim-variants.json"), &claims);
    let acceptance = acceptance(&keys, &t);
    write(&output.join("acceptance.json"), &acceptance);
    let publication = publication(output, &keys, &t);
    write(&output.join("publication.json"), &publication);
    let mut all_passed = acceptance["passed"] == true && publication["passed"] == true;
    let mut cells = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output.join("cells.jsonl"))
        .unwrap();
    let mut count = 0;
    let mut total_checks = 0;
    let mut total_updates = 0;
    for n in [1usize, 16, 128] {
        for unrelated in [0usize, 128, 4096] {
            for fraction in [0.0f64, 0.01, 1.0] {
                for (queries, updates) in [(100usize, 1usize), (1, 1), (1, 100)] {
                    for cap_name in ["zero", "one", "working-set", "half"] {
                        let capacity = match cap_name {
                            "zero" => 0,
                            "one" => 1,
                            "working-set" => n,
                            _ => (n / 2).max(1),
                        };
                        let mut r = Runner::new(capacity, count);
                        let mut heads = heads(&a.r);
                        heads.extend(heads_for(&b));
                        heads.extend(
                            (0..unrelated).map(|i| (format!("unrelated-{i}"), "ab".repeat(32))),
                        );
                        r.update("initial", &t, &heads, 10000);
                        for c in claims.iter().take(n) {
                            r.query("admission", c, &t, &c.q, ok(Normal, Normal));
                        }
                        let after_admission = r.report();
                        let changed = (fraction * heads.len() as f64).ceil() as usize;
                        let mut keys_to_change = vec![
                            "sensor-a".to_string(),
                            "sensor-b".to_string(),
                            "sensor-c".to_string(),
                            "sensor-d".to_string(),
                        ];
                        keys_to_change.extend((0..unrelated).map(|i| format!("unrelated-{i}")));
                        keys_to_change.truncate(changed);
                        for j in 0..updates {
                            for key in &keys_to_change {
                                heads.insert(key.clone(), format!("replacement-{j}"));
                            }
                            r.update("updates", &t, &heads, 10001 + j as u64);
                        }
                        let now = 10000 + updates as u64;
                        for j in 0..queries {
                            let c = &claims[j % n];
                            let mut q = c.q.clone();
                            q.heads = heads.clone();
                            q.now_ms = now;
                            let fresh = heads_for(c).iter().all(|(s, id)| heads.get(s) == Some(id));
                            r.query(
                                "post-update",
                                c,
                                &t,
                                &q,
                                if fresh {
                                    ok(Normal, Normal)
                                } else {
                                    no("unconfirmed")
                                },
                            );
                        }
                        // Query every affected and retained claim, including those not selected
                        // in the declared query:update cost mix. Audit cost is reported separately.
                        let measured = r.report();
                        for c in claims.iter().take(n) {
                            let mut q = c.q.clone();
                            q.heads = heads.clone();
                            q.now_ms = now;
                            let fresh = heads_for(c).iter().all(|(s, id)| heads.get(s) == Some(id));
                            r.query(
                                "all-claims-audit",
                                c,
                                &t,
                                &q,
                                if fresh {
                                    ok(Normal, Normal)
                                } else {
                                    no("unconfirmed")
                                },
                            );
                        }
                        r.update("exact-expiry", &t, &heads, 40000);
                        for c in claims.iter().take(n) {
                            let mut q = c.q.clone();
                            q.heads = heads.clone();
                            q.now_ms = 40000;
                            r.query("expired-all", c, &t, &q, no("unconfirmed"));
                        }
                        let report = r.report();
                        all_passed &= report["passed"] == true;
                        total_checks += r.checks;
                        total_updates += r.updates;
                        let row = json!({"cell":count,"claims":n,"unrelated_heads":unrelated,"requested_changed_fraction":fraction,
            "changed_keys":changed,"head_keys":heads.len(),"queries":queries,"updates":updates,"capacity_name":cap_name,"capacity":capacity,
                            "after_admission":after_admission,"measured_before_audit":measured,"full_acceptance_report":report});
                        writeln!(cells, "{row}").unwrap();
                        cells.flush().unwrap();
                        count += 1;
                        if count % 36 == 0 {
                            println!("{count}/324 cells recorded; all_passed={all_passed}");
                        }
                    }
                }
            }
        }
    }
    write(
        &output.join("summary.json"),
        &json!({"all_passed":all_passed,"cells":count,"queries":total_checks,"updates":total_updates,
        "evidence_kind":"exposed-synthetic-local-development-screen","confirmatory":false,"distinct_contribution_established":false,
        "claim_variants":"salted proposals over two synthetic events with four logical sources; not independent trials or physical sensors",
        "timing_scope":"in-process elapsed update plus check; source generation, parse/export and reset excluded; not CPU, transport, proof, storage, energy or full event timing",
        "changed_fraction":"ceil(requested fraction times complete snapshot size); actual changed key counts reported, including rounding at small snapshots",
        "remaining_gaps":["live authenticated remote updates and concurrent-head publication gate","protected provisioning and rollback pins","physical validation","Pi cost/resource sessions","full-text novelty distinction"],
        "checker_source_sha256":veri_adam_protocol::digest(include_str!("../src/checker.rs").as_bytes()),
        "reuse_source_sha256":veri_adam_protocol::digest(include_str!("../src/reuse.rs").as_bytes()),
        "screen_source_sha256":veri_adam_protocol::digest(include_str!("cache_screen.rs").as_bytes())}),
    );
    println!("finished {count} cells; all_passed={all_passed}");
    if all_passed {
        std::process::ExitCode::SUCCESS
    } else {
        std::process::ExitCode::FAILURE
    }
}
fn heads_for(c: &Case) -> BTreeMap<String, String> {
    screen_support::heads(&c.r)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conventional_variants_preserve_adversarial_and_lifecycle_semantics() {
        let (keys, t) = trust();
        let report = acceptance(&keys, &t);
        assert_eq!(report["passed"], true, "{report}");
    }
}
