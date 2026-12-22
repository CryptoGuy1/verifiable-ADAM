# Exact-P2-v1 private projection reuse: local pilot contract

## Authority, versions and non-claims

Read the unchanged [historical candidate](novelty-candidate-v1.md) together with the explicit [versioned numerical/check-time amendment](private-reuse-amendment-v1.md). The amendment records the dated owner-approved exceptions and precedence; this complete contract supplies their bounded implementation detail. The historical candidate and its publication digest remain unchanged, not a second conflicting current contract.

Great Adams authorized engineering feasibility only on 17 December 2026 10:21Z, retaining novelty/kill/acceptance criteria, and explicitly authorized versioned exact P2 on 17 December 11:09Z. These are local decisions, not authenticated external-client approval. REQ-01–08 apply; REQ-09/10's synthetic/physical and actual-check boundaries remain. No blanket ADAM compatibility, new cryptographic property, novelty, superiority or full-private-process result follows.

On 18 December 2026 08:50Z Great Adams explicitly chose **Check-time validity**: “Explicitly authorize advisory validity at the recorded check instant, durable observation before reporting, consistent contract updates and tests; retain separate currentness/authorization before use.” This changes the advisory temporal contract only. It does not establish that the earlier broader return-time guarantee passed or constitute external-client approval.

Legacy policy omits `exact_rule`; protocol-v2 records, floating review, typed-tree signing bytes and existing signed fixtures/verifiers retain their behavior. `exact_rule={version:1,confidence:c}` requires a new policy version (at least 2), selects protocol-v3, and pins the configured local rule's confidence. Unknown rule versions fail. New proposal fields publish the local-rule summary and trigger source. Missing optional fields are omitted from legacy serialization. The canonical typed-tree encoding algorithm remains v2; new schema/proof/transcript version and whole configuration content separate protocol-v3 from legacy.

The new rule uses strict exact `4WQ>5S²`; equality is false. Float concentration/dispersion remain diagnostic/context fields, not the new review predicate. Historical old-versus-exact agreement failures remain failures: neither the old diagnostic nor its expected outputs is rewritten. The new acceptance target is exact-version production versus the independently derived exact reference.

## Complete covered relation

Exactly two contributing sources, fixed registered positive weights, unchanged full calibration/policy/registry/role/quorum configuration and trigger identity. Dropout, addition, replacement and renormalization force full processing, not a reduced warrant. A profile outside this two-source private pilot is not claimed covered.

Private witnesses: authenticated old/new readings and canonical commitment openings; old reading bits and their Boolean products; old squared/cross moments, margins, quotient/remainder and limb values. All four readings must lie in [0,40000]. Signed actual differences satisfy `−Δ_i≤r'_i−r_i≤Δ_i`, with nonzero registered bounds, never presenter-chosen bounds.

Public/trusted determinants: full current Trust including exact rule/confidence/alignment; coordinator-authorized signed envelope with source IDs, calibration/configuration content, schema version and validity interval; independently trusted active envelope ID, time/current heads and local replay ledger. Envelope registration is content-addressed; changing or loosening it changes active configuration and clears pending challenges. `activate` is a trusted control-plane operation, **never an operation automatically performed on a presenter's packet**. A registrar signature does not establish physical drift accuracy.

The signed prior projection registration is created only after the independent full-disclosure checker validates actual prior processing. Its signature authenticates that authorized internal check; it is not substituted for the private numeric proof and is not a private proof of the whole prior workflow.

Covered outputs:

- P1: old and new integer weighted threshold class.
- P2: exact dispersion-review bit, proved invariant by the conservative bound below.
- P3: high-concentration guard bit using the configured trigger reading or exact weighted quotient floor; not the whole governance verdict.
- P4: identity of source set, full config, eligible roles and quorum.
- P5: configured **local-rule** classification/severity/action/review, from P1/P2, pinned confidence and class alignment. P3 is an additional covered guard, not a hidden recommendation dependency.

Selected competing recommendations have additional severity/time/location/selection determinants and are not reused by this statement. Temporal Sensor reasoning, model output/prose/confidence, final crew classification, full governance, private-proof status and physical truth are not privately proved. Fused/recommended/crew classifications stay distinct.

## Exact arithmetic and genuine nonlinear binding

