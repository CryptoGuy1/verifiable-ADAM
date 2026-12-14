# Opt-in compact JSON decoder pilot — 11 December 2026

## Requirement and source boundary

REQ-01/03/04/09, authorized by the user's 11 December request to implement/test compact decoding and prepare the next Pi pilot. Original ADAM §3.4.2 requires all seven recommendation fields; §§3.4.3–3.4.5 retain the model interface and repair/fallback within the remaining event budget. The CO2 refinement §6 binds the complete decision record. The private proof, ballots, quorum, policy, evidence, history and deadline must not be reduced to obtain a faster result. This is an encoding-format experiment, not new client authorization or a model-accuracy finding.

## Implementation

The pinned llama.cpp b1b770d90 schema converter's `SPACE_RULE` permits optional spaces/newlines. `patches/llama-b1b770d90-compact-json.patch` makes that one formatting rule empty only when the server starts with `VERI_ADAM_COMPACT_JSON=1`. Unset or other values retain the upstream rule. The existing schema parser, property rules, seven fields, bounds and string-character rules remain intact. Spaces, escapes and Unicode *inside* JSON strings remain permitted. There is no response minification, post-generation correction, fabricated explanation, field removal or lower token cap. Original bytes/fixtures and old run results remain unchanged.

The original source is https://github.com/ggml-org/llama.cpp/blob/b1b770d90/common/json-schema-to-grammar.cpp (SPACE_RULE and common_chat_schema_converter). Tests compile against this pinned implementation, not a Python imitation of its grammar. This patch applies to the dedicated local server's schema conversion generally; it is not a per-request switch or a private proof of model execution.

`scripts/prepare_compact_decoder.py` checks the pinned commit, refuses unrelated tracked source changes or unexpected converter bytes, applies idempotently and builds into a separate `build-veri-adam-compact` directory. It preserves the old server build. The dedicated build has UI/HTTPS disabled and uses the existing local model over loopback, not downloads or remote inference. A passing build report records source/binary hashes and native tests. These are honest local provenance records, not runtime attestation.

`scripts/run_pi_compact_pilot.py` checks the tested server hash, the installed refined adapter hash and exact Pi GGUF checksum; refuses occupied port 8081 and existing output paths; starts its own two-generation/three-prompt-thread server; captures hardware inventories, source diff, server and agent resource reports, and periodic JSONL samples; and stops its own server process group on completion/error. It uses the same weighted engine, 30-second deadline, context 4096, one slot, batch/ubatch 128 and complete proof/recording/release checks. No history service, acquisition, actuation or policy relaxation is introduced. `reports_produced` is not an acceptance certificate; completed raw replies are inspected for actual formatting whitespace and preserved unchanged.

## Acceptance evidence

Local results are retained under `runs/compact-decoder-local-validation` and `runs/compact-decoder-mac-pilot-20261211`:

- 16 Python tests pass, including source-change refusal, idempotency, string-whitespace handling, complete evidence/history preservation, exact current schema equality, truncation/time-budget refusal and repair provenance.
- 25 native grammar cases pass with the flag unset, and the same 25 pass with compact mode enabled. They exercise all seven fields, valid limits, malformed/truncated and missing/extra-field cases, invalid enums/types, 1,200/1,201-character reasoning, eight/nine factors, Unicode/escaped string whitespace, and formatting whitespace. Compact mode rejects optional formatting whitespace; default mode retains it.
- Three upstream binaries pass in default mode: test-json-schema-to-grammar, test-grammar-parser and test-grammar-integration.
- A real CPU-only local Mac run returned five compact seven-field replies with no formatting whitespace. Four cases reached durable advisory authorization, missing-ballot remained unconfirmed, and tampered-source was withheld.
- Fifteen separate serialized artifact checks matched expected results: five disclosed records (including one unconfirmed), five private fusion proofs, four historical authorization receipts and one journal. The combined native-regression/artifact report contains 20 passing checks, in addition to the Python tests.

The live run used the existing 522,640,096-byte Mac GGUF (SHA-256 7f4030143c1c477224c5434f8272c662a8b042079a0a584f0a27a1684fe2e1fa), not the 396,705,472-byte Pi candidate. No Pi speed/completion improvement is established by these tests. Numerical explanation reliability, full private-process assurance, physical sensing and research novelty remain open. Default-regression and actual compact membership checks establish the serialization boundary, not truth of model prose.

## Operator trial

