# Client inspection map — existing evidence

16 December 2026. This is an **inspection package, not a novelty, compliance, full-private-proof, physical-validation or client-approval claim**. No new research, implementation or hardware experiment was performed to prepare it.

**Raw publication is incomplete:** 638 unchanged original files are included; 140 are withheld. Of the Pi material, 613 of 748 files are included across nine archive roots covering ten runs. These are actual original files, not rewritten summaries. Internal readings/openings, aggregates containing them and other uncleared material remain local. The [file inventory](inventory.tsv) names every included and withheld file, its original path, size, SHA-256, classification and publication path. It is not permission to disclose the withheld bytes.

## 1. Start here: original question, audit and strongest rival

| Inspect | What it establishes / boundary |
|---|---|
| [Original independent C3 audit](../docs/contribution-novelty-audit-2026-12-14.md) | Historical audit against `1ba4a60`, committed as `1d6b30b`. It records local mechanism equivalence, not a superiority trial that ran and lost. Its “no candidate specified” statement is historical, not a description of the later candidate. |
| [Contribution and comparison contract](../specs/contribution-and-comparison.md) | Original contribution, identical inputs/assurance, total-cost accounting, strongest ordinary optimizations, freeze rules and G1–G5. This package retains the committed original, not the owner's later uncommitted insertion. |
| [Acceptance matrix](../specs/cache-acceptance-matrix.md), [cache screen report](../docs/cache-screen-20261214.md), [closest-work ledger](../specs/closest-work-screen.md) | Local acceptance/screening evidence and original literature-depth limits. AM21/AM22 and confirmatory gates remain incomplete. No new primary-paper review is claimed here. |
| [Raw cache screen files](raw/runs/cache-screen-20261214-attempt02), [original attempt01](raw/runs/cache-screen-20261214-attempt01), [derived analysis](raw/runs/cache-screen-20261214-attempt02-analysis.json), [post-close review](raw/runs/cache-screen-20261214-attempt02-post-close-review.json) | Exposed local development data, not Pi or held-out superiority results. Original failed summaries are retained. Attempt02's acceptance/input exports containing internal disclosures are withheld, not sanitized. |
| [Confirmatory freeze template](../workloads/matched-cache-confirmatory-freeze.template.json) | `blocked-not-frozen`, with unknown fields unset; not authorization for confirmation. |

The supplied proposal §5, paragraph 31 requires **both** an advantage over the strongest equivalent ordinary-cache/revalidation baseline **and** a verification property beyond prior signed-event/proof-carrying protocols. Its H2 (paragraph 25) is a hypothesis about less redundant work at equivalent acceptance guarantees. The supplied CO2 refinement paragraph 90 requires matched data visibility, trust, freshness, security checks and check times. Paragraphs 92–93 distinguish historical validity from currentness and bilateral two-device execution from logical-role replay.

Those original DOCX files were locally extracted for this publication check, not redistributed. Their identities and extraction coordinates are recorded in [provenance](provenance.json). Supplied-document provenance is not independent authentication of authorship or additional client acceptance.

## 2. Source implementation index

All these implementations already exist in the public repository at base commit `1d6b30b23d7465620178a8f20d8e889cb324dc43`; this PR does not change them.