Let `W=w₁+w₂`, `S=w₁a+w₂b`, `Q=w₁a²+w₂b²`, `A=w₁w₂(a−b)²=WQ−S²`, `M=ΣwΔ`, and `K=ceil_sqrt(w₁w₂(Δ₁+Δ₂)²)`. Then `|S'−S|≤M` and `|σ'−σ|≤K/W`.

Require strict `|S−TW|>M` for P1, with the declared branch bound to the record class. P2-true requires `4A>(S+M+2K)²`. P2-false requires `R=S−M−2K>0` and `4A<R²`. Both branches have strictly positive certificate margins: **touching equality refuses**, while predicate equality remains false. All-zero envelopes take the ordinary identity path and cannot issue this warrant.

For trigger-mode P3, require `|r_trigger−H|>Δ_trigger` on the declared side. For weighted mode, prove `S=Wm+z`, `0≤z<W`, `m=floor(S/W)` and require `|m−H|>ceil(M/W)` on the declared side. Never substitute a rounded display mean.

Nonlinear proof construction uses the existing Bulletproofs 5.0.0 range API, not the experimental R1CS feature:

1. Range-prove both `b` and `1−b` within an 8-bit range to force a committed bit to 0 or 1.
2. For committed bits x,y,z, also force `x+y−2z` to be a bit. Exhaustive Boolean algebra gives `z=x*y`.
3. Link sixteen-bit decompositions to the authenticated old commitments by range-constraining a difference and its negative to zero. Reconstruct old `a²`, `b²`, `ab` from diagonal bits and pairwise AND commitments. Hence A and S² are genuinely constrained nonlinear terms, not freely supplied moments or a handwavy homomorphic linear relation.
4. Prove signed inequalities as nonnegative 96-bit integers using two 48-bit limbs, bounded complements and a zero equality. Reading/delta/floor/remainder constraints use bounded 64-bit ranges.

With validated weights totaling at most 10⁶, readings/bounds at most 40000, `S≤4×10¹⁰`, `Q≤1.6×10¹⁵`, and all expanded certificate terms below 2⁹⁶. Scalar modulus is much larger. Positive/complement ranges and bit/product constraints exclude modular-wrap substitutes. The same auxiliary commitment objects occur in both range arguments; context/constraint shape is fixed by public configuration and projection bits.

This is an engineering composition using the existing primitive. Its algebra and concrete tests are not an independently reviewed cryptographic security theorem. Current installed library range-protocol documentation and implementation were read. Full paper fetching remained introduction-only/403; no unread §5-body theorem or full reduction is attributed to it.

## Bindings, state and actual record integration

The proof transcript binds statement version, full active configuration, signed envelope and projection registration IDs, entire old/new record hashes, old context, new event/session/location/nonce, recipient/challenge/counter, projection fields and minimum expiry. Signed source context/purpose/identity/sequence/capture/calibration/commitment and registered weights authenticate the relation inputs.

