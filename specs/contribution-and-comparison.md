# Contribution definition and matched comparison contract

Status: 14 December 2026; executable development setup, not a preregistered result.

Follow-up: the user authorized the full acceptance inventory and strongest conventional-cache screen before more Pi runs. [The acceptance matrix and decision](cache-acceptance-matrix.md) supersede the starter-only coverage statements below for the newly exercised local cases. AM21/AM22 remain explicit live/distributed blockers; G1 is not complete overall. The new ordinary expiry/signature comparators do not introduce a distinct C3 method. No new Pi novelty campaign is justified by current mechanism equivalence.

## Authority and scope

Requirements: REQ-01/03/04/05/08, with REQ-02/06/07/09 claim boundaries retained.
Sources reviewed: accepted proposal §§4–5, 8–12 (especially H2, novelty boundary and Gates A–D); CO2 refinement §§6–13 (matched visibility/assurance, S1–S8, attack matrix, measurements and gates); existing [research review decisions](review-decisions.md). The explicit user instruction on 14 December authorizes defining the contribution and setting up the strongest ordinary indexed-cache comparison with exit criteria. It is local project authorization, not external-client approval. No fusion, ballot, quorum, reasoner, deadline, proof, acquisition or release semantics change.

## Exact contribution to investigate

**An event-bound evidence-to-decision verification and invalidation contract for weighted ADAM decisions, separating authenticated historical processing, present support, and durable advisory authorization; evaluated through an independently recomputing verifier and matched assurance–resource experiments, with a separate two-hidden-reading weighted-fusion disclosure experiment.**

This defines the system contribution and its evaluation. It does not establish originality. The proposed methodological novelty claim is narrower and conditional: an additional precisely specified verification property beyond prior signed-event/proof-carrying approaches, AND a practically meaningful total-cost improvement over the strongest equivalent ordinary indexed cache without loss of defined assurance or timely coverage. Proposal §5 requires both. A new application, protocol assembly, fewer direct comparisons, or a successful Pi run alone does not pass this gate.

### Falsifiable claims

| Claim | Required evidence | Current disposition |
| --- | --- | --- |
| C1: exact evidence, roles, weights, configuration and event bindings are independently checkable | Hand-declared normal/adversarial cases plus recomputation independent of the producer engine | Existing v2 implementation; expanded development replay prepared here; full matrix not closed |
| C2: reuse preserves the same current/historical outcomes and withdraws affected claims | Exact expiry, replacement, dropout, policy/calibration/role changes, authentic disagreement, restart and publication races; independent expected invalidation sets | Local integration exists; deployment/recovery/publication completeness open |
| C3: evidence-aware method improves on ordinary indexed caching | A distinct mechanism/property, frozen fair comparator, held-out paired measurements and pilot-informed practical effect | **Not demonstrated; current mechanisms are equivalent** |
| C4: selective proof conceals both readings while proving their registered weighted threshold class | Disclosure inventory, adversarial binding/range tests, independent verification and Pi resource measurements | Real limited pilot; separate evaluation, not a cache advantage or full-process proof |

## Mechanism audit: do not manufacture a fourth algorithm

`crates/records/src/reuse.rs` is the relevant actual-v2 path, not the legacy v1 dependency replay:

- `OrdinaryCache::check` hashes the entire record, disclosure, trust, event context and current/historical mode on every lookup. It caches independently checked reports, rechecks time and exact supporting heads and uses a bounded ordered-map eviction policy. It has no separate positive-signature cache on v2 full-check misses; do not attribute the legacy v1 signature-cache capability to it.
- `Dependencies::check` calls that same ordinary cache, including its full support scan. It adds exact proposal support registration and reverse links.
- `Dependencies::update` hashes the full trusted configuration, reconciles full old/new head snapshots, traverses affected reverse links and scans registered claims for expiry. It returns withdrawals; it does not incrementally recompute weighted fusion or eliminate ordinary-cache head checks.
- Thus current B3 is a conventional ordinary indexed cache with proactive withdrawal layered over the same verifier. An ordinary cache may use precisely this mechanism. They have no identified algorithmic or assurance distinction. **Record mechanism equivalence rather than duplicate it under a new name and compare timing noise.**

The executable comparison has three distinct paths: B1 independent full recomputation; B2-direct ordinary reuse as an ablation; and ordinary-indexed/current-B3 as one path. B2-direct does not provide proactive withdrawal and is not the strongest service-equivalent comparator. Any advantage against B2-direct cannot establish C3.

