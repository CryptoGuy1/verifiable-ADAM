# Candidate mechanism statement v1 — class-invariant decision reuse

## Current numerical contract — authorized 17 December 2026

Great Adams's local scope decisions are distinct: **10:21Z** authorizes a bounded engineering feasibility exception despite the pre-implementation stop, retaining every novelty/kill/acceptance criterion; **11:09Z** authorizes strict exact-integer P2 for **new-version records/configurations**, explicit specification updates, legacy verification, version isolation and boundary tests. Neither is authenticated external-client approval or a novelty determination.

For the new pilot, an explicit `ApplicationPolicy.exact_rule = {version: 1, confidence: c}` selects protocol-v3 records. Missing `exact_rule` retains legacy protocol-v2 bytes and floating review. The typed-tree canonical encoding remains v2; record schema/proof statement, policy content/hash and proof transcript distinguish the new version. Old signed bytes and both frozen failing legacy-equivalence diagnostics are retained unchanged. No cross-arithmetic/configuration reuse is allowed, even when a numeric version is unchanged but content differs.

**New P2:** `4WQ > 5S²`, evaluated exactly in bounded `u128`; equality is **false**. Floating mean/dispersion remain diagnostic/context values, not the exact rule's review determinant. P5 is the configured **local** rule's class/severity/action/review, with confidence pinned in the full policy; it is not competing recommendation selection, model output or crew resolution. P3 still uses the configured trigger reading or exact weighted quotient floor. P4 still requires source/role/quorum/full-config identity.

**Strict certificate, including touching bounds:** for two contributing sources, let `A=w₁w₂(r₁−r₂)²=WQ−S²`, `M=ΣwΔ`, `K=ceil_sqrt(w₁w₂(Δ₁+Δ₂)²)`, and `C=M+2K`. The new P2-true sufficient certificate is `4A>(S+C)²`. The P2-false certificate requires `S−C>0` and `4A<(S−C)²`. Thus **touching bound equality refuses**; zero actual P2 ties do not become true, and all-zero envelopes use the ordinary identity path. This explicitly reconciles the historical §4 non-strict false bound with §5's strict-positive-margin requirement; it does not claim all safely reusable pairs are covered.

The new private relation must prove genuine squared/product linkage, not assert a quadratic term is homomorphically linear. The pilot uses Boolean decompositions/AND constraints encoded with the existing Bulletproofs range primitive to bind old reading squares/products, exact conservative margins and actual bounded new readings. The public transcript binds both authenticated records, configuration and active signed-envelope content, source/capture/sequence metadata, registered projections, recipient/challenge/counter and minimum expiry. Raw readings, openings, moments, numeric margins and private trace text are not exported.

**New-version acceptance replaces only the numerical agreement target:** execute the declared boundary/tie/neighbor grid through the exact-version engine against an independently derived exact reference. It must agree, including equality=false. Continue to execute/report the legacy f64 disagreement diagnostic as historical failure; never call old/new raw flags equivalent or rewrite its expectations. Test strict touching-margin refusal, legacy verification, absent/unknown arithmetic tags, configuration/content changes and cross-version proof/record/warrant replay. Every other §9 attack/state/disclosure requirement and all §10 novelty/kill/freeze criteria remain in force.

The original §3–§5 numerical wording below is retained as the **15 December legacy candidate history**, superseded only as specified above for exact-version records. The implementation, actual test results and remaining boundaries are recorded in [the exact-version pilot contract](private-reuse-exact-v1.md), traceability and build/status together. Engineering feasibility is not blanket ADAM compatibility, full private processing or benefit. No claim-status change is adopted here.

## Historical candidate and screening record

Status: 15 December 2026. Versioned candidate mechanism statement required by G2 of [the comparison contract](contribution-and-comparison.md). **Not an established contribution, not a novelty claim, not implemented, and not measured.** It exists so that one precisely specified property can be screened and killed or supported before any optimization, Pi campaign or paper claim. Authorized by the user's explicit instruction on 15 December 2026; that is local project authorization, not external-client acceptance.

