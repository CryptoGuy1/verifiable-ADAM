use std::{collections::BTreeMap, path::Path, time::Instant};
use veri_adam_agents::weighted::Runtime;
use veri_adam_decision::{calibration::calibrate, fixtures, reasoner::RuleReasoner, *};
use veri_adam_records::{
    warrant::registration_id,
    warrant_state::{OrdinaryVerifier, Verifier},
    *,
};

fn write<T: serde::Serialize>(directory: &Path, name: &str, value: &T) -> Result<(), String> {
    std::fs::write(
        directory.join(name),
        serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())
}
fn main() -> Result<(), String> {
    let destination = std::env::args()
        .nth(1)
        .ok_or("supply a new output directory")?;
    let directory = Path::new(&destination);
    std::fs::create_dir(directory).map_err(|e| format!("new output directory required: {e}"))?;
    let start = Instant::now();
    let (keys, registry) = Keyring::local()?;
    let trust = Trust {
        registry,
        policy: fixtures::exact_policy(),
        calibration: calibrate(&fixtures::calibration_data())?,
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
    )?;
    let old = runtime.round(
        fixtures::event(
            "actor-reuse-old",
            10000,
            &[("sensor-a", 600), ("sensor-b", 620)],
        ),
        false,
    )?;
    let current_started = Instant::now();
    let new = runtime.round(
        fixtures::event(
            "actor-reuse-new",
            11000,
            &[("sensor-a", 601), ("sensor-b", 619)],
        ),
        false,
    )?;
    let actor_setup_ns = start.elapsed().as_nanos();
    for round in [&old, &new] {
        if !round
            .verification
            .as_ref()
            .ok_or("missing actor check")?
            .outcome
            .starts_with("verified_")
            || round
                .record
                .as_ref()
                .ok_or("missing actor record")?
                .ballots
                .len()
                != 3
        {
            return Err("actual actor processing or fresh ballots failed".into());
        }
    }
    let timer = Instant::now();
    let (envelope, registration) = runtime.register_reuse(&old, [1, 1], 9000, 39000)?;
    let registration_ns = timer.elapsed().as_nanos();
    let timer = Instant::now();
    let (rival_envelope, rival_registration) = runtime.register_reuse(&old, [1, 1], 9000, 39000)?;
    let ordinary_registration_ns = timer.elapsed().as_nanos();
    if registration_id(&rival_registration) != registration_id(&registration)
        || canonical::id("drift-envelope", &rival_envelope)
            != canonical::id("drift-envelope", &envelope)
    {
        return Err("matched registration bytes disagree".into());
    }
    let verifier = Verifier::open(&directory.join("candidate-state"))?;
    let timer = Instant::now();
    verifier.activate(&envelope, &trust, 11000)?;
    let c = verifier.challenge(
        "synthetic-external-auditor",
        &registration_id(&registration),
        &new.request.as_ref().unwrap().context,
        11000,
        38000,
    )?;
    let state_setup_ns = timer.elapsed().as_nanos();
    let ordinary_dir = directory.join("ordinary-state");
    std::fs::create_dir(&ordinary_dir).map_err(|e| e.to_string())?;
    let timer = Instant::now();
    std::fs::copy(
        directory.join("candidate-state/reuse-state.json"),
        ordinary_dir.join("reuse-state.json"),
    )
    .map_err(|e| e.to_string())?;
    let paired_state_copy_ns = timer.elapsed().as_nanos();
    let mut ordinary = OrdinaryVerifier::open(&ordinary_dir)?;
    let timer = Instant::now();
    let evidence = runtime.certify_reuse(&old, &new, &envelope, &registration, &c)?;
    let candidate_generation_ns = timer.elapsed().as_nanos();
    let timer = Instant::now();
    let rival_evidence = runtime.certify_reuse(&old, &new, &envelope, &registration, &c)?;
    let ordinary_generation_ns = timer.elapsed().as_nanos();
    let mut request = new.request.clone().unwrap();
    request.now_ms = 11000 + current_started.elapsed().as_millis() as u64;
    let timer = Instant::now();
    let candidate_report = verifier.accept(&evidence, &trust, &request)?;
    let candidate_verification_state_ns = timer.elapsed().as_nanos();
    request.now_ms = 11000 + current_started.elapsed().as_millis() as u64;
    let timer = Instant::now();
    let ordinary_report = ordinary.accept(&rival_evidence, &trust, &request)?;
    let ordinary_verification_state_index_ns = timer.elapsed().as_nanos();
    if candidate_report.projection != ordinary_report.projection {
        return Err("matched ordinary verifier disagrees".into());
    }
    let timer = Instant::now();
    request.now_ms = 11000 + current_started.elapsed().as_millis() as u64;
    let replay_refused = verifier.accept(&evidence, &trust, &request).is_err();
    let replay_refusal_ns = timer.elapsed().as_nanos();
    request.now_ms = 11000 + current_started.elapsed().as_millis() as u64;
    let timer = Instant::now();
    let ordinary_replay_refused = ordinary.accept(&rival_evidence, &trust, &request).is_err();
    let ordinary_replay_refusal_ns = timer.elapsed().as_nanos();
    request.now_ms = 11000 + current_started.elapsed().as_millis() as u64;
    let timer = Instant::now();
    let wider = runtime.register_reuse(&old, [2, 2], 9000, 39000)?.0;
    verifier.activate(&wider, &trust, request.now_ms)?;
    let maintenance_ns = timer.elapsed().as_nanos();
    let configuration_change_refused = verifier.accept(&evidence, &trust, &request).is_err();
    request.now_ms = 11000 + current_started.elapsed().as_millis() as u64;
    let timer = Instant::now();
    let ordinary_wider = runtime.register_reuse(&old, [2, 2], 9000, 39000)?.0;
    ordinary
        .verifier
        .activate(&ordinary_wider, &trust, request.now_ms)?;
    let ordinary_maintenance_ns = timer.elapsed().as_nanos();
    let ordinary_configuration_change_refused =
        ordinary.accept(&rival_evidence, &trust, &request).is_err();
    let mut expired = request.clone();
    expired.now_ms = evidence.warrant.statement.expires_at_ms;
    let expiry_refused = ordinary.accept(&rival_evidence, &trust, &expired).is_err();
    if !(replay_refused
        && ordinary_replay_refused
        && configuration_change_refused
        && ordinary_configuration_change_refused
        && expiry_refused)
    {
        return Err("declared replay/configuration/late-attempt refusal failed".into());
    }
    let export = serde_json::to_vec(&evidence).map_err(|e| e.to_string())?;
    let timer = Instant::now();
    write(directory, "evidence.json", &evidence)?;
    write(directory, "trust.json", &trust)?;
    write(directory, "request.json", &request)?;
    let export_storage_ns = timer.elapsed().as_nanos();
    let report = serde_json::json!({
        "kind": "synthetic-local-complete-projection-reuse-feasibility",
        "arithmetic": "exact-p2-v1; protocol-v3",
        "advisory_temporal_contract": "recorded-check-instant-only",
        "candidate": candidate_report, "ordinary": ordinary_report,
        "replay_refused": replay_refused, "active_envelope_change_refused": configuration_change_refused,
        "ordinary_replay_refused": ordinary_replay_refused,
        "ordinary_active_envelope_change_refused": ordinary_configuration_change_refused,
        "late_old_configuration_attempt_refused": expiry_refused,
        "actor_setup_two_rounds_ns": actor_setup_ns, "registration_full_old_check_ns": registration_ns,
        "ordinary_registration_full_old_check_ns": ordinary_registration_ns,
        "state_activation_challenge_ns": state_setup_ns, "paired_offline_state_copy_ns": paired_state_copy_ns,
        "candidate_proof_generation_ns": candidate_generation_ns, "ordinary_proof_generation_ns": ordinary_generation_ns,
        "candidate_verification_state_ns": candidate_verification_state_ns,
        "ordinary_verification_state_index_ns": ordinary_verification_state_index_ns,
        "replay_refusal_ns": replay_refusal_ns, "envelope_registration_activation_maintenance_ns": maintenance_ns,
        "ordinary_replay_refusal_ns": ordinary_replay_refusal_ns,
        "ordinary_envelope_activation_maintenance_ns": ordinary_maintenance_ns,
        "export_storage_ns": export_storage_ns, "export_bytes": export.len(),
        "auxiliary_commitments": evidence.warrant.proof.auxiliary.len(),
        "boolean_proof_bytes": evidence.warrant.proof.boolean_proof.len() / 2,
        "integer_proof_bytes": evidence.warrant.proof.integer_proof.len() / 2,
        "limits": [
            "owner-authorized 18 Dec 2026 08:50Z: advisory valid at recorded checked_at_ms only, durable observation before reporting; no return/delivery/later-use validity; separate currentness/authorization before use remains mandatory",
            "one local synthetic attempt per path; fixed candidate-first order; not confirmatory or superiority evidence",
            "ordinary receives identical signed records/config/envelope/challenge/initial replay state and the same complete proof relation",
            "state copy is an explicitly synthetic paired offline harness, not independent deployment or rollback custody",
            "both paths incur registration, state setup, record generation, proof generation, verification, retention, refusal and maintenance; shared costs are listed separately",
            "record generation still executes the fresh actor pipeline; no avoided model or agent computation is claimed",
            "generator preparation is included on the first proof generation path; later path is warm; no timing advantage inference",
            "two witness-bearing proof generations do not satisfy the 1000-operation primitive pilot or a held-out comparison",
            "trusted local clock/head/config/state storage; no remote authenticated service, protected rollback pin, physical sensing or full-private-process assurance",
            "external export excludes authorized disclosures/readings/openings; declared projection/identity/timestamp/config/linkage leakage remains",
            "energy, peak RAM, total process CPU and deployment feasibility unmeasured; no Pi campaign"
        ]
    });
    write(directory, "report.json", &report)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
    );
    Ok(())
}