The transfer bundle is `runs/pi5-compact-decoder-v1/`, including scripts, source patch, native tests, provenance manifest and SHA256SUMS. It is a local experiment, not a published GitHub revision. Keep the installed refined adapter; no Rust rebuild is required. Build/test the decoder on Pi 5 before running it. Let temperatures settle after compilation. Use fresh setup, run and measurement paths; retain failures rather than overwriting them.

Run from the application repository on Pi 5:

```sh
python3 runs/pi5-compact-decoder-v1/scripts/prepare_compact_decoder.py \
  --llama-source "$HOME/tools/llama.cpp" \
  --evidence-dir runs/setup-compact-decoder-20261211-01

python3 runs/pi5-compact-decoder-v1/scripts/run_pi_compact_pilot.py \
  --build-report runs/setup-compact-decoder-20261211-01/build-report.json \
  --run runs/pi5-compact-pilot-20261211-01 \
  --measurements runs/measurements/pi5-compact-pilot-20261211-01
```

Stop on any setup/test failure. The runner manages both processes; do not start an additional server. Review all case-level records and receipts, proof/currentness checks, real response contents, temperatures and resource samples. Report any continued timeout, refusal or numerical reasoning error honestly.

## Pi 5 compact decoder device pilot reported — 14 December 2026

Operator-supplied Pi 5 terminal evidence reports all bundle checksums OK; native configure/build, default and compact grammar membership tests, and three upstream regression binaries passed. The dedicated server path was `/home/ben/tools/llama.cpp/build-veri-adam-compact/bin/llama-server`. Before pilot launch the operator reported 42.8 degrees C and throttled=0x0. Setup/run/measurement paths retain their prepared 20261211 names; actual capture timestamps have not yet been inspected and must not be inferred from those names.

`runs/pi5-compact-pilot-20261211-01` reports verified processing followed by durably recorded advisory authorization for weighted-normal, weighted-anomaly, temporal-spike and degraded-crew; missing-ballot remains unconfirmed, and tampered-source is withheld before decision. This matches the intended four authorized/two withheld synthetic scenario pattern in this one reported run and is partial REQ-01/02/03/04/06/07/09 device evidence. It is not a repeatability, model-prose accuracy, physical validation or research-novelty result. Original compact-pilot artifacts, post-run temperatures, per-event margins, actual response formatting, source/runtime provenance and serialized proof/journal/receipt checks remain pending archive review. No deadline/quorum/policy or procurement deviation is introduced. The 11 December client report remains a historical snapshot preceding this operator result.

## Archived compact Pi 5 model pilot verified — 14 December 2026

Original artifacts in `runs/pi5-compact-review-20261214-01` were inspected. All 15 Mac serialized checks matched expected results (five disclosed records including one unconfirmed, five private fusion claims, four historical authorization receipts and one journal). All five actual model replies are compact seven-field JSON, without repair/inference errors. Four cases reached authorization; missing-ballot correctly lacked eligible quorum/authorization and tampered evidence was rejected. Pi native tests report 25 cases per mode and three upstream regressions passed. This is partial REQ-01/02/03/04/06/07/09 acceptance evidence for one exact-model synthetic pilot; the model-private/full-process/sensing/novelty boundary is unchanged.

Inference times were 28.821/25.618/24.176/28.891/27.384 s (normal/anomaly/spike/degraded/missing). Remaining budget at the signed authorization timestamps was 0.616/3.819/5.257/0.528 s for the four receipts; these timestamps precede final signing completion, so they are not exact final-completion margins. The 69 resource samples peak at 71.9 degrees C with flags 0x0 throughout. Agent elapsed time is 2m18.31s (peak RSS 26,528 KiB); server lifetime 2m21.59s (peak RSS 1,859,536 KiB); both report zero swaps and exit 0. Actual capture date is 14 December despite retained 20261211 directory names.

Numerical prose remains faulty: anomaly dispersion is described as 16 instead of registered 160 ppm, and degraded-crew text calls 890 ppm within an 800 ppm threshold. Those errors were retained and recorded as model-reliability gaps; proofs and authorization checks do not certify explanations. Setup/model/adapter provenance is consistent, but ARM runtime files were not copied for independent hashing. Replay currentness, protected pin custody, repetition/load tolerance, new compact-package Pi 4 verification, physical acquisition and matched research evaluation remain open. No policy, quorum, deadline, procurement or proof scope was changed; no novelty or repeatability claim is made. Reports plus hashes of 101 original files are under the archive's `review/`. See [the compact Pi pilot review](pi5-compact-pilot-20261214.md) for exact evidence, limitations and next gates. Earlier user-report-only/pending entries and the 11 December client report are historical snapshots, superseded only for this reviewed artifact set.
