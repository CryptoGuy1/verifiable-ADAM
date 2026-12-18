pub use crate::reuse_relation::RelationProof;
use crate::reuse_relation::{self, Relation};
use crate::*;
use curve25519_dalek::scalar::Scalar;
use serde::{Deserialize, Serialize};

const STATEMENT: &str = "complete-private-projection-reuse/exact-p2/v1";
pub fn config_id(t: &Trust) -> String {
    canonical::id("exact-reuse-configuration", t)
}
pub fn active_config_id(t: &Trust, e: &Signed<Envelope>) -> String {
    canonical::id(
        "active-exact-reuse-configuration",
        &(config_id(t), envelope_id(e)),
    )
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Envelope {
    pub version: u16,
    pub config_id: String,
    pub registrar: String,
    pub sources: [String; 2],
    pub delta_ppm: [u32; 2],
    pub valid_from_ms: u64,
    pub expires_at_ms: u64,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Projection {
    pub fused: Classification,
    pub dispersion_review: bool,
    pub high_guard: bool,
    pub local_rule: DecisionSummary,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Registration {
    pub statement: String,
    pub prior_record_id: String,
    pub config_id: String,
    pub envelope_id: String,
    pub projection: Projection,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Challenge {
    pub recipient: String,
    pub nonce: String,
    pub counter: u64,
    pub current: Context,
    pub registration_id: String,
    pub expires_at_ms: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Statement {
    pub version: String,
    pub config_id: String,
    pub envelope_id: String,
    pub registration_id: String,
    pub prior_record_id: String,
    pub current_record_id: String,
    pub old_context: Context,
    pub challenge: Challenge,
    pub expires_at_ms: u64,
    pub projection: Projection,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Warrant {
    pub statement: Statement,
    pub proof: RelationProof,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    pub prior: Record,
    pub current: Record,
    pub envelope: Signed<Envelope>,
    pub registration: Signed<Registration>,
    pub warrant: Warrant,
}
#[derive(Debug, Serialize)]
pub struct Advisory {
    pub validity: &'static str,
    pub checked_at_ms: u64,
    pub expires_at_ms: u64,
    pub requires_currentness_and_authorization_before_use: bool,
    pub projection: Projection,
    pub authenticated_current_crew: Option<Classification>,
    pub full_decision_processing_verified: bool,
    pub action_released: bool,
}

pub fn record_id(r: &Record) -> String {
    canonical::id("reuse-record", r)
}
fn envelope_id(e: &Signed<Envelope>) -> String {
    canonical::id("drift-envelope", e)
}
pub fn registration_id(r: &Signed<Registration>) -> String {
    canonical::id("projection-registration", r)
}
fn exact(t: &Trust) -> Result<&veri_adam_decision::ExactRule, String> {
    t.validate()?;
    t.policy
        .exact_rule
        .as_ref()
        .ok_or("legacy arithmetic cannot issue or verify a reuse warrant".into())
}
pub fn register_envelope(
    t: &Trust,
    keys: &Keyring,
    delta: [u32; 2],
    from: u64,
    expiry: u64,
) -> Result<Signed<Envelope>, String> {
    exact(t)?;
    if t.calibration.weights.len() != 2
        || delta == [0, 0]
        || delta.iter().any(|v| *v > 40000)
        || from >= expiry
    {
        return Err("invalid nonzero registered two-source envelope".into());
    }
    keys.signed(
        &t.coordinator,
        "drift-envelope",
        Envelope {
            version: 1,
            config_id: config_id(t),
            registrar: t.coordinator.clone(),
            sources: [
                t.calibration.weights[0].source_id.clone(),
                t.calibration.weights[1].source_id.clone(),
            ],
            delta_ppm: delta,
            valid_from_ms: from,
            expires_at_ms: expiry,
        },
    )
}
pub(crate) fn check_envelope(e: &Signed<Envelope>, t: &Trust) -> Result<(), String> {
    exact(t)?;
    let p = &e.payload;
    if p.version != 1
        || p.config_id != config_id(t)
        || p.registrar != t.coordinator
        || p.delta_ppm == [0, 0]
        || p.delta_ppm.iter().any(|v| *v > 40000)
        || p.valid_from_ms >= p.expires_at_ms
        || t.calibration.weights.len() != 2
        || p.sources
            != [
                t.calibration.weights[0].source_id.clone(),
                t.calibration.weights[1].source_id.clone(),
            ]
    {
        return Err("envelope configuration/source/version mismatch".into());
    }
    veri_adam_protocol::verify(
        &canonical::bytes("drift-envelope", p),
        &e.signature,
        t.registry.key(&p.registrar, Role::Coordinator)?,
    )
}
fn expected_rule(
    t: &Trust,
    fused: Classification,
    review: bool,
) -> Result<DecisionSummary, String> {
    let rule = exact(t)?;
    let alignment = t.policy.alignment(fused);
    Ok(DecisionSummary {
        classification: fused,
        confidence: rule.confidence,
        severity: alignment.severity,
        recommended_action: alignment.action.clone(),
        requires_human_review: rule.confidence < 0.6
            || review
            || alignment.severity == veri_adam_decision::Severity::Critical,
    })
}
pub fn register(
    prior: &Record,
    disclosure: &Disclosure,
    t: &Trust,
    keys: &Keyring,
    envelope: &Signed<Envelope>,
    q: &Request,
) -> Result<Signed<Registration>, String> {
    check_envelope(envelope, t)?;
    let checked = checker::check(prior, Some(disclosure), t, q);
    if !checked.outcome.starts_with("verified_") {
        return Err(format!(
            "prior processing registration refused: {}",
            checked.reason
        ));
    }
    let inputs = private::inputs(prior, t, q)?;
    let mut values = Vec::new();
    for a in &inputs.observations {
        let id = canonical::id("observation", a);
        values.push(
            disclosure
                .openings
                .iter()
                .find(|o| o.observation_id == id)
                .ok_or("missing registration opening")?
                .co2_ppm,
        );
    }
    let w = &inputs.weights;
    let s = w[0] as u128 * u128::from(values[0]) + w[1] as u128 * u128::from(values[1]);
    let q2 =
        w[0] as u128 * u128::from(values[0]).pow(2) + w[1] as u128 * u128::from(values[1]).pow(2);
    let review = 4 * u128::from(inputs.total) * q2 > 5 * s * s;
    let reported = match t.policy.high_concentration_source {
        veri_adam_decision::GovernanceConcentration::TriggerReading => {
            let trigger = prior
                .proposal
                .payload
                .trigger_source
                .as_ref()
                .ok_or("unbound trigger source")?;
            values[inputs
                .observations
                .iter()
                .position(|o| &o.source_id == trigger)
                .ok_or("trigger outside registered source set")?]
        }
        veri_adam_decision::GovernanceConcentration::WeightedFusion => {
            (s / u128::from(inputs.total)) as u32
        }
    };
    let fused = prior.proposal.payload.fusion_classification;
    let local_rule = expected_rule(t, fused, review)?;
    if prior.proposal.payload.exact_local_rule.as_ref() != Some(&local_rule) {
        return Err("prior record is not the configured local-rule projection".into());
    }
    keys.signed(
        &t.coordinator,
        "projection-registration",
        Registration {
            statement: STATEMENT.into(),
            prior_record_id: record_id(prior),
            config_id: active_config_id(t, envelope),
            envelope_id: envelope_id(envelope),
            projection: Projection {
                fused,
                dispersion_review: review,
                high_guard: reported >= t.policy.high_concentration_ppm,
                local_rule,
            },
        },
    )
}
fn prepare(e: &Evidence, t: &Trust, q: &Request) -> Result<([String; 4], Relation), String> {
    check_envelope(&e.envelope, t)?;
    let reg = &e.registration.payload;
    veri_adam_protocol::verify(
        &canonical::bytes("projection-registration", reg),
        &e.registration.signature,
        t.registry.key(&t.coordinator, Role::Coordinator)?,
    )?;
    let s = &e.warrant.statement;
    let old = &e.prior.proposal.payload;
    let new = &e.current.proposal.payload;
    let c = &s.challenge;
    identifier(&c.recipient)?;
    decode::<32>(&c.nonce)?;
    if !q.current
        || s.version != STATEMENT
        || reg.statement != STATEMENT
        || reg.config_id != active_config_id(t, &e.envelope)
        || s.config_id != reg.config_id
        || s.prior_record_id != record_id(&e.prior)
        || reg.prior_record_id != s.prior_record_id
        || s.current_record_id != record_id(&e.current)
        || s.registration_id != registration_id(&e.registration)
        || c.registration_id != s.registration_id
        || s.envelope_id != envelope_id(&e.envelope)
        || reg.envelope_id != s.envelope_id
        || s.old_context != old.context
        || c.current != new.context
        || c.current != q.context
        || old.context.event_id == new.context.event_id
        || old.context.nonce == new.context.nonce
        || old.context.session_id != new.context.session_id
        || old.context.location_id != new.context.location_id
        || old.context.started_at_ms >= new.context.started_at_ms
        || old.eligible_roles != new.eligible_roles
        || old.quorum_rule != new.quorum_rule
        || old.quorum != new.quorum
        || old.trigger_source != new.trigger_source
        || s.projection != reg.projection
        || old.fusion_classification != s.projection.fused
        || new.fusion_classification != s.projection.fused
        || old.exact_local_rule.as_ref() != Some(&s.projection.local_rule)
        || new.exact_local_rule.as_ref() != Some(&s.projection.local_rule)
        || s.projection.local_rule
            != expected_rule(t, s.projection.fused, s.projection.dispersion_review)?
    {
        return Err("warrant event/configuration/registration/projection binding mismatch".into());
    }
    let historical = Request {
        context: old.context.clone(),
        now_ms: q.now_ms,
        current: false,
        heads: BTreeMap::new(),
    };
    let a = private::inputs(&e.prior, t, &historical)?;
    let b = private::inputs(&e.current, t, q)?;
    private::crew(&e.prior, t)?;
    private::crew(&e.current, t)?;
    let mut expiry = e
        .envelope
        .payload
        .expires_at_ms
        .min(c.expires_at_ms)
        .min(new.deadline_ms);
    for record in [&e.prior, &e.current] {
        for observation in &record.observations {
            let captured = observation.payload.captured_at_ms;
            let support_expiry = captured
                .checked_add(t.policy.evidence_ttl_ms)
                .ok_or("support expiry overflow")?;
            if captured > record.proposal.payload.context.started_at_ms
                || record.proposal.payload.completed_at_ms >= support_expiry
            {
                return Err("support capture-time/processing expiry mismatch".into());
            }
            expiry = expiry.min(support_expiry);
        }
    }
    for i in 0..2 {
        for input in [&a, &b] {
            let o = &input.observations[i];
            if o.source_id != e.envelope.payload.sources[i]
                || o.captured_at_ms < e.envelope.payload.valid_from_ms
            {
                return Err("source/envelope capture-time mismatch".into());
            }
            expiry = expiry.min(
                o.captured_at_ms
                    .checked_add(t.policy.evidence_ttl_ms)
                    .ok_or("support expiry overflow")?,
            );
        }
        if b.observations[i].sequence <= a.observations[i].sequence
            || b.observations[i].captured_at_ms <= a.observations[i].captured_at_ms
        {
            return Err("source sequence/capture replay or non-monotonic transition".into());
        }
    }
    if q.now_ms >= expiry || s.expires_at_ms != expiry {
        return Err("warrant expired or expiry binding mismatch".into());
    }
    let trigger = match t.policy.high_concentration_source {
        veri_adam_decision::GovernanceConcentration::TriggerReading => Some(
            a.observations
                .iter()
                .position(|o| Some(&o.source_id) == old.trigger_source.as_ref())
                .ok_or("trigger outside proof source set")?,
        ),
        veri_adam_decision::GovernanceConcentration::WeightedFusion => None,
    };
    Ok((
        [
            a.observations[0].commitment.clone(),
            a.observations[1].commitment.clone(),
            b.observations[0].commitment.clone(),
            b.observations[1].commitment.clone(),
        ],
        Relation {
            weights: [a.weights[0], a.weights[1]],
            delta: e.envelope.payload.delta_ppm,
            threshold: t.policy.threshold_ppm,
            high: t.policy.high_concentration_ppm,
            trigger,
            anomaly: s.projection.fused == Classification::Anomaly,
            review: s.projection.dispersion_review,
            high_guard: s.projection.high_guard,
        },
    ))
}
pub fn prove(
    prior: (&Record, &Disclosure),
    current: (&Record, &Disclosure),
    t: &Trust,
    envelope: &Signed<Envelope>,
    registration: &Signed<Registration>,
    challenge: &Challenge,
    q: &Request,
) -> Result<Evidence, String> {
    let (prior, old_disclosure) = prior;
    let (current, new_disclosure) = current;
    let checked = checker::check(current, Some(new_disclosure), t, q);
    if !checked.outcome.starts_with("verified_") {
        return Err(format!("new processing refused: {}", checked.reason));
    }
    let mut expiry = envelope
        .payload
        .expires_at_ms
        .min(challenge.expires_at_ms)
        .min(current.proposal.payload.deadline_ms);
    for r in [prior, current] {
        for o in &r.observations {
            expiry = expiry.min(
                o.payload
                    .captured_at_ms
                    .checked_add(t.policy.evidence_ttl_ms)
                    .ok_or("expiry overflow")?,
            );
        }
    }
    let mut evidence = Evidence {
        prior: prior.clone(),
        current: current.clone(),
        envelope: envelope.clone(),
        registration: registration.clone(),
        warrant: Warrant {
            statement: Statement {
                version: STATEMENT.into(),
                config_id: active_config_id(t, envelope),
                envelope_id: envelope_id(envelope),
                registration_id: registration_id(registration),
                prior_record_id: record_id(prior),
                current_record_id: record_id(current),
                old_context: prior.proposal.payload.context.clone(),
                challenge: challenge.clone(),
                expires_at_ms: expiry,
                projection: registration.payload.projection.clone(),
            },
            proof: RelationProof {
                auxiliary: vec![],
                boolean_proof: String::new(),
                integer_proof: String::new(),
            },
        },
    };
    let (points, relation) = prepare(&evidence, t, q)?;
    let mut witnesses = Vec::new();
    for (r, d) in [(prior, old_disclosure), (current, new_disclosure)] {
        let mut observations: Vec<_> = r
            .observations
            .iter()
            .filter(|o| o.payload.purpose == Purpose::Fusion)
            .collect();
        observations.sort_by(|a, b| a.payload.source_id.cmp(&b.payload.source_id));
        for o in observations {
            let id = canonical::id("observation", &o.payload);
            let opening = d
                .openings
                .iter()
                .find(|o| o.observation_id == id)
                .ok_or("missing bounded-change witness")?;
            let blinding = Option::<Scalar>::from(Scalar::from_canonical_bytes(decode::<32>(
                &opening.blinding,
            )?))
            .ok_or("noncanonical witness scalar")?;
            witnesses.push((opening.co2_ppm, blinding));
        }
    }
    let context = canonical::bytes("complete-reuse-statement", &evidence.warrant.statement);
    evidence.warrant.proof = reuse_relation::prove(
        &points,
        &witnesses.try_into().map_err(|_| "relation witness count")?,
        &relation,
        &context,
    )?;
    Ok(evidence)
}
pub(crate) fn verify(e: &Evidence, t: &Trust, q: &Request) -> Result<Advisory, String> {
    let (points, relation) = prepare(e, t, q)?;
    reuse_relation::verify(
        &points,
        &e.warrant.proof,
        &relation,
        &canonical::bytes("complete-reuse-statement", &e.warrant.statement),
    )?;
    Ok(Advisory {
        validity: "recorded-check-instant-only",
        checked_at_ms: q.now_ms,
        expires_at_ms: e.warrant.statement.expires_at_ms,
        requires_currentness_and_authorization_before_use: true,
        projection: e.warrant.statement.projection.clone(),
        authenticated_current_crew: private::crew(&e.current, t)?,
        full_decision_processing_verified: false,
        action_released: false,
    })
}
