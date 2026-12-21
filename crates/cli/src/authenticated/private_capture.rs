use super::{read, write};
use serde::{Deserialize, Serialize};
use std::path::Path;
use veri_adam_agents::weighted::Round;
use veri_adam_records::{Context, Record, Request, Trust, canonical, private};

const FILE: &str = "private-check.json";

#[cfg(test)]
mod tests;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ClockSource {
    SyntheticRoundBasePlusProofElapsedMs(u64),
    ControlledBasePlusSuppliedMs(u64),
}

impl ClockSource {
    fn delta(&self) -> u64 {
        match self {
            Self::SyntheticRoundBasePlusProofElapsedMs(ms)
            | Self::ControlledBasePlusSuppliedMs(ms) => *ms,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Checked {
    clock: ClockSource,
    request: Request,
    result: private::ClaimReport,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "stage", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Attempt {
    Checked(Box<Checked>),
    ProofUnavailable { reason: String },
    NotRun { reason: String },
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Capture {
    schema_version: u8,
    context: Context,
    trust_id: String,
    record_id: Option<String>,
    proof_id: Option<String>,
    base_request_id: Option<String>,
    attempt_id: String,
    attempt: Attempt,
}

pub(super) fn run(round: &mut Round, trust: &Trust) -> Attempt {
    let (Some(record), Some(disclosure), Some(request)) =
        (&round.record, &round.disclosure, &round.request)
    else {
        return Attempt::NotRun {
            reason: round.reason.clone(),
        };
    };
    let began = std::time::Instant::now();
    let proof = match private::prove(record, disclosure, trust, request) {
        Ok(proof) => proof,
        Err(reason) => {
            println!(
                "{}: private predicate withheld: {reason}",
                round.event.event_id
            );
            return Attempt::ProofUnavailable { reason };
        }
    };
    let proof_request = request.clone();
    let elapsed = began.elapsed().as_millis() as u64;
    let checked = check(
        record,
        &proof,
        trust,
        proof_request,
        ClockSource::SyntheticRoundBasePlusProofElapsedMs(elapsed),
    );
    round.private_verification = Some(checked.result.clone());
    round.private_proof = Some(proof);
    Attempt::Checked(Box::new(checked))
}

fn check(
    record: &Record,
    proof: &private::PrivateProof,
    trust: &Trust,
    mut request: Request,
    clock: ClockSource,
) -> Checked {
    request.now_ms = request.now_ms.saturating_add(clock.delta());
    let result = private::check(record, proof, trust, &request);
    Checked {
        clock,
        request,
        result,
    }
}

pub(super) fn save(
    case: &Path,
    round: &Round,
    trust: &Trust,
    attempt: Attempt,
) -> Result<(), String> {
    write(
        case,
        FILE,
        &Capture {
            schema_version: 1,
            context: Context::from(&round.event),
            trust_id: canonical::id("trust", trust),
            record_id: round.record.as_ref().map(|r| canonical::id("record", r)),
            proof_id: round
                .private_proof
                .as_ref()
                .map(|p| canonical::id("private-proof", p)),
            base_request_id: round.request.as_ref().map(|q| canonical::id("request", q)),
            attempt_id: canonical::id("private-check-attempt-v1", &attempt),
            attempt,
        },
    )
}

fn load<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    read(path.to_str().ok_or("non-UTF-8 case path")?)
}

fn recheck(case: &Path) -> Result<private::ClaimReport, String> {
    let path = case.join(FILE);
    if !path.try_exists().map_err(|e| e.to_string())? {
        return Err("exact private replay unavailable: no private-check.json; base request is not a substitute".into());
    }
    let capture: Capture = load(&path)?;
    if capture.schema_version != 1 {
        return Err("unsupported private check schema".into());
    }
    if capture.attempt_id != canonical::id("private-check-attempt-v1", &capture.attempt) {
        return Err("private check attempt mismatch".into());
    }
    let checked = match capture.attempt {
        Attempt::Checked(checked) => checked,
        Attempt::ProofUnavailable { reason } | Attempt::NotRun { reason } => {
            return Err(format!("exact private replay unavailable: {reason}"));
        }
    };
    let record: Record = load(&case.join("record.json"))?;
    let proof: private::PrivateProof = load(&case.join("private-proof.json"))?;
    let trust: Trust = load(&case.join("../trust.json"))?;
    let base: Request = load(&case.join("request.json"))?;
    let saved: serde_json::Value = load(&case.join("private-verification.json"))?;
    if capture.context != checked.request.context
        || capture.trust_id != canonical::id("trust", &trust)
        || capture.record_id != Some(canonical::id("record", &record))
        || capture.proof_id != Some(canonical::id("private-proof", &proof))
        || capture.base_request_id != Some(canonical::id("request", &base))
        || checked.request.context != base.context
        || checked.request.current != base.current
        || checked.request.heads != base.heads
        || checked.request.now_ms != base.now_ms.saturating_add(checked.clock.delta())
        || saved != serde_json::to_value(&checked.result).map_err(|e| e.to_string())?
    {
        return Err("private check input or result association mismatch".into());
    }
    let result = private::check(&record, &proof, &trust, &checked.request);
    if saved != serde_json::to_value(&result).map_err(|e| e.to_string())? {
        return Err("replayed private result differs from recorded result".into());
    }
    Ok(result)
}

pub fn replay(case: &str) -> Result<bool, String> {
    let result = recheck(Path::new(case))?;
    println!(
        "{}",
        serde_json::json!({"exact_replay_matches": true, "result": result})
    );
    Ok(result.accepted)
}