Before confirmatory comparison, the ordinary comparator must also be eligible for conventional improvements: minimum-support expiry, indexed expiry scheduling instead of repeated whole-claim expiry scans, content-bound positive signature caching, bounded retention/cleanup, efficient authenticated update processing, and batching. Select the strongest correct implementation on development/pilot data by the declared target resource metric, preserving adverse-family reporting. The current indexed implementation is the equivalence control, not proof that all ordinary optimizations are exhausted. A new candidate must specify its difference before optimization and must not give itself free deltas, weaker checking or a cheaper trust boundary.

## Identical assurance and inputs

Every paired path receives byte-identical signed records, authorized disclosures, complete trusted policy/calibration/registry content, current/historical mode, verifier time, event challenge and trusted head snapshots. Configuration edits without version increments must change bindings. No treating valid majority disagreement as forged quorum; no silent eligibility reduction; no substitute support without a newly authenticated record. Currentness is defined by exact required support and half-open TTL (`now < expiry`), distinct from historical verification. Cached success never authorizes a real action: the existing journal/proof/currentness release gates remain separate.

All paths pay their own serialization, hashing, authentication, lookup, reconciliation, invalidation, expiry, admission, memory retention, eviction and restart costs within the chosen measured service boundary. If authenticated transport/deltas, revision shortcuts or preprocessing are later offered, offer the same interface to the ordinary baseline and charge its cost. Current replay heads are operator-trusted inputs, not demonstrated authenticated remote services. Compare public-disclosure caches to one another; evaluate B4's different disclosure guarantee separately.

Compare semantic projections: outcome, fused class, crew class, private-proof flag and release flag. Reason strings and signature-work counters may differ; an agreement of outcome strings alone is insufficient. On every update, compare the exact set of registered claims to withdraw against independent expected IDs; also query all affected and retained claims in the full acceptance corpus. The B1 checker is independent of the producer numerical/governance engine, but cache misses share it, so B1/B2 agreement alone is not an independent oracle. Hand-authored outcomes and existing independent numerical/governance vectors remain mandatory.

## Workload plan fixed before further cache optimization

These families are declared now. Existing run archives and the new development workload are exposed development inputs, never retroactively held out. Use actual v2 actor records for integration. New generated records must come through the agreed weighted engine with explicitly synthetic calibration and source labels; cloning or repeated queries do not create independent observations or voters.

| Family | Factors and predicted result | Required correctness |
| --- | --- | --- |
| Stable warm | warm cache, no support changes; indexed maintenance may cost more | accept only eligible fresh records |
| Unrelated/large snapshots | many unchanged or unrelated head entries; snapshot scanning may dominate | retain unrelated claims |
| Sparse support updates | few changed sources among many active claims; reverse routing may reduce withdrawal work vs a scan | withdraw exact dependent claims, retain disjoint claims |
| Correlated/high fanout | most claims share changed support; index advantage may disappear | withdraw all affected variants |
| Bursty/low-query | many updates per query; maintenance may outweigh reuse | no stale acceptance between updates |
| Expiry/late/dropout | short TTL, exact boundary, unavailable support, partitions | withhold current; preserve valid historical interpretation |
| Configuration/replay/adversarial | policy/calibration content edits, revocation, event replay, forged ballots/openings, authentic disagreement | independent specified outcomes, fixed eligible quorum |
| Capacity/restart/churn | capacity 0/1/smaller than working set, eviction, reset and re-admission | fresh full checks after loss of cache; no restored trust inferred |

Pilot factors: active signed claims 1/16/128, unrelated heads 0/128/4096, changed fraction 0/0.01/1, query:update ratios 100:1/1:1/1:100, capacities 0/1/working-set/half-working-set. These are synthetic algorithm stress points, not asserted physical operating rates. Include the measured intended two-Pi rate as a separate deployment point once acquired; no cherry-picking unrealistic scale. Record which cells are actually implemented and run. The starter replay covers only a subset and must not be reported as this full matrix.

## Measurement and freeze rules

