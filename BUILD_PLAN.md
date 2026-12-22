# Verifiable ADAM build plan and open concerns

## Temporal-context expiry regression — 22 December 2026

TID-26 · REQ-05/06/07. Under the [22 December 00:59:44Z local decision](specs/private-reuse-amendment-v1.md#authorized-v3-observation-expiry--22-december-2026), enumerate all authenticated observations in both v3 records, including temporal baselines. Isolate the prior baseline as the earliest constraint, ahead of the envelope, challenge, new event deadline and all other observations. Check final time immediately before and at expiry, durable consumption and replay after reopen. Keep the earlier challenge-limited result separate. No runtime, v2 or recovery change is required by this regression.

Verified locally: `cargo test --offline --locked --release -p veri-adam-agents --test temporal_expiry` (one test covering both boundary cases). See the [result and limits](docs/project-status.md#local-v3-temporal-context-expiry--22-december-2026).

## Current-master integration — 18 December 2026

TID-12 integrates the accepted pilot onto fetched master `89f39918f4a599433ef7df4ad02a7e795d6c612f` in a new local branch, preserving the original reviewed/public `d076acc` branch and the owner's dirty checkout. Captain's 16:05Z representation decision keeps the canonical candidate, original evidence manifest/checker and all 645 upstream additions byte-identical. The [separate versioned amendment](specs/private-reuse-amendment-v1.md) carries the already authorized active numerical/version/check-time wording, read with the unchanged [historical candidate](specs/novelty-candidate-v1.md) and [complete contract](specs/private-reuse-exact-v1.md).

Rust/Cargo/toolchain content is identical to accepted `d076acc`; six numerical and three temporal paragraphs are retained verbatim. Actual current-master workspace tests/lint, grid, legacy and actor checks are recorded in TID-12 alongside evidence-manifest/link/source-identity checks. No numeric/runtime, kill-rule or historical-digest change; no concrete runtime delta requiring a repeated construction audit. This local assembly has not been published or merged, and existing independent security-assurance limits remain.

## Authorized check-time advisory contract — 18 December 2026 08:50Z

TID-9 / REQ-05/07. Great Adams explicitly chose **Check-time validity**: advisory validity at the recorded check instant, durable observation before reporting, consistent updates/tests, and separate currentness/authorization before use. This local scope change supersedes the earlier broader temporal sentence only; it is not external-client approval or evidence that validity through return passed. Frozen recheck VERA-17 confirms F1 and original F2 persistence at `66ca27c9`, but F2-B still demonstrates the old return-time guarantee failing across final checkpoint/unlock/return.

Advisory/actual report fields now expose `validity="recorded-check-instant-only"`, final `checked_at_ms`, exclusive `expires_at_ms`, and `requires_currentness_and_authorization_before_use=true`. The observed maximum is durable before reporting. Return/delivery/later-use validity is expressly not promised; separate authorization is unchanged and no warrant releases an action. Numeric/exact-P2/legacy semantics, identity/schema/refusal fixes and novelty criteria remain unchanged.

Acceptance: **149 release workspace tests**, all-target warnings-denied Clippy, format/whitespace and exact grid (783,706 calls, zero mismatches) pass. Five contract tests include serialized public-result fields and a preserved F2-B state-size/continuing-clock fixture: the old return-time predicate remains false while the newly authorized check-time predicate and durable maximum hold. Seeded history is synthetic, not authenticated executions. Full parallel testing exposed a timestamp-only fixture-directory collision; a per-process counter fixes the harness without weakening checks, and the full rerun passes. Actual actor/ordinary attempt 05 reports both check times/expiry and mandatory-before-use flags. Focused final contract recheck remains pending; no Pi/deployment/push/publication action or security/benefit claim. Earlier sections below are historical stages, not proof that the broader temporal guarantee passed.

## Review-directed local state corrections — 18 December 2026 (Lagos)

TID-9; REQ-05/07, under the existing pilot authorization and Captain's 00:43Z direction. Frozen independent bounded review VERA-17 at `7edc5511` found F1 medium (historical nonce/event alias) and F2 low (unretained final clock observation); neither demonstrates a false numeric proof or action release. Both were reproduced by failing synthetic regressions before correction. The ledger now pins historical/current nonce/event/record associations while allowing identical historical references and valid forward chains. The final post-consumption time is checkpointed under the same lock; persistence failure keeps a fail-closed lock. Local replay-state schema 1 refuses without history reset; schema 2 is distinct from record versions.

Current correction validation: **148 release workspace tests pass**, all-target warnings-denied Clippy, formatting/whitespace, unchanged exact grid (783,706 calls, zero mismatches), and actual actor/ordinary attempt 04 pass. New cases cover historical aliases, changed historical record identity, legitimate repeat/chain/reopen, final-time rollback and exact-expiry consumption, checkpoint-write failure, and legacy unpaired state refusal. Frozen review/original diagnostics remain unchanged. Focused independent recheck of the new head is pending; provider-narrowed review was not a security audit. No new numeric semantics, novelty criteria, deployment/Pi/publication/access change or advantage claim.

## Exact-version bounded reuse pilot — 18 December 2026 (Lagos)

TID-9; REQ-01–08 engineering feasibility only. Great Adams's 17 December 10:21Z exception and 11:09Z exact-rule decision authorize protocol-v3/new-policy exact P2, not authenticated client approval or changed novelty criteria. The [complete local contract](specs/private-reuse-exact-v1.md) now covers authenticated old/new pairs, genuine nonlinear P2 binding, configured trigger/floor P3, pinned local-rule P5 determinants, signed active envelopes, actual worker records/fresh ballots and durable single-use advisory verification. Legacy v2 behavior/bytes and frozen disagreement diagnostics remain unchanged; cross-version/configuration reuse refuses. P2 equality=false; touching certificate bounds refuse.

Verification: 144 release workspace tests pass, workspace/all-target Clippy with warnings denied passes, and the exact-version actual-engine grid has zero mismatches in 783,706 evaluated rows. The preserved legacy minimal diagnostic still exits 2 and reproduces its frozen JSON byte-for-byte. Actual-worker/ordinary-verifier local feasibility succeeds after fixing an actor-context version mismatch caught by the first attempted integration run. The existing journal/authorization gate has a new-version regression; no warrant releases an action.

This is not full private processing, a security audit, a 1,000-operation primitive pilot, a frozen advantage trial or Pi/physical validation. Trusted local head/config/time/state assumptions, protected rollback custody, live/distributed acceptance and privacy/side-channel evaluation remain open. The ordinary verifier receives the same complete relation and state; no candidate-only benefit is demonstrated, and fresh actor processing still runs. The [separate amendment](specs/private-reuse-amendment-v1.md), read with the unchanged [historical candidate](specs/novelty-candidate-v1.md), register and project status are aligned. Earlier stopped-build entries below are historical, superseded only by the explicit numerical authorization and this bounded implementation evidence.

## Bounded private-reuse feasibility exception — 17 December 2026

TID-9; REQ-01/06/08 definition/validation only. Great Adams authorized a local feasibility build exception at 10:21Z, retaining all novelty/kill/acceptance criteria; this is not authenticated external-client approval. The required actual-engine P2 screen found 30,780 exact-tie disagreements in 783,706 synthetic evaluated rows between production `f64` and candidate exact `4WQ > 5S²`. The complete-warrant build is stopped, not replaced by P1 alone. Production semantics, signed history, existing tests and thresholds are unchanged. Complete proof/integration/comparator costs and candidate acceptance remain unimplemented/unmeasured. See [the reproducible blocker and resolution assessment](docs/private-reuse-feasibility-blocker.md); the traceability register and project status are updated together. No novelty decision or Pi campaign follows.

## Full cache acceptance inventory and ordinary comparator screen — 14 December 2026

Acceptance evidence: 43 local scenario cases and all 324 cells pass semantic/withdrawal checks (57,996 queries, 11,664 updates per grid driver); actual-v2 30-step comparison passes; six publication scenarios pass in separate post-close/focused checks. Workspace tests, example acceptance test, records all-target Clippy, formatting and whitespace checks pass. Original failed reports and adverse timing directions remain preserved. See [the final screen result](docs/cache-screen-20261214.md).

REQ-01/02/03/04/05/07/08: [the full acceptance inventory and decision](specs/cache-acceptance-matrix.md) governs this follow-up. Five conventional paths now include the current B3 equivalence control, cached minimum expiry, bounded scheduled expiry, bounded positive-signature reuse and their combination. All receive the same complete snapshots/content/time; no new algorithmic or assurance distinction is identified. The default runtime cache configuration and signed decision semantics remain unchanged. The fixed 324-cell local screen preserves every cell and adverse direction. Actual archived-v2 replay also checks the combined ordinary candidate.

G1 remains incomplete overall: AM21/AM22 explicitly block concurrent authenticated remote-head publication and distributed update/recovery. The first failed fixture oracle and the later publication harness lock failure are retained; neither changes quorum or production locking. Focused post-close publication verification is separate from the cost grid. **Do not perform further Pi runs aimed at establishing current B3 novelty.** Current C3 closes as mechanism equivalence; full-process privacy, physical validation, protected provisioning/pins and the accepted novelty gate are not waived. See the traceability register for final acceptance evidence and artifact paths.

## Contribution/comparison setup — 14 December 2026

REQ-01/03/04/05/08: [the contribution and comparison contract](specs/contribution-and-comparison.md) now governs the next research gate, with a [primary-source screening ledger](specs/closest-work-screen.md), runnable actual-v2 development replay and an explicitly blocked confirmatory freeze template. Current `records::reuse::Dependencies` is mechanism-equivalent to an ordinary indexed cache; it still calls ordinary support checking. No distinct B3 algorithm or superiority is established. Do not duplicate this implementation under a comparator label and infer novelty from timing noise. B2-direct remains an ablation, not the strongest proactive-invalidation comparator.

Exit sequence: G0 definition/equivalence disposition → G1 complete independent acceptance matrix → G2 strongest conventional comparator screening and fixed Pi pilot → G3 populated hashed confirmatory freeze → G4 held-out correctness/resource decision → G5 additional-property plus efficiency novelty gate. Current work sets up G0 and starter G1 infrastructure; it does not close G1–G5. Acceptance: 30-step smoke plus 90-step repeated replay, six deliberate harness refusal checks, all 33 records tests, records all-target Clippy, formatting and whitespace checks pass. Reports: `runs/matched-cache-development-20261214/`. Preserve the existing model/policy/deadline baseline; prompt troubleshooting is a separate experiment. Full private processing, physical validation, provisioning/recovery and protected pins remain open. No behavioural deviation is introduced. Earlier checklist/status sections below are historical implementation planning; use the traceability register and this contract for current research gates.

**MANDATORY SPECIFICATION CHECK:** Follow [AGENTS.md](AGENTS.md) and [the requirements traceability register](specs/requirements-traceability.md) before implementation, simulation or demo work. Existing code and passing fixtures do not authorize different requirements. On an unapproved deviation, give a **SPEC DRIFT WARNING** identifying the source, mismatch, impact and required resolution before changing the affected behaviour.

**Legacy drift:** the retained equal-weight, boolean-only decision path and its requirement that crew classification equal the fused threshold are provisional implementation choices, not instructions in the client refinement. They are not the corrected connected v2 pipeline. Preserve their signed records as legacy evidence; use the traceability register for current v2 implementation evidence and remaining gaps. The register records current user-approved proof and procurement scope.

This is a new project based on the accepted veri-ADAM proposal and its CO₂ experimental refinement. Its main experiment compares dependency-aware verification with a competent expiry-aware cache under identical acceptance rules. An efficiency advantage is a hypothesis, not an established result.

This checklist records concerns to resolve during implementation. Unchecked items are open decisions, not completed capabilities. The structure below is a proposed starting architecture; no previous project code has been copied.

## Pi testing instructions

The [README runbook](README.md#using-the-two-raspberry-pis-for-tests-now) explains how to test the current build on the owned Pi 5/Pi 4: clone from GitHub and pin the same source commit, install the pinned toolchain, run native checks, generate on one Pi, independently verify on the other, optionally tunnel existing Mac model/history services, and archive test evidence. It distinguishes operator-trusted replay inputs from production provisioning and records live sensing/peer transport as unfinished. Documentation is not a completed hardware milestone.

## Pi 4 native setup — 7 December 2026

REQ-09 device-preparation evidence, supporting later REQ-01/02/03/04/06/07 checks: user-supplied terminal output from `ben@gateway` reports successful dependency fetching, formatting, 131 passing workspace tests with zero failures, a native release build (4m 57s) and Clippy with warnings denied (48.42s). The earlier reported checkout was `b0729fbc7822aeb1ce6162442e62409634166bc3`; the user ran source-commit/status capture commands, but their file contents have not been inspected. A replacement SD card is user-reported. After a compiler SIGBUS, replacing only the pinned rustc component was followed by successful compilation; the underlying cause is not established. The supplied post-replacement diagnostic snapshot shows writable ext4, ample space/RAM, `get_throttled=0x0` and no earlier-style I/O errors in the supplied kernel-log tail; this is not a storage-health certification.

Acceptance evidence is pasted terminal output, not independently retrieved device artifacts. Missing `runs/setup-pi4-new-card` prevented initial test/build log capture; later inventory and Clippy/source metadata were directed to `runs/setup-pi4`. Complete fresh inventory/provenance review, resource-report inspection and cross-device private-package verification remain pending. No physical acquisition, permanent provisioning, distributed crew, full private-process assurance, matched performance advantage or new approved deviation is claimed.

User-reported Pi 4 synthetic rules run `runs/pi4-rules-20261207T141926Z` subsequently completed: weighted-normal, weighted-anomaly, temporal-spike and degraded-crew each reported `verified_current_awaiting_recording` followed by durably recorded advisory authorization; missing-ballot remained `unconfirmed`, and tampered-source was `withheld_before_decision`. Before/after inventory and `/usr/bin/time -v` capture commands were supplied, but their file contents and saved proofs/journal have not been independently inspected. This supports a partial on-device synthetic integration milestone for REQ-01/02/03/04/06/07/09; cross-device verification remains open, with no physical acquisition or efficiency claim. No behaviour or approved scope was changed.

Subsequent user-supplied serialized checks accepted the exported weighted-normal two-commitment proof with authenticated NORMAL crew ballots, verified the exported journal at checkpoint sequence 15, and verified historical advisory authorization. Reports explicitly leave full private decision processing, live currentness and action release unproved. The supplied pin was beside the producer run; `independent_pin_supplied=true` does not establish independent checkpoint custody. `/usr/bin/time -v` reports 3.31 s elapsed, 3.09 s user, 0.04 s system, 5,336 KiB peak RSS, zero swaps and exit 0 for this one synthetic rules command. These are whole-command pilot measurements, not per-proof costs, model inference measurements or matched B2/B3 evaluation. Other case exports, before/after inventories, cross-device checks and independently retained pins remain to be inspected. Original device artifacts have not been retrieved here.

Cross-device continuation, 7 December 2026 (user-supplied terminal evidence): the operator copied Pi 4's restricted export and separately selected trust/checkpoint/normal-case request via the Mac to Pi 5 (`evidra`), retaining a Mac checkpoint copy. All three Pi 5 SHA-256 values matched the supplied Mac hashes. Pi 5 accepted the normal-case private weighted-fusion proof, verified journal checkpoint sequence 15 and verified historical advisory authorization. This establishes a reported Pi 4-producer/Pi 5-checker synthetic pilot for REQ-02/03/04/06/07/09, not a live distributed crew or the reverse-direction checker test. Normal-case proof scope remains two bounded authenticated committed inputs plus authenticated ballots, not full private processing; historical authorization does not establish live currentness. Manual checkpoint retention is evidenced by transfer output, not a protected automated custody service. Pi 5 subsequently rejected a copied normal-case proof with one flipped proof byte: `accepted=false`, `private_fusion_verified=false`, reason `Proof verification failed.`, exit 1. This is reported cross-device negative-case evidence for REQ-06, with original signed/exported files preserved. Pi 5 then refused the unchanged valid proof using the separately constructed exact-expiry replay request: `accepted=false`, reason `private support expired or replaced`, `private_fusion_verified=false`, no action release. The exit status of this expiry invocation was not supplied. This is reported freshness-gate evidence for REQ-05/06, not a live clock/peer-head demonstration. Remaining case exports, reverse-direction Pi 5-producer/Pi 4-checker validation, checker build provenance, original artifact review and fresh inventory/thermal inspection remain open; no approved deviation is introduced.

Pi 5 rules crossover preparation, 7 December 2026 (operator-supplied terminal output): `evidra` reported checkout `b0729fbc7822aeb1ce6162442e62409634166bc3`; `git status --short` showed only untracked `incoming/`, the earlier transferred evidence directory, and no tracked source changes. Fresh synthetic run `runs/pi5-rules-crossover-20261207T163044Z` reported verified processing plus durable authorization for weighted-normal, weighted-anomaly, temporal-spike and degraded-crew, missing-ballot unconfirmed and tampered-source withheld before decision. Exit status was 0. Whole-command measurements were 2.61 s elapsed, 2.10 s user CPU, 0.00 s system CPU, 4,688 KiB peak RSS and zero swaps. These are single-run rules measurements, not inference or matched-performance results. Source/status and before/after inventory capture commands were supplied; saved contents and reverse-direction Pi 4 checks remain uninspected/pending. This adds partial REQ-01/02/03/04/06/07/09 device evidence without changing scope or establishing novelty.

Reverse-direction serialized checks, 7 December 2026 (operator-supplied Pi 4 terminal output): all seven separately selected trust/checkpoint/request hashes matched the Mac copies for `pi5-rules-crossover-20261207T163044Z`. Pi 4 accepted all five private weighted-fusion proofs (exit 0 each). Authenticated crew classes were NORMAL for weighted-normal and temporal-spike, ANOMALY for weighted-anomaly and degraded-crew, and absent for missing-ballot. The journal verified at sequence 15; all four resolved-case historical authorization receipts verified with exit 0, with live currentness and full private processing explicitly false. The missing-ballot receipt was checked absent. This adds reported bilateral synthetic producer/checker execution evidence for REQ-02/03/04/06/07/09; it does not establish physical sensing, distributed crew voting, whole-process privacy or research novelty. Pi 4 rejection/expiry tests on the new Pi 5 package, original artifact review, complete checker provenance and inventory/resource inspection remain pending. The earlier client DOCX dated 7 December predates this crossover result and remains a historical snapshot.

Pi 4 negative-case continuation (operator-supplied terminal output): the corrupted-proof invocation returned `accepted=false`, reason `Proof verification failed.`, `private_fusion_verified=false`, exit 1; the expired-request invocation against the original Pi 5 proof returned `accepted=false`, reason `private support expired or replaced`, `private_fusion_verified=false`, exit 1. Both report no action release. The supplied transcript also shows an interrupted/malformed Python preparation paste before these checks; test input files existed and were parsed, but exact byte-mutation and expiry-boundary construction must be confirmed from saved files before counting those input properties as independently inspected. This supports reported reverse-direction refusal behaviour for REQ-05/06, not completion of the full adversarial matrix. Archive the original runs, saved checker/test inputs, provenance and inventories next. No behaviour or requirement was changed.

## Pi 5 pilot test04 — 3 December 2026

The user supplied terminal evidence from `runs/pi5-test04`: three actual llama.cpp responses (27.51–28.87 s) reached verified private weighted fusion and durable advisory authorization; degraded-crew and missing-ballot cases timed out before a selected recommendation, while tampered source was rejected for an invalid signature. Thermal/power flags changed from `0x0` to `0xe0000` during the run interval. This is partial device evidence for REQ-01/02/03/04/06/07/09, not six-case acceptance, physical validation or REQ-08 efficiency evidence. Agent-command RSS/CPU measurements exclude the separate inference server. Inspect original signed artifacts, measure server resources and establish stable thermal conditions before repeatable timing claims; preserve the 30-second deadline and full role/quorum/governance semantics. See [the pilot evidence and remaining gates](docs/pi5-pilot-test04.md). Results are user-reported; original Pi artifacts have not been independently inspected here.

## Pi-first runtime milestone — 2 December 2026

REQ-01/03/04/09: the user selected direct llama.cpp inference for Pi 5. The connected runtime now supports `llama` and `llama-history` with the same seven-field schema, weighted logic, quorum, deadline, proof and authorization gates. The README prefers one CPU-only process, three threads, context 4096, one slot and batch/ubatch 128, with file checksum and loaded-model checks. Ollama is optional. Thirty Rust tests, eleven Python tests, formatting and Clippy pass. A real CPU-only Mac run using the existing 522 MB GGUF returned five responses without repair/fallback, authorized four cases and withheld missing-ballot/tampered-source cases; independent serialized record/proof/audit checks pass. The smaller 397 MB candidate's exact artifact, Pi feasibility/quality, live semantic history and matched efficiency remain unvalidated. See [runtime acceptance evidence](specs/weighted-agent-runtime.md#pi-first-llamacpp-backend--2-december-2026) and [Pi instructions](README.md#pi-5-preferred-runtime-llamacpp-2-december-2026). No policy deviation is introduced.

## Smaller on-Pi model milestone — 1 December 2026

The connected runtime now defaults to Qwen3 0.6B with an explicit model override for comparisons (REQ-01/03/04/09). The user reports that the Pi 5 rules run completed; its artifacts have not been inspected here. The [Pi-local model instructions](README.md#optional-ollama-comparison-on-pi-5) retain the seven-field interface, quorum, deadlines, proof and governance, and distinguish Mac integration evidence from still-unmeasured Pi model feasibility. No UI changes, policy relaxation or physical-validation claim is added.

Acceptance: 13 CLI tests, formatting and Clippy pass. A real synthetic Mac 0.6B run returned five structured responses without repair/fallback; four authorizations succeeded, the missing-ballot case was withheld and tampered evidence stopped before inference. Serialized record/proof and audit checks pass. A deliberately absent model fails preparation without substitution. Evidence is retained in `runs/weighted-agents-qwen06-mac-pilot/integration-validation.json` and `runs/weighted-agents-missing-model-pilot`. These are local ignored artifacts, not GitHub-distributed data. Pi model performance/quality and the smaller model's semantic-history run remain unvalidated.

## Connected-agent continuation

The user requested actor integration and explicitly deferred UI work. The [connected runtime contract](specs/weighted-agent-runtime.md) records the delivered actor-owned signing, authenticated temporal support, real weighted private proof, v2 ordinary/dependency checks, restricted export and signed durable advisory-authorization gate. Rules and actual local Qwen runs pass the valid and withholding cases. Historical retrieval now passes live Weaviate/MiniLM validation, including independently verified signed historical evidence, 0–4 prior records in actual Qwen context and required-store failure withholding; SSH IPs are needed for Pi preparation. Physical acquisition, persistent device identities/secure peer services, full distributed recovery and matched confirmatory evaluation remain open. No novelty or hardware result is claimed.

## First implementation milestone

**Authenticated v2 contract/checker milestone:** `crates/records` now authenticates the corrected weighted engine's actual evidence, registered weights, full trace/reasoner references, eligible roles, ballots, final action and governance. It includes real hiding commitments and separately held authorized disclosures. The independent checker does not call producer rule functions. New encoding/adversarial tests and both rules/local-Qwen runs are recorded in [the v2 contract](specs/authenticated-decision-v2.md). Legacy signed bytes remain unchanged. This completes the local record/checker step of REQ-02/03/04, not the entire agent integration phase: actual worker/UI migration, authenticated history export, ZKP, runtime dependencies, durable acknowledgment/release and hardware validation remain open. No advisory is released and no proof is claimed.

**Corrective decision-stage implementation:** `crates/decision` now supplies shared weighted calibration/fusion, temporal Sensor logic, complete seven-field recommendations, role-specific ballots, strict crew formation/quorum, competing-recommendation selection, final assembly, repair/fallback and application governance. Source mapping and configurable-policy boundaries are in [the decision-stage contract](specs/adam-decision-stage.md). Tests cover both directions of legitimate fusion/crew disagreement and preserve selected confidence separately from crew support. Its unsigned stage is now wrapped by the authenticated v2 component above. Records await durable acknowledgment and cannot claim release. Existing agent workers/UI still use the legacy path until migration; semantic retrieval, ZKP, runtime dependencies and durable audit remain open.

The project now has a Rust workspace with `protocol`, `verification`, `reference`, and `cli` crates. It implements signed synthetic measurements, signed proposals/ballots, the provisional B1 checker, explicit current/historical outcomes, and adversarial fixtures. Read [README.md](README.md), [the provisional protocol](specs/protocol-v1.md), and [the next milestones](specs/next-milestones.md). The larger checklist below remains open wherever final research semantics or actual Pi validation are still required.

The second software milestone adds `cache` and `replay`: bounded B2 signature/decision caches, fresh time/checkpoint checks, a 31-step frozen synthetic workload, saved reports/manifests, and maintenance counters. The [B2 contract](specs/b2-cache.md) defines what is reused and what B3 must preserve. Final research baseline freezing, physical deployment, and confirmatory evaluation remain open.

The third milestone adds `dependencies`: a B3 reverse source/claim index using the same B2 cache and trusted snapshots. Both frozen workloads now compare B1/B2/B3/reference outcomes. The [B3 contract](specs/b3-dependencies.md) records the index mechanics, full-snapshot overhead, and neutral signature-count findings; no efficiency advantage or novelty is claimed. Alternative support and incremental fusion remain open.

The simulation milestone adds `simulation`: deterministic environmental signals, discrete virtual-time claim delivery, source/network faults, tampering/replay, independent scenario expectations, and a self-contained playback file. See [simulation version 1](specs/simulation-v1.md) and [the remaining project work](docs/project-status.md). This is not physical sensor validation, distributed consensus timing, or measured hardware performance.

The research review is reconciled in [review decisions](specs/review-decisions.md): current semantics are ADAM-inspired; strong indexed-cache equivalence is the working hypothesis; privacy format is a pre-collection decision; and Pi preparation/microbenchmarks proceed alongside design work.

## Language and implementation direction

Use **Rust for the protocol, verification, cache, dependency manager, replay engine, and command-line services**, and **Python for sensor acquisition, experiment orchestration, and analysis**.

Rust keeps the verification paths and B1–B3 comparisons in one implementation language and lets us selectively adapt the earlier evidence and expiry mechanisms. Python keeps hardware integration and data analysis separate from protocol authority. Python acquisition supplies measurements; the Rust service validates, encodes, and signs them. Python must not independently implement a second canonical signing format.

Keep the first implementation small: a Cargo workspace, local files and command-line tools, followed by bilateral transport. Defer a dashboard, blockchain anchoring, and proof-system selection until their requirements are established. Use established cryptographic libraries; do not implement cryptographic primitives ourselves.

- [x] Adopt Rust for the protocol/verification core and Python for later acquisition/orchestration/analysis.
- [ ] Choose and pin the Rust toolchain, Python environment, and dependencies after checking support on the actual Pis.
- [ ] Record actual Pi models, RAM, OS, and available sensors; do not assume the procurement table matches existing hardware.
- [ ] Check candidate cryptography and sensor libraries against their official documentation before choosing versions.

## Research comparison and baseline fairness

- [ ] Specify B2's cache key, retained metadata, expiry handling, invalidation rules, and revalidation granularity.
- [ ] Specify exactly what B3 adds: affected-claim indexing, partial recomputation, alternative support handling, or another explicit mechanism.
- [ ] Distinguish evidence expiry from dependency tracking. Individual expiry times do not automatically provide selective recomputation.
- [ ] Allow a legitimate cached-decision expiry derived from the earliest required evidence expiry. A single timestamp alone does not make B2 unfair.
- [ ] Give B2 competent conventional caching rather than deliberately withholding ordinary optimizations.
- [ ] Hold visibility, trust assumptions, verification checks, check times, and acceptance semantics constant between B2 and B3.
- [ ] Use an independent reference evaluator to judge acceptance; agreement between B2 and B3 alone is insufficient.
- [ ] Define comparable work counters, including invalidation, indexing, and cache-maintenance costs. Measure total resource costs as well as avoided checks.
- [ ] Include workloads where B3 may offer no benefit or cost more, alongside stable, unrelated-update, bursty, and shared-support workloads.
- [ ] Decide the research response if B2 and B3 are equivalent or B3 provides no practical improvement. Report the result without weakening B2.
- [ ] State a contribution beyond ordinary indexed caching, or explicitly report equivalence; do not treat the current reverse index as novelty by itself.
- [ ] Predeclare new neutral/adverse workload families before additional tuning; existing exposed corpora are development evidence only.

## Event format and cryptographic bindings

- [ ] Freeze versioned measurement, ballot, decision-bundle, and verifier-report schemas.
- [ ] Choose deterministic canonical serialization and publish exact signing bytes and cross-process test vectors.
- [ ] Define numeric units, precision, allowed ranges, and integer encoding before signing or proving values.
- [ ] Define domain-separated signing and hashing contexts for each record type.
- [ ] Bind sensor identity, role, sequence, event context, policy, and commitment references without circular hash definitions.
- [ ] Define how an existing sensor measurement is referenced by a later decision event; distinguish measurement identity from decision-event identity.
- [ ] Define nonce, sequence, duplicate-delivery, replay, restart, and persistence behavior.
- [ ] Specify key provisioning, node/role authorization, rotation, and revocation. Keep private keys out of datasets and source control.
- [ ] Define malformed-input rejection and record-size limits before accepting network bundles.

## Decision and quorum semantics

- [ ] Define the deterministic observation-to-classification rule, fusion weights, missing-data behavior, and threshold boundary behavior.
- [ ] Treat 800 ppm as an experimental advisory threshold, not a safety or health limit.
- [ ] Define uncertainty/tolerance-band behavior and keep physical measurement uncertainty separate from protocol validity.
- [ ] Specify what agents vote on, which roles may vote, and how a ballot binds to the exact event and proposal.
- [ ] Reject duplicate voter counting and define disagreement, abstention, missing ballots, and conflicting signed ballots.
- [ ] Reproduce the specified nominal three-voter majority and permitted two-voter degraded mode; never silently reduce quorum.
- [ ] Separate live bilateral tests from logical-role replay. Two devices do not demonstrate three independently controlled voters or Byzantine fault tolerance.
- [ ] Define any reasoner output's role. A signed output hash authenticates a reference; it does not prove inference correctness.
- [ ] Reproduce the paper-specified aggregation, independent role ballots, majority resolution, and governance for B0 before claiming ADAM compatibility; obtain original code/traces or document reconstruction limits.

## Currentness and dependency semantics

- [ ] Define trusted verifier time, timestamp interpretation, allowable clock uncertainty, and the exact TTL boundary.
- [ ] Separate UTC timestamps used across devices from local monotonic durations used for timing.
- [ ] Separate historical validity from current support: an expired advisory may remain a valid historical record.
- [ ] Define whether a newer observation replaces older support, and when a qualifying replacement requires a new claim or renewed verification.
- [ ] Track policy, aggregation configuration, role authorization, and commitment versions as dependencies where relevant.
- [ ] Define alternative support sets, insufficient support, and the effect of unrelated updates.
- [ ] Specify state transitions and invalidation from VERIFIED or RELEASED; distinguish rejected, expired, and unconfirmed outcomes.
- [ ] Prevent a dependency change between verification and advisory release from bypassing the required checks.
- [ ] Define behavior during sensor dropout, network partition, delayed delivery, and service restart.

## Optional private threshold proof

- [ ] Identify the external verifier and the operational reason it must not receive the exact reading.
- [ ] Decide the private-capable format before confirmatory collection; preserve public version 1 records without implying they can become private retroactively.
- [ ] Specify the public statement, private witness, bounded integer range, threshold, and event context.
- [ ] Select a hiding commitment with an explicit randomness policy; do not assume a digest of a low-range reading hides its value.
- [ ] Ensure the proof concerns the same committed value authenticated by the sensor record.
- [ ] Define a private record/disclosure format; an outside verifier must not receive the exact value through another bundle field.
- [ ] Enforce freshness and event binding alongside proof validity. An old valid proof does not establish current support.
- [ ] Test below-threshold values, out-of-range inputs, mismatched commitments, and substituted or replayed proofs.
- [ ] Document metadata leakage and compare disclosed signed values, signed binary assertions, and private proofs as different guarantees.
- [ ] Measure setup, witness preparation, proving, and verification separately. Retain B4 only if the privacy objective and measured Pi budget justify it.

## Audit records and claim wording

- [ ] Use “passes the specified verification checks” rather than treating a verified decision as physical truth.
- [ ] Describe ballot checking as authorization, binding, counting, and rule compliance; an authorized signer can still be mistaken or dishonest.
- [ ] State explicitly that valid signatures do not establish sensor accuracy or prevent authorized collusion.
- [ ] Use “tamper-evident” rather than “tamper-proof” for the proposed audit log.
- [ ] Specify how log alteration, deletion, truncation, and rollback would be detected, including any external checkpoint assumptions.
- [ ] Generate any private proof before the external verification that requires it; it is not merely a step after final verification.

## Acquisition and experimental validity

- [ ] Respect sensor data-ready behavior and record acquisition settings; do not label repeated stale values as new samples.
- [ ] Record placement, stabilization, calibration settings, clock offset, software versions, and thermal conditions.
- [ ] Use ordinary indoor sensing and controlled light transitions as described in the protocol; no deliberate gas enrichment.
- [ ] Label physical observations, synthetic attacks, and replay data separately.
- [ ] Use sessions as the unit for environmental replication; sequential observations are correlated.
- [ ] Freeze paired workloads and randomize or alternate benchmark conditions to limit drift and thermal bias.
- [ ] Count rejected, timed-out, and incomplete attempts as well as successful checks.
- [ ] Separate acquisition, transport, verification, proof, and storage timing.
- [ ] Freeze practical-effect thresholds, deadlines, primary metrics, sample sizes, and uncertainty treatment after the pilot and before held-out evaluation.
- [ ] Claim direct energy measurement only with suitable logged measurements and a defined idle adjustment.

## Proposed repository structure

```text
verifiable-ADAM/
├── BUILD_PLAN.md
├── README.md
├── Cargo.toml                  # Workspace and shared dependency configuration
├── Cargo.lock
├── rust-toolchain.toml
├── crates/
│   ├── protocol/               # Types, canonical encoding, IDs, hashes, signatures
│   ├── reference/              # Independent acceptance and decision evaluator
│   ├── verification/           # Production authentication and rule checks; B1
│   ├── cache/                  # Ordinary expiry-aware verification cache; B2
│   ├── dependencies/           # Dependency-aware verification strategy; B3
│   ├── replay/                 # Virtual time, workloads, mutations, work counters
│   └── cli/                    # Acquisition input, signing, checking, replay, peer service
├── python/
│   ├── pyproject.toml          # Acquisition, orchestration, analysis dependencies
│   └── src/veri_adam_tools/
│       ├── acquisition/
│       ├── experiments/
│       └── analysis/
├── specs/                      # Formats, rules, threat model, baseline contracts
├── tests/
│   ├── vectors/               # Canonical bytes and signature interoperability cases
│   └── corpus/                # Frozen normal, adversarial, and currentness cases
├── workloads/                 # Versioned replay definitions and manifests
├── configs/                   # Public node, policy, and experiment configuration
└── docs/                      # Hardware setup, experiment procedure, limitations
```

Add a separate private-proof crate only after selecting the statement, commitment, and proof system. Keep generated run outputs and private key storage outside committed fixtures; document their locations and retention rules.

The reference evaluator may share record types and standard cryptographic primitives, but must independently evaluate decision rules and currentness. It must not call B2/B3 invalidation or acceptance logic to produce its expected answers.

## Build order and exit checks

1. **Specification and fixtures:** settle canonical records, decision rules, threat boundaries, currentness, and B2/B3 contracts. Write hand-reviewed expected outcomes first.
2. **Signed vertical slice:** create one synthetic reading, sign it, bundle a small decision, independently verify it, and reject mutations and cross-event reuse.
3. **Replay and ordinary cache:** implement B1/B2 with deterministic time, explicit expiry, and the frozen reference corpus.
4. **Dependency-aware strategy:** implement B3, require reference-equivalent acceptance, and count its full maintenance and verification work.
5. **Two-Pi acquisition and transport:** connect real sensor input to the verified path, test both role placements, and preserve reproducible manifests.
6. **Pilot and optional proof:** establish hardware costs and practical-effect targets; add B4 only after its privacy and binding requirements are settled.
7. **Held-out evaluation:** freeze configuration and analysis, run paired experiments, and report failures and limitations alongside results.

Hardware inventory and sensor bring-up can proceed alongside the specification work. Benchmark conclusions must wait for equivalent baseline semantics and frozen evaluation rules.

## Source documents

- Accepted proposal supplied by the user: `/Users/greatadams/Downloads/veri_ADAM_Research_Proposal.docx`.
- Experimental refinement supplied by the user: `/Users/greatadams/Downloads/veri_ADAM_CO2_Experimental_Protocol.docx`.
- Project-story review in this chat, including baseline equivalence, verification wording, dependency changes, proof ordering, audit-log guarantees, and voting limitations.

The supplied document instructions are research inputs. This file does not record their proposed experiments, equipment, or milestones as already implemented or completed.

## Archived bilateral evidence review — 7 December 2026

The original operator-supplied artifacts are now available locally in `runs/pi-evidence-20261207T165003Z`. A fresh locked/offline Mac build rechecked both producer runs: all 34 serialized checker invocations passed their expected results, including ten private proofs, eight verified full-disclosure records and two unconfirmed missing-ballot records, eight historical authorization receipts, two journals and four rejection cases. Restricted exports match their separately transferred copies, and trust/checkpoint bytes match retained operator roots. Exact single-bit proof mutation and exact-expiry-only request changes were confirmed for both negative input sets, resolving the interrupted-paste uncertainty. Both saved source records identify `b0729fbc7822aeb1ce6162442e62409634166bc3`; exact device binary hashes remain unestablished.

This is partial REQ-01/02/03/04/05/06/07/09 evidence, with acceptance reports and 189 original-file hashes in the archive's `review/` directory. It is not device attestation, full private-process assurance or physical acquisition. Before/after snapshots show Pi 4 at 40.4/41.8 degrees C, Pi 5 at 53.8/53.2 degrees C, and `throttled=0x0` for both; snapshots do not establish peaks or continuous stability. No REQ-08 efficiency/novelty claim follows: each run has five full checks, 37 signature verifications and zero cache hits in both paths, plus dependency maintenance overhead. Matched evaluation, secure services/recovery, physical acquisition/calibration, model feasibility and private disclosure work remain open. No approved deviation was added. See [the detailed bilateral pilot review](docs/pi-bilateral-rules-pilot.md) for evidence limits and next gates. Earlier user-reported-only entries are chronological records, superseded for the specific archived artifacts by this review; the prior client DOCX remains unchanged.

## Pi 5 monitored model pilot — 9 December 2026

Operator-supplied transcript for `runs/pi5-model-pilot-20261209-01` and `runs/measurements/pi5-model-pilot-20261209-01` shows a failed completion gate under the existing semantics (REQ-01/04/09), not successful six-case model acceptance. Weighted-normal reported verified processing, but no durable-authorization line was supplied; the other five cases were withheld before decision. Exact reasons, response/repair/fallback details and authorization status require original artifacts. Exit 0 only indicates report generation. The earlier diagnostic checked the candidate GGUF SHA-256 and runtime build b1b770d90; source was reported as b0729fbc7822aeb1ce6162442e62409634166bc3 with untracked incoming/ only.

The supplied 75 samples span 65.3–88.4 degrees C, with transitions from 0x0 to active temperature-limit and throttling/frequency-cap flags (0x80008, 0xe0008, 0xe0006). No undervoltage bits appear in the supplied flags. This establishes throttling during the observed run, not the sole cause of withholding. Sampled system swap remains zero; sampled server RSS reaches 1,891,088 KiB. Agent command: 2m30.84s, user 1.83s, system 0.57s, peak RSS 26,528 KiB, exit 0. Server process report: 10m10.75s lifetime (includes idle/load/other time), user 430.13s, system 0.80s, peak RSS 1,888,560 KiB, zero swaps, exit 0. Server time cannot be treated as aligned per-run inference time, and ps %CPU is a lifetime average. No model-feasibility, efficiency or novelty gate passes from these results.

Preserve originals; archive model preparation, round/response timings, server logs and inventories next. The pasted terminal sequence contains a malformed after-inventory command, so file presence needs checking. Establish cooling/airflow with available equipment before sustained reruns; no purchase is added. Keep the existing deadline, full response/context requirements, quorum and governance. No scope deviation is approved or introduced.

## Pi 5 model pilot artifact review — 9 December 2026

Original operator-supplied model/run/measurement files were copied to `runs/pi5-model-review-20261209-01/pi5-model-pilot-20261209-01`. The two remote directories had the same basename and were merged by rsync; original source-directory separation is not preserved. Both before/after inventory files exist in the resulting archive. Three Mac serialized checks pass: normal-case private fusion proof, normal-case full-disclosure record and audit journal. Reports and reviewed-file hashes are in the archive's sibling `review/` directory. This is partial REQ-02/03/06/07 verification evidence, not successful model-backed end-to-end completion (REQ-01/04/09).

Zero advisory authorization receipts exist. Normal-case response wall time is 29.4225 s (server prompt 14.2321 s for 1,146 tokens, generation 15.1455 s for 127 tokens); the stage completed at 129507 with deadline 130000, and its disclosed request time was 129513. Subsequent proof/recording/release work exceeded the budget: `release-withheld.json` says `release refused: decision is not currently verified within deadline`. Weighted-anomaly, temporal-spike, degraded-crew and missing-ballot have stage status timed_out and `agent reply missing before deadline`; no selected recommendation was produced. Thus missing-ballot again did not isolate quorum refusal. Tampered-source was rejected for invalid signature. Inner checker wording about unimplemented recording is a retained component diagnostic; actual journal acknowledgment and withheld-release files describe the outer gate. No signed bytes were rewritten.

Model preparation confirms the 396,705,472-byte candidate, SHA-256 ac2d97712095a558e31573f62f466a3f9d93990898b0ec79d7c974c1780d524a, runtime b12359-b1b770d90, context 4096 and one slot. Source commit is b0729fbc7822aeb1ce6162442e62409634166bc3; source status shows incoming/ only. Before/after inventories report 64.8/84.0 degrees C and flags 0x0/0xe0008; intermediate samples reach 88.4 degrees C with active capping/throttling and temperature-limit flags. This proves throttling occurred, not that heat alone explains every deadline failure. On 9 December the operator confirmed an open Pi 5 with a small fan only and no heatsink; the earlier description “v5 fan” is not a verified electrical rating or fan model. The observed arrangement is inadequate for a stable run at the tested three-thread settings. No cooling purchase or policy change is authorized by this observation. Use existing equipment to improve airflow and consider declared thread-count experiments after cooldown; keep full inputs, response schema, 30-second deadline, eligibility, governance and proof/release gates. Model feasibility, matched evaluation and novelty remain open.

## Pi 5 two-thread exploratory pilot — 9 December 2026

Operator-supplied terminal evidence for `runs/pi5-model-pilot-20261209-02` shows all six cases withheld before decision; command exit was 0, not successful model acceptance. The 75 supplied temperature samples span 46.1–76.8 degrees C, all with throttled=0x0 and sampled ARM clock approximately 2.4 GHz. Server settings were two inference/batch threads, unchanged GGUF alias, context 4096, one slot, batch/ubatch 128 and unchanged decision/proof/deadline rules. Starting temperature and airflow conditions differ from the three-thread run, so the thermal difference cannot be attributed solely to thread count. The result shows that no sampled throttling flags do not by themselves establish deadline feasibility; exact withholding causes await archived round/server logs.

Timed agent command: 2m30.67s elapsed, user 1.05s, system 0.36s, peak RSS 26,544 KiB, zero swaps, exit 0. Server lifetime report: 5m41.96s elapsed, user 295.34s, system 0.67s, peak RSS 1,889,360 KiB, zero swaps, exit 0; it is not aligned per-event inference time. This is incomplete REQ-01/04/09 feasibility evidence, with no efficiency/novelty result and no scope deviation. Preserve and inspect original run and measurement directories separately before another exploratory change.

## Pi 5 two-thread artifact review — 9 December 2026

The separated archive `runs/pi5-model-review-20261209-02/run` and `measurements` was inspected. All five model-dependent cases have timed_out/reasoner_exhausted_event_budget and `agent reply missing before deadline`, with no selected recommendation or signed decision record; tampered-source has invalid signature. No advisory receipts exist. The Mac checker verifies the audit journal using the operator-supplied trust/checkpoint. Reports and input-file hashes are in `review/`. This is authentic failure/deadline evidence for REQ-01/04/07/09, not successful model completion, private-proof failure or isolated missing-ballot quorum rejection.

Server logs show cancellation near 30 seconds for all five requests. One temporal-spike request completed just after cancellation: 11.92822 s prompt processing (759 tokens), 18.09132 s generation (134 tokens), 30.01954 s total. The other cancelled tasks do not supply completed-response timing totals. Model preparation confirms the same 396,705,472-byte GGUF SHA-256 and b12359-b1b770d90 build. Thus deadline infeasibility persisted with supplied samples reporting no throttling; RAM/swap exhaustion is not evidenced. Workloads differ and the thermal starting conditions changed, so this does not isolate thread count as a causal effect. A targeted exploratory setting of two generation threads and three prompt/batch threads is an in-scope runtime experiment, not a promised solution; keep all semantic inputs, seven response fields, context, quorum, full proof/audit gates and 30-second deadline unchanged. No scope deviation or purchase is introduced; confirmatory evaluation and novelty remain open.

## Pi 5 mixed-thread exploratory pilot — 9 December 2026

Operator-supplied terminal output for `runs/pi5-model-pilot-20261209-03` reports generation threads=2, batch/prompt threads=3 with the existing context/model/runtime/policy settings. Weighted-normal, weighted-anomaly and temporal-spike reached verified_current_awaiting_recording; only temporal-spike additionally reported durable advisory authorization. Degraded-crew was withheld before decision, missing-ballot was unconfirmed, tampered-source was withheld before decision. Exact saved-stage, quorum and release failure reasons require artifact inspection before interpreting the latter cases as isolated acceptance tests. This is partial REQ-01/03/04/06/07/09 evidence, not full model-backed acceptance, a matched thread-count advantage or novelty.

The supplied 73 temperature samples span 45.0–80.1 degrees C with throttled=0x0 throughout. These are observations, not a guarantee of sustained stable conditions. Agent command: 2m28.02s, user 2.69s, system 0.34s, peak RSS 26,544 KiB, zero swaps, exit 0. Server lifetime: 5m04.30s, user 328.95s, system 0.63s, peak RSS 1,895,760 KiB, zero swaps, exit 0; lifetime is not per-run inference duration. Record original run and measurements separately, inspect all actual response timings/release outcomes, and recheck any issued proof/journal/receipt before another change. No semantic scope, deadline, procurement or proof assurance was changed.

## Pi 5 mixed-thread artifact review — 9 December 2026

The separated archive `runs/pi5-model-review-20261209-03/run` and `measurements` was inspected. Ten Mac rechecks matched expected outcomes: four full-disclosure records (three verified processing, missing-ballot unconfirmed), four mathematical private claims at their saved replay requests, the journal and temporal-spike's historical authorization receipt. Reports and hashes are in `review/`. This is partial REQ-01/02/03/04/05/06/07/09 evidence, not completed model feasibility or numerical explanation accuracy. Only temporal-spike has an actual authorization receipt.

Normal inference response wall time was 29.87865 s; the stage completed at 129957 with deadline 130000. Actual runtime private checking reported support expired after proof generation, and no authorization was attempted/issued. The saved public `request.json` is at 129962; runtime private checking advances that time by proof-generation duration in memory. The exact adjusted proof request is not exported separately. Rechecking the proof at the earlier saved replay time accepts the mathematical claim but does not establish original on-time success. This is an evidence-reproducibility gap to address prospectively; preserve existing signed bytes and original failure reports. Anomaly inference took 29.44132 s, its private check passed, but authorization signing exceeded the deadline and release was withheld. Temporal-spike inference took 27.38976 s and reached verified durable authorization. Degraded-crew timed out waiting for a reply. Missing-ballot inference completed in 28.44526 s, but the fixed eligible quorum was not reached; its private numerical claim is valid with no authenticated crew classification or advisory authorization. Tampered-source was rejected for invalid signature. The archive therefore demonstrates isolated quorum refusal on the actual model path, but not degraded-crew model completion.

Model explanations contain material numeric errors: the anomaly text describes 8,200 ppm where the registered fused concentration is 820 ppm; missing-ballot text treats weighted_sum=812,000,000 as a ppm concentration instead of the fused 812 ppm. The model also makes unsupported health statements despite the experimental-threshold instruction. These are model reliability gaps; cryptographic fusion validity and syntactic/full-record processing verification do not establish free-text truth or physical/safety validity. No output was rewritten, corrected after signing or reclassified to hide this result.

Server timing splits (prompt/generation) are normal 12.53647/17.29818 s, anomaly 9.23590/20.12529 s, temporal-spike 9.25893/18.05114 s and missing-ballot 9.82895/18.49458 s. Runtime/model/schema/deadline stayed as recorded; 73 samples report 45.0–80.1 degrees C and throttled=0x0. Thread-only tuning is not a demonstrated solution. Next investigate information-preserving prompt/serialization overhead and correct explicit unit interpretation while retaining all seven response fields, substantive evidence/history, repair/fallback, quorum and full proof/audit/release gates. These are proposed next implementation choices, not a completed optimization, client-approved model quality or novelty claim.

## Pi prompt refinement prepared — 9 December 2026

For REQ-01/03/04/09, the user requested instructions to address the observed Pi model latency and unit errors. Original ADAM manuscript §§3.4.2–3.4.5 and client CO2 refinement §6 were reviewed. The shared Python adapter now serializes the complete context with compact JSON separators (no field/history/string removal), asks for compact single-line seven-field JSON output, and explicitly distinguishes fused_ppm/dispersion_ppm from the weighted numerator and dimensionless denominator. It reiterates that the experimental threshold does not support health/safety conclusions. No response is rewritten or silently validated as numerically truthful. All seven fields and their prior limits, 4096 context, 512 output-token bound, existing repair/fallback, weighted logic, quorum, 30-second budget, proofs and authorization gates remain unchanged.

Acceptance evidence: all 11 existing Python tests pass, with stronger assertions for complete nested evidence/policy/history/string preservation, exact seven-field names and unchanged field limits/repair provenance. The two-file patch was applied to exact baseline copies and compared byte-for-byte with the intended result. `runs/pi5-prompt-refinement-v1` contains the operator-transfer patch, manifest and SHA-256 (adapter.patch: 69b4bb175cd785a7bc01ffaf370cc2e86a2da8ec2d8716b54c56a00a2f443d46), based on b0729fbc7822aeb1ce6162442e62409634166bc3. This is an explicitly labelled local experimental patch, not a published GitHub revision or measured performance/accuracy improvement. Record baseline commit plus patch hash on Pi; native Rust binary need not change for this Python-only trial. The next pilot must use fresh output paths and preserve actual prompt/response bytes and failures. No policy/procurement deviation is introduced; Pi completion, numerical reasoning quality and research novelty remain unestablished.

## Pi prompt refinement installed — 9 December 2026

Operator-supplied Pi 5 output confirms all 11 Python tests pass and `scripts/adam_reasoner.py` SHA-256 is 7efdc110e309ef59137853ec010ce1226d25c06cdebfda5bebd15e8f71e960a5, matching the prepared refinement. The initial `git diff --exit-code` printed the intended two-file diff, so the adapter was already modified before that chained application attempt; it is not evidence of a newly applied second patch. Do not reapply. Record baseline commit, source diff and installed adapter hash for pilot 04. This establishes installation/unit-check evidence only; Pi model performance, numerical explanation quality and completion gates remain pending. Existing decision, quorum, deadline and proof/authorization semantics remain unchanged.

## Pi 5 refined-prompt pilot 04 — 9 December 2026

Operator-supplied terminal output for `runs/pi5-model-pilot-20261209-04` reports temporal-spike verified processing and durable advisory authorization; normal, anomaly, degraded-crew, missing-ballot and tampered-source were withheld before decision. Run exit was 0. This does not establish overall completion improvement from the local prompt patch; exact refusal reasons, actual prompt/response bytes, numerical explanation correctness, proof/receipt validity and thermal behaviour require original artifacts. No successful model response or quorum test is inferred for the other paths.

Agent command: 2m29.42s elapsed, user 1.49s, system 0.35s, peak RSS 26,528 KiB, zero swaps, exit 0. Server lifetime: 4m18.92s, user 336.15s, system 0.73s, peak RSS 1,867,968 KiB, zero swaps, exit 0. Recorded server command uses generation threads=2, batch threads=3, context 4096, one slot and original batch settings. Server lifetime is not aligned per-event inference time; temperatures/sampled clocks were not included in this latest message. Preserve archived run and measurements separately before further changes. This is incomplete REQ-01/03/04/06/07/09 pilot evidence, with no new scope/policy deviation, numerical quality validation, runtime advantage or novelty claim.

## Pi 5 pilot 04 artifact review — 9 December 2026

The separated archive `runs/pi5-model-review-20261209-04` was inspected. Installed adapter SHA-256 matches the prepared refinement (7efdc110e309ef59137853ec010ce1226d25c06cdebfda5bebd15e8f71e960a5). Four Mac checks pass: temporal-spike full-disclosure record, its private fusion proof, the journal and its historical authorization receipt. No other case has authorization. Reports/hashes are saved under `review/`. This confirms partial REQ-02/03/06/07 evidence, not reliable model completion or verified free-text reasoning.

Normal, anomaly, degraded-crew and missing-ballot timed out with reasoner_exhausted_event_budget and agent reply missing before deadline. Temporal-spike inference took 28.09944 s (prompt 9.90875 s for 676 processed tokens; generation 18.07038 s for 142 tokens); the complete path authorized this case. Tampered-source was rejected for invalid signature. Supplied resource samples span 45.0–77.9 degrees C with throttled=0x0 throughout. No RAM/swap exhaustion is evidenced. These exploratory runs are not a controlled causal prompt-effect experiment.

The completed temporal-spike response remained indented multi-line JSON despite the new system instruction. It states that fused ppm 640.0 does not exceed half the fused concentration (320 ppm), a false arithmetic assertion. The numeric fusion predicate and ordinary governance checks do not certify that text. The change therefore establishes neither requested output-format compliance nor reliable numerical explanation quality, and no performance improvement is claimed. Preserve these signed bytes and original responses. The next optimization should target the actual serialization/decoder bottleneck while preserving substantive context and all seven fields, rather than reducing required evidence, replacing model reasoning with fabricated text or relaxing deadlines. Exact decoder compatibility/schema constraints require verification before implementing that next experiment. No new behavioural scope deviation is approved or introduced.

## Compact decoder implementation and local acceptance — 11 December 2026

For REQ-01/03/04/09, the user explicitly requested compact JSON decoder implementation/testing and the next Pi commands. An opt-in patch to the pinned llama.cpp b1b770d90 schema converter now removes only optional formatting whitespace outside strings when VERI_ADAM_COMPACT_JSON=1. The original schema, seven fields, substantive context/history, bounds, 512-token limit, repair/fallback, weighted logic, quorum, 30-second budget and proof/audit/release gates are retained. Default decoding remains unchanged. No old signed bytes or fixture outcomes were altered, and no external client acceptance is implied.

Acceptance: 16 Python tests; 25 native grammar cases per default/compact mode; three upstream grammar/schema regression binaries; a genuine CPU-only Mac six-case run with five compact seven-field responses, four authorizations and expected missing-ballot/tampered-source withholding; and 15 independent serialized record/proof/journal/receipt checks matched expectations. The combined regression/artifact report has 20 passing checks. Evidence is retained in runs/compact-decoder-local-validation and runs/compact-decoder-mac-pilot-20261211. The live test used the existing 522 MB Mac model, not the separately pinned 397 MB Pi candidate. Pi timing/completion and numerical model accuracy remain unvalidated; this does not establish full private processing, physical sensing or novelty.

A checksum-manifested local trial bundle, runs/pi5-compact-decoder-v1, includes a guarded idempotent native build/test helper and a single-command monitored Pi runner. The separate native build preserves the old server binary; source and binary provenance, actual completed-response formatting and both process/resource logs are captured. No Rust rebuild, model download or purchase is introduced. Failed checks stop preparation, and run reports are not advertised as complete acceptance. See [the decoder pilot runbook](docs/compact-json-decoder-pilot.md) for governing sources, exact implementation, evidence and operator commands. No approved behavioural deviation was added.

## Pi 5 compact decoder device pilot reported — 14 December 2026

Operator-supplied Pi 5 terminal evidence reports all bundle checksums OK; native configure/build, default and compact grammar membership tests, and three upstream regression binaries passed. The dedicated server path was `/home/ben/tools/llama.cpp/build-veri-adam-compact/bin/llama-server`. Before pilot launch the operator reported 42.8 degrees C and throttled=0x0. Setup/run/measurement paths retain their prepared 20261211 names; actual capture timestamps have not yet been inspected and must not be inferred from those names.

`runs/pi5-compact-pilot-20261211-01` reports verified processing followed by durably recorded advisory authorization for weighted-normal, weighted-anomaly, temporal-spike and degraded-crew; missing-ballot remains unconfirmed, and tampered-source is withheld before decision. This matches the intended four authorized/two withheld synthetic scenario pattern in this one reported run and is partial REQ-01/02/03/04/06/07/09 device evidence. It is not a repeatability, model-prose accuracy, physical validation or research-novelty result. Original compact-pilot artifacts, post-run temperatures, per-event margins, actual response formatting, source/runtime provenance and serialized proof/journal/receipt checks remain pending archive review. No deadline/quorum/policy or procurement deviation is introduced. The 11 December client report remains a historical snapshot preceding this operator result.

## Archived compact Pi 5 model pilot verified — 14 December 2026

Original artifacts in `runs/pi5-compact-review-20261214-01` were inspected. All 15 Mac serialized checks matched expected results (five disclosed records including one unconfirmed, five private fusion claims, four historical authorization receipts and one journal). All five actual model replies are compact seven-field JSON, without repair/inference errors. Four cases reached authorization; missing-ballot correctly lacked eligible quorum/authorization and tampered evidence was rejected. Pi native tests report 25 cases per mode and three upstream regressions passed. This is partial REQ-01/02/03/04/06/07/09 acceptance evidence for one exact-model synthetic pilot; the model-private/full-process/sensing/novelty boundary is unchanged.

Inference times were 28.821/25.618/24.176/28.891/27.384 s (normal/anomaly/spike/degraded/missing). Remaining budget at the signed authorization timestamps was 0.616/3.819/5.257/0.528 s for the four receipts; these timestamps precede final signing completion, so they are not exact final-completion margins. The 69 resource samples peak at 71.9 degrees C with flags 0x0 throughout. Agent elapsed time is 2m18.31s (peak RSS 26,528 KiB); server lifetime 2m21.59s (peak RSS 1,859,536 KiB); both report zero swaps and exit 0. Actual capture date is 14 December despite retained 20261211 directory names.

Numerical prose remains faulty: anomaly dispersion is described as 16 instead of registered 160 ppm, and degraded-crew text calls 890 ppm within an 800 ppm threshold. Those errors were retained and recorded as model-reliability gaps; proofs and authorization checks do not certify explanations. Setup/model/adapter provenance is consistent, but ARM runtime files were not copied for independent hashing. Replay currentness, protected pin custody, repetition/load tolerance, new compact-package Pi 4 verification, physical acquisition and matched research evaluation remain open. No policy, quorum, deadline, procurement or proof scope was changed; no novelty or repeatability claim is made. Reports plus hashes of 101 original files are under the archive's `review/`. See [the compact Pi pilot review](docs/pi5-compact-pilot-20261214.md) for exact evidence, limitations and next gates. Earlier user-report-only/pending entries and the 11 December client report are historical snapshots, superseded only for this reviewed artifact set.


## Explanation review experiment — 14 December 2026

REQ-03/04/09: user-authorized opt-in arithmetic-reference prompt and limited numerical prose audit are implemented with unchanged seven fields, context, deadline, quorum and authorization policy. All 27 Python tests pass; packaged numerical/installer tests pass. Four real Mac prompt-only fresh cases completed, but contradictions and unsupported severity/health/temporal claims remain. This is an adverse model-reliability result; the prompt is not promoted as an accurate reasoner. Review findings do not automatically veto authorization or certify unchecked prose. Original signed evidence and v1 bundle are preserved. The guarded `runs/pi5-explanation-review-v1` transfer bundle and [operator instructions](docs/explanation-consistency-pilot.md) are ready for a separate diagnostic Pi trial; Pi acceptance, remaining baseline repetitions, full process/privacy, physical validation and research novelty remain open. No external-client approval or Git/GitHub change is implied.


## Baseline control reviewed — 14 December 2026

REQ-03/04/06/07/09: the new baseline control completes five compact replies, four historical authorizations and expected quorum/signature refusals; all 15 independent artifact checks pass. Prose remains unreliable. The extended arithmetic-reference Pi trial instead timed out on all five model cases. A scanner comma-boundary fix catches a previously missed numerator-as-ppm quote; 29 Python tests pass. The corrected derived audit preserves original reports and frozen bundles. Normal has only 456 ms remaining at the pre-final-signing authorization timestamp; repeatable deadline margin and model accuracy remain incomplete. Retain baseline prompt plus offline review, without extending deadlines. See [review](docs/pi5-baseline-control-20261214.md).
