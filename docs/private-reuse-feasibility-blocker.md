# Private decision-reuse feasibility: arithmetic blocker

17 December 2026 · TID-9 · definition/validation only; no complete warrant built.

## Authorization and outcome

Great Adams authorized a bounded engineering feasibility exception at 10:21Z on 17 December 2026, explicitly retaining novelty/kill/acceptance criteria and accepting a possible no-novelty/no-benefit outcome. This is local authorization, not authenticated external-client approval. It is not permission to replace complete projections with P1 alone.

**SPEC DRIFT WARNING:** the candidate's exact P2 reference and actual production floating-point P2 flag disagree at exact ties. Its §3 requires checking agreement, and §9 explicitly includes ties and adjacent readings. Changing production arithmetic, weakening the agreement criterion or interpreting a narrower proof as complete is not authorized. The affected complete-warrant build is stopped. This is a reproducible arithmetic finding awaiting separately authorized independent review before any claim-status adoption, not a novelty determination.

Implemented here: a synthetic diagnostic example and two exact-reference tests supporting REQ-01/06/08 investigation. No production semantics, existing tests, signed bytes, frozen fixtures, thresholds or historical dispositions changed. REQ-02/03/04/05/07 integration and complete private P1–P3/P5 proof remain unimplemented.

## Minimal actual-engine reproduction

```sh
cargo test --locked --offline -p veri-adam-decision --example reuse_arithmetic_screen
cargo run --release --locked --offline -p veri-adam-decision --example reuse_arithmetic_screen -- --minimal
cargo run --release --locked --offline -p veri-adam-decision --example reuse_arithmetic_screen
```

Both diagnostic runs deliberately return exit **2** when they observe a production/reference mismatch; this is not a passing candidate acceptance result. JSON goes to stdout. Tests check the independent exact reference, not an altered production expectation.

Actual call path: `DecisionEngine::evaluate` → `calibration::fuse` → `RuleReasoner::infer` → `rule_recommendation`. The minimal run uses the repository's unchanged synthetic 500-pair calibration fixture, which yields weights 800000/200000, unchanged synthetic policy (800 ppm software-test threshold), confidence 0.8, a fixed 1000 ms clock and fresh independent engine instances. These are explicitly public synthetic inputs, not acquired readings, device secrets or physical calibration.

| Readings | Exact `4WQ−5S²` | Production P2 | Exact P2 | Local rule review | Fused / rule / crew class |
|---|---:|---|---|---|---|
| 32, 0 | 0 | false | false | false | NORMAL / NORMAL / NORMAL |
| 33, 0 | 0 | true | false | true | NORMAL / NORMAL / NORMAL |
| 34, 0 | 0 | false | false | false | NORMAL / NORMAL / NORMAL |

For 33/0, exact mean is `132/5`, variance `4356/25`, and both dispersion and half-mean are exactly `66/5`. Production returns mean `26.4`, dispersion `13.200000000000001`. Half-mean binary64 bits are `4623620557439919718`; dispersion bits are `4623620557439919719`, one ULP higher. The strict comparison is therefore true. This affects the **P2 dispersion review flag**, and in this fixture P5's human-review field, not the integer fused classification or crew majority. No action is released.

Independent algebra: `WQ−S² = w₁w₂(r₁−r₂)²`, so `4WQ−5S² = 4w₁w₂(r₁−r₂)²−S²`. The new tests compare both formulas and hand-specified `[3,7]`, `[3,8]`, `[3,9]` strict-boundary vectors. This author's derivation and exact-rational decoding cross-check are not a separate blind reader.

The fixed grid contains **783,706 evaluated rows**, retaining duplicates and both source orders: five weight pairs, all readings 0..64, a declared boundary-value Cartesian grid, and two exact-tie rays with ±1 coordinate neighbors. It found **30,780 mismatched rows**, all exact ties, and **zero observed off-tie mismatches**. Those are counts in this diagnostic grid, not independent sessions, population prevalence or a proof of off-tie agreement.

Local verification: the two new exact-reference tests and 50 unchanged decision/records regression tests pass; example Clippy with warnings denied, formatting and whitespace checks pass. Debug and release minimal JSON agree byte-for-byte, and the final-source release grid reproduces the original grid JSON. These checks validate the diagnostic and preserve existing behavior; they do not pass the candidate's failed arithmetic-agreement gate or certify a new warrant.

## Complete-relation boundary

The intended statement must bind both authenticated committed reading pairs, bounded readings and actual deltas, registered signed/versioned envelopes, source/weight identities, whole configuration including rule identity/confidence, old record and both event/nonces/capture times, projection fields, expiry, recipient/challenge and single-use counter. P1 is exact threshold class; P2 is the unresolved production/reference flag; P3 uses the configured trigger reading or **integer quotient floor**; P4 is unchanged source/role/quorum/configuration identity; P5 is only the configured local rule's class/severity/action/review, not a competing selected recommendation.

P2 requires a sound nonlinear/squared-reading relation or a proved equivalent. Existing linear weighted range proofs do not establish it. No full Bulletproofs reduction was verified here; earlier partial paper retrieval is not upgraded. No fresh proof construction or external literature search was needed to reproduce this blocker.

