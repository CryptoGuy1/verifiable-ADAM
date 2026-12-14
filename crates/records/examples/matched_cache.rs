//! Development/pilot replay of actual v2 records. B3 and ordinary indexed
//! caching currently share a mechanism; they are deliberately not timed twice.
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::Path, process::ExitCode, time::Instant};
use veri_adam_records::{Disclosure, Record, Request, Trust, canonical, checker, reuse};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    record: Record,
    disclosure: Disclosure,
    trust: Trust,
    request: Request,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Step {
    name: String,
    family: String,
    case: String,
    reset: bool,
    expected: Semantic,
    /// Case names identify exact signed proposals, not independently sensed devices.
    expected_invalidated_cases: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Workload {
    schema_version: u32,
    evidence_kind: String,
    capacity: usize,
    cases: BTreeMap<String, Case>,
    steps: Vec<Step>,
}
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Semantic {
    outcome: String,
    fusion: Option<String>,
    crew: Option<String>,
    private_proof_verified: bool,
    action_released: bool,
}
fn semantic(r: &checker::Report) -> Semantic {
    let class = |c: Option<veri_adam_decision::Classification>| {
        c.map(|v| {
            serde_json::to_value(v)
                .unwrap()
                .as_str()
                .unwrap()
                .to_owned()
        })
    };
    Semantic {
        outcome: r.outcome.clone(),
        fusion: class(r.fusion_classification),
        crew: class(r.crew_classification),
        private_proof_verified: r.private_proof_verified,
        action_released: r.action_released,
    }
}
fn run() -> Result<bool, Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 4 {
        return Err("usage: matched_cache WORKLOAD.json NEW_REPORT.json SESSIONS".into());
    }
    let sessions: usize = args[3].parse()?;
    if sessions == 0 || Path::new(&args[2]).exists() {
        return Err("sessions must be positive and report path must be new".into());
    }
    let bytes = fs::read(&args[1])?;
    let w: Workload = serde_json::from_slice(&bytes)?;
    if w.schema_version != 1
        || w.evidence_kind != "exposed-development-replay"
        || w.steps.is_empty()
    {
        return Err(
            "only nonempty exposed development replays are supported; not confirmatory evidence"
                .into(),
        );
    }
    // Resolve all references before measuring or writing an output.
    for s in &w.steps {
        if !w.cases.contains_key(&s.case)
            || s.expected_invalidated_cases
                .iter()
                .any(|c| !w.cases.contains_key(c))
        {
            return Err(format!("unknown case in {}", s.name).into());
        }
    }
    let mut rows = Vec::new();
    let mut summaries = Vec::new();
    let mut all_passed = true;
    for session in 0..sessions {
        let mut ordinary = reuse::OrdinaryCache::new(w.capacity);
        let mut indexed = reuse::Dependencies::new(w.capacity);
        let mut conventional = reuse::Dependencies::conventional(w.capacity, 1024, true);
        let mut b1_signatures = 0usize;
        let mut b1_checks = 0usize;
        let mut resets = 0;
        for (i, step) in w.steps.iter().enumerate() {
            if step.reset {
                // Preserve cumulative work before replacing caches.
                summaries.push(serde_json::json!({"session":session,"segment_before":step.name,
                    "b2":ordinary.work,"indexed_cache":indexed.cache.work,"index_maintenance":indexed.work,
                    "conventional_cache":conventional.cache.work,"conventional_index":conventional.work,
                    "conventional_signature_cache":conventional.cache.signature_work()}));
                ordinary = reuse::OrdinaryCache::new(w.capacity);
                indexed = reuse::Dependencies::new(w.capacity);
                conventional = reuse::Dependencies::conventional(w.capacity, 1024, true);
                resets += 1;
            }
            let c = &w.cases[&step.case];
            let mut reports = BTreeMap::new();
            let mut times = BTreeMap::new();
            let mut invalidated = Vec::new();
            let mut update_ns = 0;
            let order: Vec<_> = (0..3).map(|j| (j + i + session) % 3).collect();
            for strategy in &order {
                let start = Instant::now();
                let (name, report) = match strategy {
                    0 => {
                        let r =
                            checker::check(&c.record, Some(&c.disclosure), &c.trust, &c.request);
                        b1_signatures += r.signatures_verified;
                        b1_checks += 1;
                        ("b1", r)
                    }
                    1 => (
                        "b2_direct",
                        ordinary.check(&c.record, &c.disclosure, &c.trust, &c.request),
                    ),
                    _ => {
                        let updating = Instant::now();
                        invalidated = indexed
                            .update(&c.trust, &c.request.heads, c.request.now_ms)
                            .into_iter()
                            .map(|v| v.claim_id)
                            .collect();
                        update_ns = updating.elapsed().as_nanos();
                        (
                            "ordinary_indexed_equals_current_b3",
                            indexed.check(&c.record, &c.disclosure, &c.trust, &c.request),
                        )
                    }
                };
                times.insert(name, start.elapsed().as_nanos());
                reports.insert(name, report);
            }
            invalidated.sort();
            let mut expected_ids: Vec<_> = step
                .expected_invalidated_cases
                .iter()
                .map(|n| canonical::id("proposal", &w.cases[n].record.proposal.payload))
                .collect();
            expected_ids.sort();
            expected_ids.dedup();
            let start = Instant::now();
            let mut ordinary_invalidated = conventional
                .update(&c.trust, &c.request.heads, c.request.now_ms)
                .into_iter()
                .map(|v| v.claim_id)
                .collect::<Vec<_>>();
            let ordinary_report =
                conventional.check(&c.record, &c.disclosure, &c.trust, &c.request);
            times.insert(
                "ordinary_scheduled_and_signatures",
                start.elapsed().as_nanos(),
            );
            ordinary_invalidated.sort();
            reports.insert("ordinary_scheduled_and_signatures", ordinary_report);
            let passed = reports.values().all(|r| semantic(r) == step.expected)
                && invalidated == expected_ids
                && ordinary_invalidated == expected_ids;
            all_passed &= passed;
            rows.push(
                serde_json::json!({"session":session,"step":step.name,"family":step.family,
                "passed":passed,"expected":step.expected,"reports":reports,"elapsed_ns":times,
                "order":order,"index_update_ns_included_in_total":update_ns,
                "invalidated":invalidated,"ordinary_invalidated":ordinary_invalidated,"expected_invalidated":expected_ids,
                "active_indexed_claims":indexed.active_claims()}),
            );
        }
        summaries.push(
            serde_json::json!({"session":session,"final_segment":true,"resets":resets,
            "b1_checks":b1_checks,"b1_signatures":b1_signatures,"b2":ordinary.work,
            "indexed_cache":indexed.cache.work,"index_maintenance":indexed.work,
            "conventional_cache":conventional.cache.work,"conventional_index":conventional.work,
            "conventional_signature_cache":conventional.cache.signature_work()}),
        );
    }
    let report = serde_json::json!({"schema_version":1,"all_passed":all_passed,
        "workload_sha256":veri_adam_protocol::digest(&bytes),"sessions":sessions,
        "evidence_kind":w.evidence_kind,"capacity":w.capacity,
        "comparison":"current B3 is the ordinary indexed-cache mechanism; no independent fourth algorithm",
        "confirmatory":false,"novelty_demonstrated":false,"energy_measured":false,
        "timing_scope":"in-process update plus lookup; parse/setup/export excluded; no transport, proof, journal, inference or release timing",
        "limitations":["B2 direct is an ablation without proactive withdrawal, not the strongest service-equivalent comparator",
            "B1 independently recomputes producer rules but is shared by cache misses; hand-authored expectations are also required",
            "proactive invalidation has independent expected proposal sets; only queried claims get full reference recomputation",
            "session repetition in one process is not independent environmental or device replication",
            "reset destruction/setup time is outside lookup timing; included work summaries span every segment"],
        "rows":rows,"work_segments":summaries});
    let file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&args[2])?;
    serde_json::to_writer_pretty(file, &report)?;
    println!(
        "{} checks; all_passed={all_passed}; development evidence only",
        w.steps.len() * sessions
    );
    Ok(all_passed)
}
fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
