use std::collections::{BTreeMap, BTreeSet};
use veri_adam_decision::{calibration::calibrate, fixtures, reasoner::rule_recommendation, *};
use veri_adam_records::*;

pub struct Fixed(pub u64);
impl Clock for Fixed {
    fn now_ms(&self) -> u64 {
        self.0
    }
}
pub struct Chosen(pub Classification);
impl Reasoner for Chosen {
    fn infer(
        &mut self,
        c: &ReasoningContext,
        _: Option<&str>,
        _: u64,
    ) -> Result<ReasonerResponse, String> {
        let mut r = rule_recommendation(c, 0.8);
        r.classification = self.0;
        let a = c.application_policy.alignment(self.0);
        r.severity = a.severity;
        r.recommended_action = a.action.clone();
        Ok(ReasonerResponse {
            backend: "synthetic-screen-rule-not-model".into(),
            raw_response: serde_json::to_string(&r).unwrap(),
            metadata: serde_json::json!({"model_inference":false}),
        })
    }
}
#[derive(Clone, serde::Serialize)]
pub struct Case {
    pub r: Record,
    pub d: Disclosure,
    pub q: Request,
}
pub fn trust() -> (Keyring, Trust) {
    let (mut keys, mut registry) = Keyring::local().unwrap();
    let (more, _) = Keyring::local().unwrap();
    for (id, old) in [("sensor-c", "sensor-a"), ("sensor-d", "sensor-b")] {
        let key = more.0[old].clone();
        registry.members.push(Member {
            id: id.into(),
            node_id: "synthetic-extra-source".into(),
            role: Role::Source,
            public_key: hex::encode(key.verifying_key().to_bytes()),
            revoked: false,
        });
        keys.0.insert(id.into(), key);
    }
    let mut data = fixtures::calibration_data();
    for (id, index) in [("sensor-c", 0), ("sensor-d", 1)] {
        let mut series = data.series[index].clone();
        series.source_id = id.into();
        data.series.push(series);
    }
    let t = Trust {
        registry,
        policy: fixtures::policy(),
        calibration: calibrate(&data).unwrap(),
        voters: BTreeMap::from([
            (VotingRole::Sensor, "sensor-role".into()),
            (VotingRole::Aggregator, "aggregator-role".into()),
            (VotingRole::Decision, "decision-role".into()),
        ]),
        coordinator: "coordinator".into(),
    };
    (keys, t)
}
// Explicit orthogonal fixture factors mirror the declared acceptance cases.
#[allow(clippy::too_many_arguments)]
pub fn make(
    keys: &Keyring,
    t: &Trust,
    group: usize,
    values: (u32, u32),
    choice: Classification,
    spike: bool,
    degraded: bool,
    missing: bool,
) -> Case {
    let (a, b) = if group == 0 {
        ("sensor-a", "sensor-b")
    } else {
        ("sensor-c", "sensor-d")
    };
    let mut event = fixtures::event(
        &format!("screen-group-{group}"),
        10000,
        &[(a, values.0), (b, values.1)],
    );
    if spike {
        event.temporal_window.push(PastReading {
            evidence_id: "synthetic-prior".into(),
            source_id: a.into(),
            captured_at_ms: 5000,
            co2_ppm: 300,
        });
    }
    event.availability.aggregator = !degraded;
    if missing {
        event.missing_ballots.insert(VotingRole::Decision);
    }
    let stage = DecisionEngine::new()
        .evaluate(
            &event,
            &t.policy,
            &t.calibration,
            &mut Chosen(choice),
            &Fixed(10000),
        )
        .unwrap();
    let (r, d) = attest(&event, &stage, t, keys).unwrap();
    let q = Request {
        context: Context::from(&event),
        now_ms: 10000,
        current: true,
        heads: heads(&r),
    };
    Case { r, d, q }
}
pub fn heads(r: &Record) -> BTreeMap<String, String> {
    r.observations
        .iter()
        .filter(|o| o.payload.purpose == Purpose::Fusion)
        .map(|o| {
            (
                o.payload.source_id.clone(),
                canonical::id("observation", &o.payload),
            )
        })
        .collect()
}
pub fn resign(c: &mut Case, keys: &Keyring, t: &Trust) {
    let id = canonical::id("proposal", &c.r.proposal.payload);
    c.r.proposal = keys
        .signed(&t.coordinator, "proposal", c.r.proposal.payload.clone())
        .unwrap();
    for b in &mut c.r.ballots {
        b.payload.proposal_id = id.clone();
        *b = keys
            .signed(&b.payload.voter_id, "ballot", b.payload.clone())
            .unwrap();
    }
}
/// New independently salted signed proposal over identical authenticated evidence.
/// Variants are the same synthetic event, not new sensors or independent trials.
pub fn variant(c: &Case, keys: &Keyring, t: &Trust) -> Case {
    let (p, d) = draft(
        &c.d.event,
        &c.d.stage,
        t,
        &c.r.observations,
        c.d.openings.clone(),
    )
    .unwrap();
    let mut v = Case {
        r: Record {
            proposal: keys.signed(&t.coordinator, "proposal", p).unwrap(),
            observations: c.r.observations.clone(),
            ballots: c.r.ballots.clone(),
        },
        d,
        q: c.q.clone(),
    };
    resign(&mut v, keys, t);
    v
}

/// Plain scan oracle for registrations and withdrawals, independent of reuse.rs.
pub struct Oracle {
    pub active: BTreeMap<String, Case>,
    capacity: usize,
    trust: Option<String>,
    heads: BTreeMap<String, String>,
}
impl Oracle {
    pub fn new(capacity: usize) -> Self {
        Self {
            active: BTreeMap::new(),
            capacity,
            trust: None,
            heads: BTreeMap::new(),
        }
    }
    pub fn update(
        &mut self,
        t: &Trust,
        h: &BTreeMap<String, String>,
        now: u64,
    ) -> BTreeSet<String> {
        let tid = canonical::id("screen-oracle-trust", t);
        let changed = self.trust.as_ref().is_some_and(|old| old != &tid);
        let ids = self
            .active
            .iter()
            .filter_map(|(id, c)| {
                let support = heads(&c.r);
                let replaced = support.keys().any(|s| self.heads.get(s) != h.get(s));
                let expired =
                    c.r.observations
                        .iter()
                        .filter(|o| o.payload.purpose == Purpose::Fusion)
                        .any(|o| now >= o.payload.captured_at_ms + t.policy.evidence_ttl_ms);
                (changed || replaced || expired).then_some(id.clone())
            })
            .collect::<BTreeSet<_>>();
        for id in &ids {
            self.active.remove(id);
        }
        self.trust = Some(tid);
        self.heads = h.clone();
        ids
    }
    pub fn register(&mut self, c: &Case, verified: bool) {
        if !verified || self.capacity == 0 {
            return;
        }
        let id = canonical::id("proposal", &c.r.proposal.payload);
        if !self.active.contains_key(&id) && self.active.len() >= self.capacity {
            self.active.pop_first();
        }
        self.active.insert(id, c.clone());
    }
    pub fn ids(&self) -> BTreeSet<String> {
        self.active.keys().cloned().collect()
    }
}
