# Verifiable ADAM build plan and open concerns

**MANDATORY SPECIFICATION CHECK:** Follow [AGENTS.md](AGENTS.md) and [the requirements traceability register](specs/requirements-traceability.md) before implementation, simulation or demo work. Existing code and passing fixtures do not authorize different requirements. On an unapproved deviation, give a **SPEC DRIFT WARNING** identifying the source, mismatch, impact and required resolution before changing the affected behaviour.

**Known drift:** the current equal-weight, boolean-only decision path and its requirement that crew classification equal the fused threshold are provisional implementation choices, not instructions in the client refinement. They are not the compliant ADAM pipeline. Preserve their signed records as legacy evidence while implementing the agreed weighted, role-specific, governance-checked pipeline. The register records current user-approved proof and procurement scope.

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