1. Development correctness first. Any false acceptance, semantic mismatch or wrong withdrawal set blocks timing interpretation; preserve failures and fix the cause, never the expected answer merely to match code.
2. Run release builds with locked dependencies. Pin source diff, compiler, binary/model/runtime hashes, hardware/OS and workload bytes. Use monotonic timing. Rotate path order; randomize/alternate device sessions, record warm-up/idle load, clocks/thermal/throttling and concurrent load. Record all attempts/timeouts and independent session units.
3. Pilot at least 1,000 cryptographic operations per mechanism as R §12 requires; report signing/verification separately from complete checks. On both Pis measure cold B1, warm B2-direct and indexed update+lookup, with and without the fixed ADAM-like inference load. Separate lookup, update, cold setup/reset, proof, transport, storage and full send-to-verified acknowledgment. Count total work by category, never sum unlike counters as a time proxy. Record process CPU, peak RAM and traffic; energy only with a calibrated meter, otherwise unmeasured/proxy-labelled.
4. After the pilot, freeze `confirmatory-freeze.json`: candidate/comparator identifiers and hashes, exact property difference and closest-work evidence, workload generator/hash/hidden seeds, independent expected-output derivation, target deployment rate, primary resource endpoint, minimum practical improvement (relative AND absolute), maximum acceptable RAM/traffic/coverage regressions, session sample size/power justification, paired analysis and 95% uncertainty method, multiplicity/aggregation rules, exclusions and treatment of throttling/timeouts. Null values block confirmation. Thresholds must be justified by pilot costs and the actual 30-second event budget; arbitrary percentages are not preapproved success criteria.
5. Primary proposed endpoint: paired whole-service CPU time per attempted check including amortized updates and cleanup at the frozen query:update mix. Also report per-success cost, P50/P95 latency and timely eligible coverage; failures stay in denominators. Report every family and both devices, with prespecified deployment-weighted aggregation so favorable cells cannot hide adverse ones. Confirmatory uncertainty is across independent device sessions, not autocorrelated readings or repeated in-process rows.

## Exit criteria and stopping decisions

| Gate | Exit artifact and pass rule | Failure/stop rule |
| --- | --- | --- |
| G0 contribution/comparator definition | This contract, code mechanism audit and literature-screen ledger identify claim and baseline; every claimed distinction has a source/evidence obligation | Current C3 **closes as mechanism equivalence**, not as superiority. No repeated B3-vs-identical-cache timing campaigns |
| G1 acceptance infrastructure | Actual-v2 replay runner rejects wrong expectations; full declared normal/adversarial/state-transition matrix has zero mismatches including exact withdrawal sets, plus numerical/governance vectors | A mismatch blocks performance claims; incomplete matrix stays incomplete |
| G2 pilot readiness | Full workload matrix implemented; strongest conventional candidates screened; Pi primitive/full-service/resource pilot archived, including concurrent inference and at least 1,000 primitive operations/mechanism | No more free-form tuning; each candidate gets a declared hypothesis, one fixed pilot matrix and retained outcome. A materially new candidate requires a versioned mechanism statement |
| G3 confirmatory freeze | All freeze fields populated and hashed before unseen sessions; adequate paired sample size fixed from pilot | Missing mechanism distinction or missing practical threshold prevents a superiority trial; report equivalence/current costs instead |
| G4 confirmatory decision | Zero observed invalid acceptances/semantic mismatches; confidence bounds reported. Lower confidence bound on improvement exceeds frozen relative and absolute practical thresholds; resource/coverage limits pass | Bounds wholly inside predeclared equivalence region: measured equivalence. Clear adverse effect: negative result. Otherwise inconclusive; any further replication follows the frozen sequential rule or a new explicitly labelled study, never indefinite reruns |
| G5 novelty decision | G4 advantage AND documented additional verification property against full-text closest-work review | If either is absent, C3/novel-method claim fails. Report the specified protocol, reproducible verifier and measured trade-offs without asserting novelty. This does not waive the proposal's novelty gate |

Physical sensing, protected provisioning/pins, distributed recovery, full private processing and reasoner-prose accuracy remain separate open requirements. These gates do not mark them complete or remove them from the final study. No approved behavioural deviation is introduced.

## Executable development setup

Prepare from a reviewed actual-actor archive; use new paths on every attempt:

```sh
python3 scripts/prepare_matched_cache.py runs/pi5-baseline-control-20261214T153921Z-review/run runs/matched-cache-development-NEW
cargo run --release --locked --offline -p veri-adam-records --example matched_cache -- runs/matched-cache-development-NEW/workload.json runs/matched-cache-development-NEW/report.json 3
```

The example checks hand-declared semantic results against all three distinct paths and expected withdrawals against the index. It rotates execution order, hashes workload bytes, writes raw per-step monotonic times and cumulative work segments, and exits nonzero on mismatch. Original signed bytes are only read; mutations are new development inputs. Parsing/setup/export and cache reset/destruction are outside lookup timing and explicitly disclosed. It does not measure proof/transport/storage/inference/release or certify prose. It cannot accept a confirmatory evidence label. The runner is initial infrastructure, not G1/G2 completion.