| Requested implementation | Exact entry points |
|---|---|
| Ordinary reuse and indexed withdrawal | [records/reuse.rs](../crates/records/src/reuse.rs#L59): `OrdinaryCache::check`; [update](../crates/records/src/reuse.rs#L198); [Dependencies::check](../crates/records/src/reuse.rs#L263). The latter calls the same ordinary cache, then registers support/reverse links. |
| Strong conventional identity-cache variants | [reuse.rs](../crates/records/src/reuse.rs#L45): minimum expiry, scheduled expiry and positive signature-cache options; [checker.rs](../crates/records/src/checker.rs), [cache_screen.rs](../crates/records/examples/cache_screen.rs). These are conventional improvements, not a distinct B3 method. |
| Existing narrow private proof | [records/private.rs](../crates/records/src/private.rs#L46): authenticated/current public inputs; [derived commitments and prover](../crates/records/src/private.rs#L151); [verification and explicit limitation](../crates/records/src/private.rs#L246). Exactly two bounded hidden readings and their registered weighted threshold class for one proposal; not an old/new-event warrant. |
| Independent full-disclosure checker | [records/checker.rs](../crates/records/src/checker.rs#L325): exact current support, weighted threshold, numerical transcript, then role/quorum/governance checks. Read the whole file for its contract; class equality alone is not its entire acceptance condition. |
| Actual weighted agent integration | [agents/weighted.rs](../crates/agents/src/weighted.rs#L585): role-owned ballots and signed record; [three-path checks](../crates/agents/src/weighted.rs#L641). This is the actual-v2 path, not the legacy browser demo. |
| **Actual authorization gate** | [records/audit.rs](../crates/records/src/audit.rs#L382): `Journal::authorize`, not a UI flag. It checks full current verification and deadline, persists a consumed reservation, rechecks after acknowledgment, and checks signing completion against deadline/expiry. It gives local at-most-once advisory authorization, not guaranteed delivery or physical actuation. |
| Gate caller and restricted export | [cli/authenticated.rs](../crates/cli/src/authenticated.rs#L354): private prove/check; [history acknowledgment and authorization](../crates/cli/src/authenticated.rs#L468); [separate internal/public files](../crates/cli/src/authenticated.rs#L508). The internal disclosure is not part of a restricted external view. |
| Ephemeral key provenance | [records/seal.rs](../crates/records/src/seal.rs#L8): OS-random local role keys, public registry keys. Not protected persistent device provisioning. |

Tests can be inspected in [records authentication tests](../crates/records/tests/authentication.rs), [private tests](../crates/records/tests/private.rs) and the comparator example. No test suite or verifier was rerun for this publication-only PR. The audit and retained reviews report their own earlier executions.

## 3. Later bounded-change candidate: exact specified object, not a completed proof

The [candidate statement](../specs/novelty-candidate-v1.md) and [screening ledger](../specs/novelty-screen-v1.md) are byte-identical copies of the owner's previously untracked 15 December documents. Publication does not adopt their provisional dispositions or alter their kill rules.

The specified claim (§2) is that a restricted relying party can verify that a prior authenticated decision's specified policy-relevant projections remain identical at a new event under a registered drift envelope.

- **P1:** `S = Σ w_i r_i`, `W = Σ w_i`, anomaly iff `S ≥ T W`; sufficient invariance condition `|S − T W| > Σ w_i Δ_i`.
- **P2:** reference dispersion trigger `4 W Q > 5 S²`, `Q = Σ w_i r_i²`. Production uses `f64`; the candidate requires integer/float agreement tests and safe outward-bound arithmetic. This is an unresolved acceptance obligation, not an executed equivalence result.
- **P3:** concentration guard from the configured trigger reading or `floor(S/W)`, not the full governance result.
- **P4:** source/role/quorum/calibration/policy identity, not a drift-based gain; topology change forces full checking.
- **P5:** specified rule-reasoner fields only, conditional on configuration and confidence. Complete output-determinant coverage remains unresolved.

The exact proposed warrant tuple and ordered verifier obligations are in **candidate §5**: prior-record hash; old source commitments; new event/nonce/capture binding; registered per-source envelopes; margin terms; complete configuration hash; minimum support expiry; relying-party challenge; unused use counter. Prior authentication, authenticated bounded new evidence, trusted registered envelopes/configuration/heads/time, expiry, replay-use state and the separate authorization gate cannot be omitted. Fresh ballots remain required. Crew resolution, regenerated model recommendations, explanations/confidence and physical truth are not certified by P1–P3.

**There is no complete implemented private P1–P3/P5 projection relation or new-event warrant here.** Candidate §7 sketches committed bounded differences; it does not supply a complete private proof of P2's quadratic relation or all P5 determinants. The existing one-event P1 proof must not be relabeled as that missing construction.

### Strongest matched margin comparator and evaluation

Use corrected **candidate §6**, not §2's stale identity-only impossibility sentence. The ordinary rival receives the same envelopes, margin tests, authenticated commitments, complete private proof relation if specified, event bindings, state and trust boundary. The specified table expects the margin rival and candidate to coincide; it identifies no extra candidate-only property.

That table is **expected, not executed**. The phrase “at lower cost” in the retained candidate is not a measured result. Neither the candidate nor the matched private-margin comparator has been built or measured; the existing Pi/cache archives do not evaluate them. Proof, hashing, authentication, updates, replay/persistence and transport/storage must be charged equally under the comparison contract. No thresholds, kill rules, expected answers or governing semantics are changed by this index.

## 4. Accepted scoped two-paper review is a different document

[ProofKV / zkARc reconciliation](../docs/reviews/proofkv-zkarc-reconciled-review.md) is an unchanged retained review accepted by the user **within its targeted two-paper scope**. Both readers found that neither specified mechanism supplies the complete local old-decision/new-event, bounded-drift, restricted-view conjunction.

This is not overall novelty, a final kill decision, independent validation of the complete private projection reduction, implementation authorization or client acceptance. The supplied full ProofKV PDF's exact official binary/revision identity remains unverified. Primary PDFs/HTML, original internal reader reports and third-party proposal/refinement documents are not redistributed by this package. The reconciliation retains attributed source-depth/provenance limits; it was not new literature research for this PR.

The historical audit, provisional candidate screen and accepted scoped review must not be collapsed into one determination. See the unchanged status/kill text in each original.

## 5. Actual Pi raw files and identities

Published files are under [raw/runs](raw/runs). Every row below is a **partial original archive**, not a complete replayable export. Original relative layout and bytes are preserved under that prefix. Nested `private-export` and transferred/checker copies are not additional runs.

| Retained archive root / run identity | Original files / included / withheld | Existing evidence boundary |
|---|---:|---|
| [pi-evidence-20261207T165003Z](raw/runs/pi-evidence-20261207T165003Z): Pi 4 `gateway` rules `pi4-rules-20261207T141926Z`; Pi 5 `evidra` rules `pi5-rules-crossover-20261207T163044Z` | 192 / 165 / 27 | Two six-scenario synthetic rule runs; four receipt files each. Source commit is recorded as `b0729fb`, not attestation of exact executed binary. |
| [pi5-model-review-20261209-01](raw/runs/pi5-model-review-20261209-01), run `pi5-model-pilot-20261209-01` | 48 / 39 / 9 | Synthetic Pi 5 model pilot; one response-case, zero receipts. Merged original archive loses source-directory separation. |
| [pi5-model-review-20261209-02](raw/runs/pi5-model-review-20261209-02), `run/` | 38 / 30 / 8 | Zero response-cases, zero receipts; failure evidence retained. |
| [pi5-model-review-20261209-03](raw/runs/pi5-model-review-20261209-03), `run/` | 78 / 66 / 12 | Four response-cases, one receipt. |
| [pi5-model-review-20261209-04](raw/runs/pi5-model-review-20261209-04), `run/` | 51 / 40 / 11 | One response-case, one receipt. |
| [pi5-compact-review-20261214-01](raw/runs/pi5-compact-review-20261214-01), `run/` | 104 / 81 / 23 | Five response-cases, four receipts; includes raw process/resource logs. |
| [pi5-compact-repeat-20261214T132014Z-review](raw/runs/pi5-compact-repeat-20261214T132014Z-review), `run/` | 96 / 80 / 16 | Five response-cases, four receipts; another exploratory session, not an independent physical trial per scenario. |
| [pi5-explanation-trial-20261214T141155Z-review](raw/runs/pi5-explanation-trial-20261214T141155Z-review), `run/` | 42 / 32 / 10 | Extended arithmetic-reference prompt trial: zero completed response-cases/receipts. No retained independent-review JSON identified for this root. |
| [pi5-baseline-control-20261214T153921Z-review](raw/runs/pi5-baseline-control-20261214T153921Z-review), `run/` | 99 / 80 / 19 | Five response-cases, four receipts, very tight original deadline; not a frozen superiority control. |

Counts above were checked against original aggregate JSON and actual receipt-file presence during packaging; those aggregate inputs are withheld. Public files allow narrower inspection, not independent rederivation of every reported number.

The manifests identify **synthetic** inputs and fresh **OS-random ephemeral role keys**, not legacy public test keys and not provisioned device secrets. Temporal replay fixtures are not independent sensing. Recorded inventories/process logs identify actual Pi execution, but `sensor_acquisition_tested:false`; generic manifests retain `pi_deployment:false`. Do not silently “correct” those original bytes.

Model pilots identify Qwen3 0.6B Q4_K_M; the December 14 retained model-preparation metadata records llama.cpp `b12359-b1b770d90`, CPU execution and model SHA-256 `ac2d97712095a558e31573f62f466a3f9d93990898b0ec79d7c974c1780d524a` (396,705,472 bytes). Model-preparation originals are withheld because they embed uncleared third-party chat templates. Included server/process logs retain executable/model paths and invocation flags. Recorded identity is not runtime attestation; no model binary was rehashed or uploaded here.

For an inspection example, open the baseline control's [manifest](raw/runs/pi5-baseline-control-20261214T153921Z-review/run/manifest.json), [signed record](raw/runs/pi5-baseline-control-20261214T153921Z-review/run/weighted-normal/record.json), [private proof](raw/runs/pi5-baseline-control-20261214T153921Z-review/run/weighted-normal/private-proof.json), [authorization receipt](raw/runs/pi5-baseline-control-20261214T153921Z-review/run/weighted-normal/advisory-authorization.json), [resource samples](raw/runs/pi5-baseline-control-20261214T153921Z-review/measurements/resource-samples.jsonl), [agent process](raw/runs/pi5-baseline-control-20261214T153921Z-review/measurements/agents-process.txt) and [server process](raw/runs/pi5-baseline-control-20261214T153921Z-review/measurements/server-process.txt). Agent-only RAM is not total model RAM.

Existing narrative reviews: [bilateral rules](../docs/pi-bilateral-rules-pilot.md), [December 9 model pilots](../docs/pi5-model-pilot-20261209.md), [compact pilot](../docs/pi5-compact-pilot-20261214.md), [baseline control](../docs/pi5-baseline-control-20261214.md). These help interpret originals; they do not replace missing raw evidence. [Early test04](../docs/pi5-pilot-test04.md) is transcript-only here: its original `runs/pi5-test04` directory was not found and is **not** supplied.

## 6. Publication safety, omissions and provenance

The repository is **public** (remote repository metadata checked on 16 December 2026). Any push is world-readable, not a client-only transfer. Public read access therefore does not imply approval to disclose internal material.

- **Included unchanged:** non-disclosing signed records/proofs/receipts/journal files, public trust/configuration, synthetic reference calibration fixtures, resource/process/inventory logs, counters, screen cells/summaries, and retained filename/hash inventories. The inventory is exhaustive only for the listed retained roots, not all local `runs/`.
- **Withheld unchanged:** internal readings/openings and salts, authorized internal exports, aggregates/numerical transcripts containing them, mixed review files, embedded third-party chat templates, uncleared setup/diff/review-tool files and non-UTF8 content. Exact categories/paths are in [inventory.tsv](inventory.tsv). A representative restricted path is `runs/pi5-baseline-control-20261214T153921Z-review/run/weighted-normal/authorized-disclosure.json`; its enclosing `agent-run.json` and case `round.json` are also withheld.
- **No declassification is authorized.** Original restricted files remain on the owner's disk. No redacted copy is called raw. Complete original publication needs a separate disclosure/access decision; this public PR cannot satisfy the request for complete raw archives.
- No signing-private-key fields, key-sized byte arrays, PEM private keys or recognized credential-token patterns were found in the bounded 778-file scan. Numeric model seeds are not signing keys; unexplained 64-hex paths were checked as claim IDs/active-ID lists. Pattern/schema checks are not a universal security certification.
- Original proposal/refinement DOCX and paper PDFs/HTML are omitted; redistribution rights were not established. Model binaries and third-party runtime source are not uploaded.
- The owner's unrelated dirty register, status, comparison edits and untracked CREW.md are not committed. Candidate/screen and the reconciliation are copied unchanged with hashes in [provenance.json](provenance.json). The source checkout itself remains untouched.

## 7. Integrity checks and remaining limits

Run from repository root:

```sh
python3 scripts/verify_evidence_package.py
```

To additionally check *all* included/withheld original files against the owner's retained checkout, supply `--source /path/to/original/checkout`. That mode reads but never writes originals. Without that checkout, omitted content cannot be checked or reconstructed from this PR.

Packaging recomputed all included-file hashes and compared 189 bilateral plus 101/93/94 compact/repeat/control originals with their retained review inventories: **477 matches, zero missing/mismatched files**. This establishes retained-byte consistency, not independent custody, fresh cryptographic verification, fresh current advisories or attested execution. Saved historical requests/receipts are not authorization to act now.

Published raw files total 8,863,499 bytes; largest file is 3,510,554 bytes. Ordinary Git is sufficient for this bounded set; no LFS, external hosting, visibility change or collaborator addition is used. No hardware tests, proof/verifier reruns, benchmarks or new literature retrieval were performed. New package validation checks hashes, links, source references and selected content classes only.

Protected provisioning, independent rollback pins, continuous authenticated peer updates/recovery, physical acquisition/calibration, full private processing, reasoner-prose accuracy, candidate completeness and matched held-out advantage remain outside what this publication establishes.