**Revision 2 (15 December 2026, evening):** after a full-text screen ([ledger, Revision 2](https://github.com/CryptoGuy1/verifiable-ADAM/blob/fa65c0a5769e444901a945f6ec0dd855f0f5e17f/specs/novelty-screen-v1.md)) the invariance lemma is recorded as published in kind and the privacy limb as a reduction to the project's existing Bulletproofs-over-Pedersen construction. Both meet a kill condition provisionally; the statement below is kept as the object being screened, with §3 (exact integer form), §6 (strongest-comparator separation) and §10 (kill rule) corrected. Nothing in Revision 2 is a determination for the client.

Supersedes nothing. In particular it does **not** reopen the C3 cache disposition: identity-based reuse remains mechanism-equivalent to an ordinary indexed cache and is closed ([the audit](../docs/contribution-novelty-audit-2026-12-14.md)). This statement deliberately moves off the axis that failed — reuse justified by *identity of authenticated inputs* — onto reuse justified by *provable semantic invariance of the decision under changed inputs*.

## 1. Authority and scope

Requirements: REQ-01 (fusion arithmetic), REQ-03 (complete decision bundle), REQ-04 (independent verification, quorum), REQ-05 (exact support/currentness), REQ-08 (comparison under matched assurance). REQ-02/06/07/09 boundaries are retained unchanged.

Sources: accepted proposal §5 (novelty is contingent on both an advantage over the strongest equivalent ordinary baseline and a verification property beyond prior signed-event/proof-carrying protocols); CO2 refinement §§6–13 (matched visibility/assurance, attack matrix, gates); the candidate set assembled for G2.

No fusion, ballot, quorum, deadline, proof, acquisition, storage or release semantics change. Nothing below may be implemented by relaxing an existing check.

## 2. The claim, as one falsifiable sentence

A relying party holding only signed artifacts and the trusted configuration — and never the hidden readings — can verify that a previously registered decision's **policy-relevant projections remain identical** for a new query event whose evidence has changed only within a registered drift envelope, so that those projections may be relied on without re-executing the decision pipeline.

Three separable obligations follow, and all three must hold:

- **C-a (definition):** the projection set is exactly specified and is the complete input that determines the reused outputs.
- **C-b (soundness):** an adversary controlling the presenter, the evidence and the query cannot make a warrant verify for a projection that would change.
- **C-c (separation):** no ordinary indexed cache can produce an equivalent warrant, because its acceptance rule is input identity, not a semantic invariant.

## 3. The reused projection

The projection is taken from the actual integer pipeline, not from prose. With registered integer weights `w_i > 0` (units), source readings `r_i ∈ [0, MAX_PPM]`, threshold `T = policy.threshold_ppm`:

- `W = Σ w_i`, `S = Σ w_i·r_i`.
- **P1 — fused class:** anomaly iff `S ≥ T·W` ([crates/decision/src/calibration.rs:231](../crates/decision/src/calibration.rs#L231)). Exact integer predicate.
- **P2 — dispersion-for-review flag:** the rule reasoner's review trigger uses `dispersion_ppm > fused_ppm / 2` ([crates/decision/src/reasoner.rs:26](../crates/decision/src/reasoner.rs#L26)). **The implementation computes this in `f64`** ([crates/decision/src/calibration.rs:213](../crates/decision/src/calibration.rs#L213)), so it is not an exact integer predicate as written. The warrant's reference definition is the exact integer predicate below; it agrees with the `f64` rule except possibly at exact ties or within one rounding step, and that agreement is an acceptance test to be executed (§9), not an assumption.
  - With `Q = Σ w_i·r_i²` and `V = W·Q − S²` (so the weighted variance is `V / W²`), `dispersion > fused/2` is equivalent to `4·V > S²`, i.e. **`4·W·Q > 5·S²`**. Evaluated in `u128`, no square root, no rounding. Bounds for invariance (§4) must be evaluated with outward-rounded integer or rational arithmetic: `B` is replaced by an upper bound `B_up` from a ceiling integer square root at a declared fixed scale, and comparisons of the form `σ > X` with `X ≥ 0` are squared exactly (`σ² > X²`), so no floating-point value ever decides acceptance.
- **P3 — governance guard outcome:** `reported_ppm ≥ policy.high_concentration_ppm`, where `reported_ppm` is the trigger reading or `S / W` (floor) depending on `high_concentration_source` ([crates/decision/src/pipeline.rs:679](../crates/decision/src/pipeline.rs#L679)).
- **P4 — eligibility and quorum inputs:** unchanged only if the contributing source set, eligible role set, quorum rule, calibration version and policy version are byte-identical. **P4 is an identity condition, the same axis as the closed cache, and it gains nothing from the drift envelope.** Only P1–P3 (and P5 for the configured rule reasoner) can benefit from the envelope. A warrant never substitutes for new role-attributed ballots on the new event (REQ-03/REQ-04); it is an advisory statement about projections, not a decision record.
- **P5 — rule-reasoner recommendation fields** (classification, severity, action, `requires_human_review`): derivable from P1–P3 plus configuration and confidence, and therefore inside the projection **only** for the configured rule reasoner.

**Explicitly outside the projection:** the crew-resolved classification, any model-generated recommendation, explanation or confidence, the private-fusion proof result, and any physical or health interpretation. Fusion is not crew resolution; a warrant must never be read as a crew verdict.

## 4. Invariance lemma and bounds

Let evidence set E₁ support a registered decision, and let E₂ be the present evidence for a new query over the **same source set** with the **same configuration**, satisfying `|r'_i − r_i| ≤ Δ_i` for declared `Δ_i ≥ 0`. Write `M = Σ w_i·Δ_i`.

1. **P1 is invariant if `|S − T·W| > M`.** Then `S' = S + Σw_iδ_i` satisfies `|S' − S| ≤ M`, so `S' − T·W` keeps the strict sign of `S − T·W`. Integer arithmetic throughout; the strict inequality alone handles the half-open boundary, so a zero margin forces a recheck.
2. **Fused value:** `f' ∈ [f − M/W, f + M/W]`.
3. **Dispersion:** let `G = M/W`, so `|δ̄| ≤ G` and `|δ_i − δ̄| ≤ Δ_i + G`. Then `|σ' − σ| ≤ B` with `B = sqrt(Σ w_i·(Δ_i + G)² / W)`, by the triangle inequality on the weighted L2 norm of the centered deviation. Two-source exact form: `σ = sqrt(w₁w₂)/W · |r₁ − r₂|`, hence `|σ' − σ| ≤ sqrt(w₁w₂)·(Δ₁+Δ₂)/W`.
4. **P2 is invariant** if, when `σ > f/2`, `σ − B > (f + M/W)/2`, and when `σ ≤ f/2`, `σ + B ≤ (f − M/W)/2`, with `B` from (3). Comparisons use the strict operator already in the rule; ambiguous margins force a recheck.
5. **P3 is invariant** for `TriggerReading` by `|r'−r| ≤ Δ_trigger < |reported − H|`; for `WeightedFusion` because `|floor(S'/W) − floor(S/W)| ≤ ceil(M/W)`, so requiring `|floor(S/W) − H| > ceil(M/W)` suffices.

Both bounds are conservative by construction. A warrant that cannot produce a tight bound must refuse; looseness may not be compensated by assumption. When every `Δ_i` is zero the evidence is identical and the ordinary identity path applies; the warrant gains nothing and must not be issued, so the zero-margin refusal above is not a loss of coverage.

**Source-set change is a hard boundary.** ADAM excludes missing contributors and renormalizes, which changes both `S` and `W`. A dropped source alters the margin by `w_d·(r_d − T)` and cannot be bounded tightly without a bound on the departed reading, so dropout, replacement, addition and renormalization all force a full check. Reuse under changed topology is outside this candidate; with the current two-channel crew it removes nearly all topology cases, which is a limitation of the candidate, not of the implementation.

## 5. Warrant and verifier

`W = (prior-record hash, E₁ source commitments and values-or-commitments, E₂ event/nonce/capture-time binding, per-source Δ_i with their registration reference, computed margin terms, config hash (calibration‖policy‖registry‖roles), minimum support expiry, relying-party challenge, use counter)`.

Verification requires, in order: prior record authenticates and its stored decision matches the registered pipeline; configuration hash equals the trusted current configuration byte-for-byte; **every `Δ_i` derives from a signed drift envelope registered under that calibration version** (never asserted by the presenter); the new evidence is authenticated and within the declared envelope, either disclosed as signed observations or proven bounded against the prior commitments (see §7); the applicable margin from §4 is strictly positive; the warrant has not expired; the challenge matches and the use counter is unused; the advisory-authorization gate is separately satisfied. A warrant never releases an action on its own.

Soundness rests on the envelope registration requirement. If a presenter may choose `Δ_i`, the property is vacuous: declaring `Δ = 0` would "prove" invariance for arbitrary change. Registered drift envelopes are therefore a mandatory part of the trusted configuration, are versioned, and their loosening is itself a configuration change that invalidates prior warrants.

## 6. Separation from an ordinary indexed cache

**Corrected in Revision 2.** The earlier text compared against a cache that accepts only on input identity. That is the weak comparator, and the comparison contract requires the strongest ordinary comparator, which may be given the same registered envelopes and the same margin rule. Define two comparators:

- **B3-identity:** the closed C3 indexed cache (accepts on authenticated-input identity or exact supporting heads).
- **B3-margin:** B3-identity plus the same trusted configuration, the same registered `Δ_i` and the same §4 margin test, evaluated by the relying party **over the signed evidence it holds**, with no cryptographic warrant.

Consequence, stated plainly: when the relying party may see the new readings, B3-margin accepts exactly the cases this candidate accepts (same inputs, same integer rule, same trusted envelope), at lower cost. **No separation exists in the disclosed-readings setting.** Any separation can exist only in the restricted-view setting (the relying party must not see the readings), where B3-margin would have to be given a zero-knowledge range proof too. Per the ledger (Revision 2, determination 3), that proof is the project's existing Bulletproofs construction on homomorphically derived commitments, so the comparator is not weaker in kind. The earlier sentence that an indexed cache "cannot" produce an equivalent warrant is withdrawn.

For the declared table, the identity comparator's acceptance set is a subset of this candidate's: it rechecks every within-envelope change that this warrant accepts on proof. The table must be reproduced with the B3-margin column added, and the separation claim stands only for cells where B3-margin differs. The intended divergence, which must be demonstrated as a declared table and not as timing:

| Case | B3-identity | B3-margin (readings visible) | B3-margin (restricted view, with range proof) | This candidate |
| --- | --- | --- | --- | --- |
| Same sources, drift within envelope, margin positive | recheck | accept | accept | accept with warrant |
| Same sources, drift within envelope, margin non-positive | recheck | refuse | refuse | refuse (recheck) |
| Drift outside declared envelope | recheck | refuse | refuse | refuse |
| Source set changed | recheck | refuse | refuse | refuse |
| Any configuration/version change | recheck | refuse | refuse | refuse |
| Forged or undeclared `Δ_i` | n/a | refuse | refuse | refuse (soundness requirement §5) |

Expected, before any execution: the last three columns coincide. A candidate-specific advantage would have to come from a property the warrant adds beyond the margin rule itself; none is currently identified.

Acceptance-set inclusion plus the soundness requirement is the whole separation argument. No cost claim is made, and no absence of prior art is implied.

## 7. Privacy limb (research question, not implemented)

If the relying party may not see readings, the within-envelope condition must be proven rather than disclosed: a proof that each new reading lies within `Δ_i` of its prior committed value, over the commitments already used for the weighted predicate, with freshness checked separately. This is the only part of the candidate that could plausibly be new beyond verification plumbing, and it is also the part most likely to reduce to known range/relation proofs over Pedersen commitments. It must be specified and screened before it is built. If it reduces cleanly to a known primitive, the candidate's remaining content is the projection definition and the separation, which is a much weaker claim and should be labelled as such.

## 8. Honest practical limits

- **Band width is arithmetic, not an assumption.** With two channels weighted 8/2 units at `T = 800`, readings 900/460 give margin 120, so `8Δ₁ + 2Δ₂ < 120`: under 12 ppm per channel if both drift together, but up to 60 ppm on the light channel if the heavy one is stable. Real SCD40-class drift of ±(30 ppm + 3 % of reading) will exceed that envelope over long intervals, so coverage concentrates on decisions far from every registered threshold and on short drift windows. Whether that coverage is useful is an empirical question with a plausible negative answer.
- **Model cost is mostly not avoided.** The expensive part of the pipeline is model inference; a warrant covering P1–P3 cannot certify a regenerated recommendation, so on the Qwen path only the deterministic inputs are reusable. A useful effect therefore requires either the rule reasoner, a declared model-reproducibility assumption that is not currently established, or accepting reuse of a prior recommendation under an explicitly weaker guarantee.
- **The 30-second deadline does not make this automatically valuable.** A full rule-path check is already cheap. Value must be shown against a competent baseline under matched assurance, or reported as absent.

## 9. Acceptance cases that must fail deliberately

Forged or presenter-chosen `Δ_i`; unregistered drift envelope; margin exactly zero and one unit either side; half-open expiry boundary; configuration or calibration version change with unchanged bytes otherwise; source dropout and renormalization; replayed warrant across event, challenge or relying party; cross-event nonce reuse; weight substitution; disclosure attempt by a restricted verifier; warrant presented as crew approval. Also required: agreement of the exact integer P2 predicate with the production `f64` rule over a declared grid, including exact-tie cases and one unit either side. Each case must be refused with a named reason, and the divergence table in §6 must be produced from executed cases rather than declared.

## 10. Gates, kill criteria and non-claims

- G2: this statement plus [the screening ledger](https://github.com/CryptoGuy1/verifiable-ADAM/blob/fa65c0a5769e444901a945f6ec0dd855f0f5e17f/specs/novelty-screen-v1.md). No optimization, no Pi run, no implementation order before both exist.
- G3/G4: freeze and confirmatory rules unchanged from the comparison contract; a coverage/avoided-work endpoint must be predeclared after a pilot, not derived post hoc.
- G5: novelty requires the full-text prior-art decision **and** the separation result. Either absent, the claim fails.
- **Kill (corrected in Revision 2 to match [the ledger](https://github.com/CryptoGuy1/verifiable-ADAM/blob/fa65c0a5769e444901a945f6ec0dd855f0f5e17f/specs/novelty-screen-v1.md)):** if **either** §7 reduces to a known primitive **or** the projection definition is judged an application of standard interval reasoning, the candidate is not a novelty claim. (The first version of this statement joined the two with "and", which was inconsistent with the ledger's "either"; the ledger rule governs. The change is made because the stricter reading is the one the ledger had already published, not to reach a result.) It dies at the screen, before implementation, and the project reports a systems/negative-result contribution instead.
- Non-claims: no novelty, no efficiency, no coverage, no hardware result, no client acceptance, no relaxation of AM21/AM22, protected provisioning, physical acquisition, private-process assurance or reasoner-prose accuracy.
