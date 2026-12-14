# Connected weighted agents, private claim and durable authorization

This delivery implements local integration for REQ-01–07. The user explicitly deferred UI changes; no viewer, browser asset or legacy signed fixture is modified. This is a workstation development pipeline with synthetic evidence, not Pi deployment, industrial actuation, exact historical ADAM reproduction or evidence of research novelty.

## Run and inspect

```sh
cargo run --locked --offline -- adam-agent-run runs/NEW rules
cargo run --locked --offline -- adam-agent-run runs/OTHER ollama
# Historical semantic retrieval additionally requires the local service below:
cargo run --locked --offline -- adam-agent-run runs/HISTORY ollama-history
```

The six cases are weighted normal, weighted anomaly, temporal spike, degraded crew, missing Decision ballot and tampered source. Each exports a complete round, actual actor messages, source evidence, stage output, signed record, authorized disclosure, independent B1/B2/B3 results, a private proof/report where possible, a recording acknowledgment and either an advisory authorization or a withholding result. Invalid source evidence remains inspectable even when no decision is produced. These are recorded local computations, not an animation.

Use `private-export/` for the restricted auditor package. It contains signed commitment headers, ballots/proposals, the actual proof, public request/trust inputs, signed authorization receipts when issued, and public audit entries/checkpoints. It excludes raw readings/openings, full round/stage files, private model text and semantic history. Everything outside that folder, including `agent-run.json`, `round.json` and `authorized-disclosure.json`, is authorized-internal material. Public metadata/classification/confidence/action still reveal information; no claim of complete metadata privacy is made.

```sh
cargo run --locked --offline -- adam-private-check \
  runs/OTHER/private-export/weighted-normal/record.json \
  runs/OTHER/private-export/weighted-normal/private-proof.json \
  runs/OTHER/private-export/trust.json \
  runs/OTHER/private-export/weighted-normal/request.json
cargo run --locked --offline -- adam-audit-check \
  runs/OTHER/audit runs/OTHER/trust.json runs/OTHER/latest-checkpoint.json
```

Saved requests use a synthetic epoch and trusted replay time. A production verifier must provide its own fresh challenge, time and authenticated heads; these saved files do not establish that a room is currently above a threshold.

## Smaller on-device model selection — 1 December 2026

For REQ-01/03/04/09, the user requested the smaller Qwen3 model for Pi 5, reporting that the Pi rules run completed. This is user-reported execution, not independently inspected device acceptance evidence. `adam-agent-run NEW_DIRECTORY ollama|ollama-history [MODEL]` now defaults to `qwen3:0.6b`; an explicit `qwen3:1.7b` preserves the earlier model choice for comparison. `rules` rejects a model argument. Earlier commands and signed fixtures are unchanged. The user's authorization covers this model change; no external client's acceptance of model quality is inferred.

Selection is validated before output creation. `run-config.json` retains the requested mode/model even when preparation fails, `model-preparation.json` retains the installed digest, and signed authorized-internal reasoner metadata retains actual requests/responses. Preparation refuses missing models without downloading or substituting another. The complete seven-field response, weighted/temporal logic, quorum, repair/fallback, 30-second event budget, proof statement and audit/authorization gates are unchanged. Existing unthinking mode (`think: false`) and bounded 4096-token context are retained. `ollama` still excludes semantic history; `ollama-history` requires the existing authenticated store.