For a protocol-v3 advisory, take the minimum of the signed envelope expiry, challenge expiry, new event deadline, and `captured_at_ms + evidence_ttl_ms` for **every authenticated observation in both bound records**, including each historical temporal baseline. The final recorded check must be strictly earlier than that minimum. This is the [local owner's 22 December 2026 00:59:44Z clarification](private-reuse-amendment-v1.md#authorized-v3-observation-expiry--22-december-2026), not external-client approval.

Only the advisory expires under this rule. Old support remains historical. New fusion observations must match independently supplied trusted current heads and advance in sequence and capture time. Including temporal context in the minimum does not require a current head or sequence for that context, or change the Sensor vote. Both records' role ballots authenticate against their own proposal IDs. Same-event or cross-event nonce reuse refuses.

`warrant_state::Verifier` requires a locally issued pending challenge and trusted active configuration, verifies the complete relation, consumes counter/event/nonce/source-sequence state, and fsyncs a replacement state file under an exclusive lock. Clock/expiry are checked before/after proof and after durable consumption at the recorded check instant. Pre-consumption failures do not consume a challenge; expiry/rollback at a checked instant withholds success without rolling consumed state back. Observed verifier time remains monotonic. Reopening preserves use state; concurrent/stale locks fail closed with no unsafe automatic lock removal.

The local ledger binds session-scoped nonces to event identities and event identities to full authenticated record hashes for both historical and current references. An identical historical record may be referenced again, including as the prior of a legitimate forward chain; a historical alias to another observed event or record refuses. Current-event consumption remains single-use. Local replay-state schema 2 retains these associations; schema 1 lacks them and refuses without clearing or inferring history. This local storage version is separate from record/proof arithmetic versions.

The final time observation follows the durable consumption commit while the exclusive lock remains held. Its maximum is durably checkpointed before reporting, including when it withholds success for expiry. A checkpoint I/O failure retains the lock, so a stale durable watermark cannot be reused on another call or reopen. No further clock observation is made after this watermark bookkeeping.

Successful Advisory results expose `validity="recorded-check-instant-only"`, `checked_at_ms` and exclusive `expires_at_ms`, all milliseconds in the warrant/request verifier-clock domain, with `checked_at_ms < expires_at_ms`. `checked_at_ms` is the final observed acceptance time whose maximum was durably checkpointed before reporting, not a pre-proof request timestamp. `requires_currentness_and_authorization_before_use=true` is mandatory; `action_released=false` and the separate use-time currentness/authorization gate remain unchanged. Neither return, delivery nor later-use validity is promised: expiry may pass during the final checkpoint/unlock/return bookkeeping while the returned result still correctly describes its recorded check instant.

Historical F2-B remains a failure of the former broader sentence, “if expiry occurs after consumption, success is withheld.” Frozen `reports/VERA-17-state-recheck.md` and its ordinary synthetic counterexample show success after expiry across final checkpoint/return. The new check-time decision authorizes a different bounded meaning; it does not turn that old failure into passing return-time evidence. F1 identity and original F2 durable-observation corrections remain independently checked at `66ca27c9`.

This is trusted **local** replay storage, not protected anti-rollback custody or a distributed service. State-file rollback/deletion/recovery, independent pin custody, authenticated live remote-head updates/publication races and distributed recovery remain deployment limitations, as in the existing register. Trusted head snapshots are not proof of a live sensing service.

`weighted::Runtime::register_reuse` and `certify_reuse` operate on actual worker-produced rounds, actor-owned signatures and fresh ballots. The external Evidence packet embeds the actual signed records and proof bindings; it does not contain authorized Disclosure objects. Fresh actor processing still runs. No avoided model inference or agent computation is claimed. Warrant acceptance is **advisory only**, always `full_decision_processing_verified=false` and `action_released=false`; it never invokes release or replaces recording, governance, fresh ballots or the separate authorization gate.

## Disclosure inventory

External Evidence contains old/new signed Record objects, signed envelope/registration, public projected outputs, contexts/IDs/configuration references, recipient/challenge/counter/expiry, randomized auxiliary commitments and two range-proof encodings. It reveals identities/linkage/timestamps, P1/P2/P3/P5 flags/summary fields, confidence/configuration and envelope bounds.

The separately serialized Advisory/report adds the public check-time contract, checked-at/expiry values and mandatory-before-use flag above. These are verifier-result metadata, not new private witnesses or a signed authorization receipt.

It contains no raw ppm, openings/blindings, exact sums/moments/margins, full StageRecord, reasoner prose or trace/reasoner salts. Internal Disclosure still contains those authorized private values and must never be exported. A recursive field inventory is tested against actual Evidence serialization. This is declared leakage, not unlinkability or a proof that outputs/side information can never infer a reading. Adaptive-query and unpublished-input privacy evaluation remain open.

## Matched comparator, measurements and acceptance

The ordinary indexed verifier may cache the same old record, obtain the same envelope/configuration/challenge, generate and verify the **identical complete relation**, and retain the same replay state. It is not identity-only. No candidate-only property is identified. Both paths pay authentication, registration/full prior check, proving, verification, replay storage, admission/retention, activation/maintenance and refusal costs.

The local actual-actor example reports these components and proof/export sizes. Its paired initial-state copy is a synthetic harness operation, not independent deployed custody. Fixed order/cold-versus-warm generators and small counts preclude superiority inference. The 1,000-operation primitive pilot, whole-service resource study, freeze and held-out criteria are not silently discharged. No new Pi campaign follows this pilot.

Acceptance inventory: exact/legacy boundary grid; both P1 branches, P2 quadratic branches and P3 trigger/floor branches; exact/adjacent/touching margins; actual out-of-envelope changes; signed versus presenter-chosen/modified envelope; statement/proof/reading/weight/config/source/event/challenge substitution; expiry including during verification; nonce/counter/restart/active-envelope changes; actual external disclosure; authentic majority disagreement versus forged tally; unchanged legacy signed behavior and cross-version refusal. See actual test/result/gap status in the build/status/register and completion evidence; an unexecuted case is not a pass.