A complete external statement must not export exact weighted sums, moments, margins, readings, openings or private reasoner text. The diagnostic JSON contains synthetic arithmetic deliberately; it is **not** a restricted-verifier export. No new private warrant export exists to audit. Existing `Record` and `Disclosure` remain distinct; `Disclosure` contains raw event/stage/openings and salts and must not be exported externally. Existing restricted serialization copies `record.json`, `private-proof.json`, `request.json`, `private-verification.json` and any authorization receipt, plus trust/journal/checkpoints, not the disclosure or full round.

Projection equality cannot make old support current, replace fresh role ballots, lower eligible-set quorum, change recommendation selection, or release an action. Actual record/currentness/replay/authorization integration, complete old/new adversarial acceptance and matched lifecycle measurement remain blocked, not passed by existing one-event tests.

## Resolution options: assessment, not adopted changes

| Option | Semantics and affected acceptance | Feasibility / coverage / costs |
|---|---|---|
| Preserve actual binary64 behavior in the proof | Preserve production REQ-01/P5 behavior. The proof must constrain the actual rounding, reduction order, square root and strict comparison, with bound compiler/runtime behavior, rather than silently call the exact polynomial equivalent. Candidate §3's reference formulation and §9's agreement expectation would need an explicit reconciled definition; requirements themselves are not edited here. | Larger statement, implementation and verification burden; no supported estimate. Finite-grid agreement is not a proof. Both candidate and rival pay these costs. |
| Explicitly authorize exact-integer production semantics | Use strict `4WQ > 5S²` in production and proof. This changes observable review at some ties and therefore rule outputs; it requires explicit scope/semantics authorization and versioning under REQ-01/02/03/06. Candidate §3's production-description/agreement test must be revised deliberately. Preserve old signed records as legacy. | Potentially simpler integer relation, but still needs genuine nonlinear binding and complete integration. Migration, independent regression and legacy-verifier costs; not implemented or authorized here. |
| Conservative refusal with ordinary full-check fallback | Could preserve production behavior and all complete projection obligations on certified cases **if** a sound rounded-error guard proves exact/production agreement throughout the admitted old/new envelope. Fallback must run the actual floating engine and all currentness/ballot/governance checks. Merely skipping mismatches in the grid would weaken the existing blanket agreement criterion; no such weakening is assumed permitted. | Ties and near-boundary envelopes reduce reuse; failed proof/guard, fresh full checks, authentication, state and refusal costs must count. No workload coverage or cost estimate exists. A zero-drift or P1-only substitute is not a complete pilot. |

Recommendation: preserve the actual production behavior while the owner resolves the reference/acceptance conflict; do not silently pick any option. Conservative refusal is a plausible engineering avenue, **not demonstrated compliance** with the existing agreement criterion. Candidate §4 already refuses noncertifiable margins, but that does not make a failed §9 agreement test pass.

No accepted false warrant or exploit was demonstrated: no such warrant exists, and the listed tie vectors may fail the candidate's conservative margin test anyway. The finding blocks an unqualified reference-equivalence claim, not the existence of every possible sound conservative implementation.

## Matched comparator and deferred acceptance

The strongest ordinary verifier receives the **same** envelope registrations, private proof relation, authenticated old/new evidence, whole configuration, projection certificate, disclosure limits, challenges and replay/currentness state. It may index the old record, verify the identical warrant, or prove/check the new projections directly. There is no identified candidate-only property. No comparator timing or superiority result was run.

After semantic resolution, both paths must count registration, authentication, old-state admission, proof generation/verification, lookup, updates/expiry, persistent replay-state reservation/recovery, refusal/fallback, recording and authorization. Required acceptance remains honest reuse/refusal; ties/adjacent margins; signed vs presenter-chosen envelopes; reading/range/weight/proof substitution; event/challenge/config/source change; expiry/dropout/renormalization; nonce/counter replay; actual export disclosure; authentic majority disagreement vs forged quorum. Existing regression tests do not replace those unbuilt candidate tests. No Pi measurement question is credible before complete local correctness.

## Sources and limits

Governing sources read directly: repository `AGENTS.md`, root `CREW.md`, requirements register REQ-01–10; original proposal §5 ¶31–32; original CO2 §§6–11 ¶68–149, especially matched assurance ¶90 and currentness ¶92; ADAM manuscript §3.2.3–3.5.3 pp.13–20. Candidate §3/§4/§5/§9 and comparison G1 require semantic agreement before cost interpretation. Local documents are requirements/claims, not proof of novelty.

Code checked: `crates/decision/src/calibration.rs:182–235`, `reasoner.rs:9–46`, `pipeline.rs:216–313,345–352,679–696`; `crates/records/src/lib.rs:86–127,169–237,239–277`, `private.rs:46–325`; actual actor connection `crates/agents/src/weighted.rs:585–671`; export allowlist `crates/cli/src/authenticated.rs:500–551`. Prior VERA-10/11/14 reports and accepted ProofKV/zkARc reconciliation were read as attributed evidence, not re-executed paper research or new Pi validation.

Reproduction host: macOS 27.0.1, build 26A434; Rust 1.98.1 (`48a229cea`, LLVM 22.1.8), target `aarch64-apple-darwin`; locked/offline dependencies. Source base `1d6b30b`; no production crate changes. Compiler/host and binary hashes plus raw outputs are retained in the internal handoff. The original checkout's unrelated dirty edits remain untouched.