The [README Pi-local model procedure](../README.md#optional-ollama-comparison-on-pi-5) uses the actual Pi Ollama service rather than a port-11434 Mac tunnel. Model and context RAM, valid response/repair/fallback rates, complete event latency and thermal/power flags must be measured on the Pi before feasibility claims. A development Mac run checks integration only. Persistent device identity, remote agents, physical sensor/dataset ingestion, full private-process assurance and confirmatory research evaluation remain open. No policy deviation is introduced.


Acceptance evidence for this model-selection milestone: 13 CLI tests pass (two selection unit tests and eleven command tests), formatting and Clippy pass. The real `runs/weighted-agents-qwen06-mac-pilot` synthetic Mac run uses digest `7df6b6e09427a769808717c0a93cadc4ae99ed4eb8bf5ca557c90846becea435`: five actual seven-field responses with no repair/fallback, four durable authorizations, missing-ballot withheld, tampered evidence stopped before inference. Separate CLI checks of serialized records/proofs and the audit journal pass. `integration-validation.json` retains this evidence. `runs/weighted-agents-missing-model-pilot` records a deliberate unavailable model and stops at preparation with exit 2, without generated decisions or substitution. This checks integration, not model accuracy, Pi performance or small-model semantic-history integration; those remain open. No unapproved behavioural deviation was introduced.

## Pi-first llama.cpp backend — 2 December 2026

For REQ-01/03/04/09, the user selected a lighter direct runtime for Pi 5 rather than requiring Ollama. `adam-agent-run ... llama [MODEL_ALIAS]` and `llama-history [MODEL_ALIAS]` now use the shared weighted ADAM prompt/seven-field schema through a standard-library loopback adapter to one `llama-server` on port 8081. Ollama modes remain explicit comparisons; legacy commands/fixtures are preserved. `LocalModelReasoner` is the generic process wrapper, with its old `OllamaReasoner` name retained as a compatibility alias.

The adapter checks the expected local GGUF path and loaded alias, records the GGUF SHA-256/size and server build/settings before observations, optionally enforces `VERI_ADAM_MODEL_SHA256`, and checks alias/path before inference. This is honest-local-runtime provenance, not model attestation. The endpoint is fixed to loopback with redirects/proxies refused; bounded HTTP responses, strict completed-response checks, disabled thinking and schema-constrained output are used. Required semantic retrieval and recording acknowledgments apply in `llama-history`; context overflow, timeout, wrong model and truncated replies remain failures governed by the existing repair/fallback/deadline rules. No weights, role/quorum rules, proof statement, deadline or governance check is relaxed.

Acceptance: 30 Rust tests (CLI plus decision rules) and 11 Python tests (including history authentication and llama transport/shared-schema boundary) pass; formatting and Clippy pass. A real CPU-only Mac run in `runs/weighted-agents-llama-cpu-mac-pilot` uses llama.cpp `b12359-b1b770d90`, three threads, one slot, context 4096 and the **existing 522,640,096-byte model file**, SHA-256 `7f4030143c1c477224c5434f8272c662a8b042079a0a584f0a27a1684fe2e1fa`. Five actual responses needed no repair/fallback; four authorizations succeeded, missing ballot remained unconfirmed and tampered source stopped before inference. Separate serialized record/proof and audit checks pass; `integration-validation.json` retains outcomes. These are ignored local artifacts, not GitHub-distributed data.

The README now prefers a Pi-local CPU-only process with three threads, one slot, 4096 context, batch/ubatch 128 and no context shifting/UI/GPU. It supplies pinned-build instructions and checksum-verified download instructions for a **different 397 MB Unsloth Q4_K_M candidate**, SHA-256 `ac2d97712095a558e31573f62f466a3f9d93990898b0ec79d7c974c1780d524a`. That candidate file is not covered by the existing-file live test. Its separate download was too slow to finish during this implementation; do not claim exact-artifact acceptance. The candidate's output quality, Pi timing/memory/thermals, full history execution and a matched runtime comparison remain open. Lower overhead is the design goal, not a measured advantage. Existing persistent-device/transport/acquisition/recovery and research-evaluation gaps remain. User authorization covers the runtime choice; no external client acceptance or unapproved policy deviation is asserted.

## Actual role execution

`agents::weighted::Runtime` moves every source/voter key into a persistent named worker with a message inbox. The coordinator retains only its own key. Distinct local keys do not mean independent devices or Byzantine tolerance.

1. Source workers commit and sign observations **before** inference. All receiving actors check signatures, opening/context/calibration linkage, ordinal coverage and freshness. Invalid evidence stops before the model or voting.
2. The Sensor worker calculates its threshold/temporal assessment; the Aggregator worker calculates registered weighted fusion. Previous triggering-source observations are exported as explicit authenticated historical support, rather than trusting an invisible producer baseline. Bounded six-reading history remains local session state, not restart-safe acquisition provenance.
3. The Decision worker owns the reasoner and handles initial inference and any permitted repair. It retains the actual raw responses/errors/metadata. Its ballot refuses a changed recommendation or inference transcript. The existing decision component orchestrates the same paper-derived rule functions and event budget; it does not acquire voter secrets.
4. Each worker signs its own assessment class bound to the exact proposal. Explicit message loss preserves the formed eligible set and quorum. Conflicting proposals for the same context are refused within the worker session. A timed-out reply cannot authorize an advisory, and an unresponsive reasoner cannot block the coordinator indefinitely.
5. The independent checker recomputes the full disclosed decision path. B2 and B3 check the same actual record and must agree with B1. Legitimate crew disagreement with fusion remains allowed. The sources are the client refinement §6–10 and original ADAM §3.2.3–3.5, with the policy choices already recorded in `adam-decision-stage.md`.

New agent runs use fresh OS-random event nonces and ephemeral OS-random keys. Existing protocol-v1 and earlier v2 signed bytes remain verifiable. The new `weighted-fusion-two-committed-co2/v1` statement identifier is accepted alongside the earlier reserved identifier by the public-disclosure checker; the private checker requires the implemented identifier. Ballots bind the chosen identifier before proof generation, so attaching a proof does not rewrite a signed proposal.

## Real weighted private predicate

This is a genuine Bulletproofs range proof using the pinned library, not a hidden UI value or signed binary assertion. It proves **both** hidden fusion readings in 0..40000 ppm and the weighted classification against the policy threshold, bound to their signed Ristretto Pedersen commitments and the exact proposal ID. See the [library API](https://docs.rs/bulletproofs/latest/bulletproofs/struct.RangeProof.html).

For positive registered integer weights `wA,wB`, define `N=wA*mA+wB*mB`, `W=wA+wB`, and `U=40000*W`. For ANOMALY, `D=N-threshold*W`; for NORMAL, `D=threshold*W-1-N`. The proof covers:

```text
mA, 40000-mA, mB, 40000-mB, D, U-D, 0, 0
```

All eight are proved nonnegative 64-bit integers. Their commitments are independently derived from the authenticated input commitments and public weights/threshold; the proof cannot substitute its own commitments. Two fixed zero entries pad aggregation to eight. With `W<=1,000,000`, numerical bounds stay far below scalar modulus and u64 capacity. The transcript binds the full proposal ID, which binds event/session/location/nonce, support IDs, policy/calibration/registry, classifications and action. Generator initialization is cached; timing on the Pis is not measured.

The fixed development readings are public in the fixture definitions and can therefore be inferred from scenario names/source code. These scenarios validate proof binding and export filtering, not secrecy of already published synthetic values. Physical privacy evaluation requires unpublished inputs and a metadata/disclosure audit.

The private checker also authenticates ballots and independently counts their fixed eligible quorum. Its result explicitly says `private_fusion_verified`, while **`full_decision_processing_verified=false`**: it does not privately prove the Sensor's temporal rule, Qwen execution, hidden recommendation text or every numerical governance check. It does not force crew classification to equal fusion. Internal full-disclosure verification and durable recording are still required for advisory authorization. This proof is the selected private-claim pilot integrated with actual decisions; it is not a claim that the entire ADAM process has been proved in zero knowledge.

Tests include both threshold sides, equality, 0/40000 bounds, false predicates, wrong openings, malformed/corrupted proofs, event/commitment substitution, weight changes, expiry/replacement and revocation. No physical sensor accuracy follows from a valid proof.

## Dependencies and competent ordinary reuse

`records::reuse` adds bounded v2 B2 and B3 paths alongside the preserved legacy libraries. Every query hashes all candidate content, signatures, disclosure, configuration and context before reuse. Even on a hit, B2 checks time and the exact supporting source heads. B3 uses that same ordinary cache and adds source-to-claim links and explicit invalidations. Authenticated source updates, expiration and policy/calibration/registry/role configuration changes invalidate affected registered claims; unrelated source updates preserve them.

Runtime applies source-head updates only after validating source signatures/openings in its serial local input path. This is not authenticated remote checkpoint distribution. Observations remain event-bound; no unsupported cross-event observation reuse is introduced. Current and historical checks remain distinct.

The bounded expiry scan, configuration hashing, full snapshot scan, reverse-link maintenance, full checks, successful signatures and cache hits are counted. These development counters are not total CPU/energy measurements or signature-attempt microbenchmarks. B2/B3 equivalence tests cover unrelated/changed heads, exact expiry, configuration changes and tampered cached inputs. No B3 efficiency advantage is asserted. Alternative support, incremental fusion, secure remote heads and restart-safe dependency restoration remain open.

## Durable recording and advisory authorization

`records::audit::Journal` holds an exclusive OS file lock, appends individually Ed25519-signed, sequenced hash-linked entries, fsyncs the log, atomically replaces a signed checkpoint, then fsyncs its directory. Storage errors poison the writer until restart/recovery. The APIs use the [standard filesystem locking and synchronization operations](https://doc.rust-lang.org/std/fs/struct.File.html).

The runner records valid, withheld and rejected attempts and dependency invalidations. Before returning an authorization, the release gate independently rechecks current evidence/quorum/policy and deadline, persists a release reservation, obtains its durable checkpoint acknowledgment, then checks freshness/deadline again. The signed receipt binds the exact advisory/proposal, reservation and checkpoint. The receipt is an authorization artifact; no physical device is actuated. Signed pre-recording stage reports retain their original false release/proof flags; later evidence is carried separately, rather than changing signed history.

Reservations are keyed by session/event and reloaded on reopen. Duplicate authorization is refused even after a restart. A crash after reservation can lose delivery, but cannot safely cause automatic reauthorization: this provides **at-most-once authorization, not exactly-once delivery**. A late acknowledgment consumes the reservation and withholds the advisory. `Journal::recover` explicitly re-checks signatures and the complete chain before acknowledging a complete uncheckpointed crash tail; it does not release recovered reservations. Incomplete/corrupt tails fail closed.

Independent audit checks detect signature corruption, sequence/link changes and truncation. Detecting rollback of the **whole log plus an older valid checkpoint** requires an independently retained latest checkpoint. The exported pin illustrates that interface; a pin stored only alongside an attacker-controlled log does not provide independent rollback protection. Signer compromise, protected device storage, long-term registry/key transitions and remote anchoring require separate deployment work. Blockchain remains optional and absent.

An advisory's historical authorization does not make it current forever. Runtime invalidations and current verification determine continued support; authorization files are historical receipts.

## Historical semantic retrieval

`infra/history.compose.yml` provisions an isolated localhost-only Weaviate 1.30.2 and `text2vec-transformers` all-MiniLM-L6-v2 service, matching the manuscript's reference-rerun stack. It uses a separate `VerifiableAdamEventTrace` collection and persistent Docker volume. [Official setup documentation](https://docs.weaviate.io/weaviate/model-providers/transformers/embeddings) lists this model image. No production/other-project collection is modified.

```sh
docker compose -f infra/history.compose.yml up -d
python3 scripts/history_store.py init
cargo run --locked --offline -- adam-agent-run runs/NEW-HISTORY ollama-history
```

Historical entries now carry their complete signed decision/disclosure evidence and a signed durable-resolution checkpoint. A separate Rust verifier pins the registry to the receiving actor, rechecks evidence/quorum/policy and rejects resolution at or after the current event. Returned database summaries must exactly match that verified evidence. Full historical envelopes stay out of model text/response metadata to prevent recursive trace duplication; authenticated proposal references and summaries are retained. The first unverified-history run is preserved as diagnostic only. The verifier uses the active Rust CLI executable, supplied to the local Python adapter at launch; it does not trust a boolean verification claim from the database. Authorized run files retain the original records, disclosures, log entries and checkpoints needed to reproduce these historical checks.

The adapter constructs a semantic `nearText` query from fused concentration, retrieves up to five resolved events, and rejects current/future records. Resolution time must precede the event start. Synthetic/replay/physical modes and experiment scopes remain separate; local development scope follows the ephemeral registry to avoid cross-run data leakage. Full historical numerical/recommendation provenance is supplied in the authorized model context and retained in signed response metadata. In `ollama-history` mode, the enabled history store must acknowledge accepted-event recording before advisory authorization; a missing acknowledgment withholds it. Retrieval failure is an explicit failed reasoner attempt and may invoke the already specified degraded fallback within budget, never a fake successful empty retrieval.

The query/filter/authentication boundary has unit tests. Live validation on 26 November 2026 succeeded in `runs/weighted-agents-qwen-authenticated-history`: actual Qwen requests received 0, 1, 2, 3 and 4 authenticated prior events, with no repair/fallback. Four decisions obtained both store acknowledgments and durable authorization; the missing-vote and tampered-source cases stayed withheld. `scripts/check_history_store_failure.py` separately exercised real Qwen/retrieval with only history writes returning HTTP 503: all four otherwise valid decisions were withheld from authorization. The isolated failure proxy was stopped after the test; the normal localhost retrieval service remains running. `ollama` without the suffix is explicitly **without semantic retrieval**, even when the rest of the pipeline succeeds. It must not be presented as complete historical ADAM compatibility. Query text/schema and Qwen remain declared CO2 reconstruction choices, not recovered historical code.

## Acceptance evidence, 26 November 2026

- `runs/weighted-agents-qwen-authenticated-history/integration-validation.json`: real Qwen history progression 0–4; independently checked weighted private claims and durable authorizations; private export field audit.
- `runs/weighted-agents-required-store-failure-durable/required-store-failure-test.json`: four otherwise valid Qwen decisions, zero authorizations when the enabled semantic store refuses writes, with every recording failure in the durable signed journal.
- The original `runs/weighted-agents-qwen-history/` is explicitly diagnostic because it preceded historical authentication; original signed records are preserved.
- Rust tests, Python history-boundary tests and workspace lint/format checks cover the implementation. These are software-development results, not physical trials, confirmatory statistics or a B3 advantage.

## Remaining milestones

- Extend the validated local retrieval setup to persistent device identities and authenticated peer services, with explicitly chosen experiment scopes and protected historical trust-version retention.
- Provision persistent device keys, fresh peer challenges, acquisition sequence/replay state and trusted configuration/head transport. Clean journal reopen is not a complete distributed restart protocol.
- Access both Pis, install/validate the pinned Rust environment, add actual SCD40/BH1750 acquisition and clearly labelled replay channels, and validate clocks/power/thermal conditions. `.local` names did not resolve during this delivery; SSH IP addresses were requested. No hardware has been changed.
- Establish appropriate physical calibration and collect the approved pilot; preregister/freeze held-out workload and evaluation choices. Run matched B0/B1/B2/B3/private disclosure comparisons at equal stated assurance, including adverse cases and full costs. Novelty, speedup, physical accuracy and Pi proof feasibility remain unproven.
- UI changes remain deferred at the user's request. The legacy browser demo is not the connected pipeline described here.

## Pi prompt refinement prepared — 9 December 2026

For REQ-01/03/04/09, the user requested instructions to address the observed Pi model latency and unit errors. Original ADAM manuscript §§3.4.2–3.4.5 and client CO2 refinement §6 were reviewed. The shared Python adapter now serializes the complete context with compact JSON separators (no field/history/string removal), asks for compact single-line seven-field JSON output, and explicitly distinguishes fused_ppm/dispersion_ppm from the weighted numerator and dimensionless denominator. It reiterates that the experimental threshold does not support health/safety conclusions. No response is rewritten or silently validated as numerically truthful. All seven fields and their prior limits, 4096 context, 512 output-token bound, existing repair/fallback, weighted logic, quorum, 30-second budget, proofs and authorization gates remain unchanged.

Acceptance evidence: all 11 existing Python tests pass, with stronger assertions for complete nested evidence/policy/history/string preservation, exact seven-field names and unchanged field limits/repair provenance. The two-file patch was applied to exact baseline copies and compared byte-for-byte with the intended result. `runs/pi5-prompt-refinement-v1` contains the operator-transfer patch, manifest and SHA-256 (adapter.patch: 69b4bb175cd785a7bc01ffaf370cc2e86a2da8ec2d8716b54c56a00a2f443d46), based on b0729fbc7822aeb1ce6162442e62409634166bc3. This is an explicitly labelled local experimental patch, not a published GitHub revision or measured performance/accuracy improvement. Record baseline commit plus patch hash on Pi; native Rust binary need not change for this Python-only trial. The next pilot must use fresh output paths and preserve actual prompt/response bytes and failures. No policy/procurement deviation is introduced; Pi completion, numerical reasoning quality and research novelty remain unestablished.

## Compact decoder implementation and local acceptance — 11 December 2026

For REQ-01/03/04/09, the user explicitly requested compact JSON decoder implementation/testing and the next Pi commands. An opt-in patch to the pinned llama.cpp b1b770d90 schema converter now removes only optional formatting whitespace outside strings when VERI_ADAM_COMPACT_JSON=1. The original schema, seven fields, substantive context/history, bounds, 512-token limit, repair/fallback, weighted logic, quorum, 30-second budget and proof/audit/release gates are retained. Default decoding remains unchanged. No old signed bytes or fixture outcomes were altered, and no external client acceptance is implied.

Acceptance: 16 Python tests; 25 native grammar cases per default/compact mode; three upstream grammar/schema regression binaries; a genuine CPU-only Mac six-case run with five compact seven-field responses, four authorizations and expected missing-ballot/tampered-source withholding; and 15 independent serialized record/proof/journal/receipt checks matched expectations. The combined regression/artifact report has 20 passing checks. Evidence is retained in runs/compact-decoder-local-validation and runs/compact-decoder-mac-pilot-20261211. The live test used the existing 522 MB Mac model, not the separately pinned 397 MB Pi candidate. Pi timing/completion and numerical model accuracy remain unvalidated; this does not establish full private processing, physical sensing or novelty.

A checksum-manifested local trial bundle, runs/pi5-compact-decoder-v1, includes a guarded idempotent native build/test helper and a single-command monitored Pi runner. The separate native build preserves the old server binary; source and binary provenance, actual completed-response formatting and both process/resource logs are captured. No Rust rebuild, model download or purchase is introduced. Failed checks stop preparation, and run reports are not advertised as complete acceptance. See [the decoder pilot runbook](../docs/compact-json-decoder-pilot.md) for governing sources, exact implementation, evidence and operator commands. No approved behavioural deviation was added.
