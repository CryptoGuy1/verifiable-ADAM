# Cache acceptance matrix and contribution decision

14 December 2026. REQ-01/02/03/04/05/07/08; REQ-06/09 boundaries retained.
Authority: proposal §§4–5, 8–12; CO2 refinement §§6–13; [comparison contract](contribution-and-comparison.md). The user explicitly authorized this full matrix and conventional-cache screen before further Pi runs. This is local authorization, not external-client acceptance or a change to the research gates.

Final local evidence and adverse observations are in [the screen result](../docs/cache-screen-20261214.md): 43 local scenario cases, 324 factor cells, actual-v2 replay, post-close publication review and focused publication regression. Original attempt summaries remain failed where harness mistakes occurred; the derived review never rewrites them.

## Full acceptance inventory

“Pass local” means the deterministic local contract was exercised; it does not certify live transport or physical sensing. The full inventory includes blocked deployment paths so it cannot be mistaken for an all-green project completion gate.

| ID | Source / required behaviour | Evidence location | Disposition |
| --- | --- | --- | --- |
| AM01 | R S1: unchanged fresh support, cold/warm verification | screen `normal`, all stable cells; actual-v2 archive replay | Pass local |
| AM02 | R S2: before/exact/after expiry, no current acceptance at boundary | `before-expiry`, `at-expiry`, `after-expiry`, every cell's expired-all audit | Pass local |
| AM03 | R S3: new authenticated event/support admitted; old claim remains unsupported | `selective-renewal-configuration`; new event, nonce, capture time and sequence | Pass local |
| AM04 | R S4: unrelated changes preserve exact eligible claims | unchanged/unrelated snapshot cells, selective renewal with disjoint support; exact active sets checked | Pass local |
| AM05 | R S5/S8: missing heads/partition cannot lower eligible quorum | `dropout`, split/degraded/missing-ballot cases, sparse/correlated cells | Pass local; remote partition delivery remains AM22 |
| AM06 | R S6: policy, calibration, registry and role content/version invalidates reuse | seven configuration cases, warm-policy/key cases, configuration-withdraws-all | Pass local |
| AM07 | R S7/attack replay: different event/challenge rejected | `cross-event`, `nonce`, warm-context, existing `event_nonce_replay_and_ballot_substitution_fail` | Pass local; durable acquisition replay protection remains open |
| AM08 | R attack tamper/substitution: invalid signed evidence rejected even if stale | signature/observation/opening/trace/missing-support; expired/dropout+invalid-signature; warm mutation cases | Pass local |
| AM09 | R attack impersonation: unknown/revoked/wrong role rejected | impersonation/revocation/role-assignment; existing record tests | Pass local |
| AM10 | R invalid-majority attack: reject forged summary/quorum/action; retain authentic disagreement | signed-quorum/action/fusion/governance; authentic-majority-anomaly/normal-disagrees; paper rules tests | Pass local |
| AM11 | A nominal fixed majority: a missing ballot does not remove eligibility | missing-ballot-agreeing-pair accepts two agreeing votes; fixed-quorum-missing-ballot-split withholds | Pass local; first erroneous fixture oracle retained as failed attempt |
| AM12 | A degraded two-voter crew requires both | degraded-agree and degraded-split; records paper-governance tests | Pass local |
| AM13 | Historical processing is distinct from current support and release | historical-expired; publication historical refusal; existing authenticated-history tests | Pass local |
| AM14 | Bounded ordinary reuse and expiry index cleanup, capacities including zero | 324 cells across zero/one/working-set/half capacities; active IDs checked after every update/query; expiry entries bounded by active claims | Pass local |
| AM15 | Cache restart discards certificates, signatures and dependency state | restart-discards-all-reuse requires six fresh signature verifications for every variant | Pass local; restart-safe remote state restoration remains AM22 |
| AM16 | High fanout, correlated updates, sparse/disjoint changes and eviction must preserve exact withdrawals | all changed fractions and working-set sizes; plain scan oracle; post-update queries audit every claim, not only selected queries | Pass local |
| AM17 | Low query/update ratios cannot hide maintenance cost | 100:1, 1:1, 1:100 workloads, all snapshots and capacities; raw timing/work data retained | Local screen only; no Pi/CPU/energy success inferred |
| AM18 | Positive signature reuse must bind full bytes, signature and key; cannot bypass trust or numerical checks | warm mutations; partial/rejected cases repeated; all ordinary variants compared to hand expectations and B1 | Pass local |
| AM19 | P/R private proof binding, range, threshold and freshness; proof must not substitute for crew approval | existing five private-proof tests run with workspace suite; actual private runs unchanged | Pass existing limited proof contract; full private process remains incomplete |
| AM20 | REQ-07 recording before release, expiry/rollback during acknowledgment/signing, duplicate refusal | six publication scenarios and saved journals; existing corruption/truncation/rollback/recovery tests | Pass serial local contract; independently protected pin custody remains open |
| AM21 | REQ-05 changing support during publication | release gate clones one trusted head snapshot; supports serial local ownership only | **Blocked/incomplete:** authenticated concurrent remote-head/version recheck is absent; not simulated as a successful live test |
| AM22 | Authenticated remote head updates, partitions/recovery, persistent identity and distributed restart | source/runtime audit; no deployed continuous service claimed | **Blocked/incomplete:** complete distributed service and trust-distribution semantics/implementation are absent |

The independent scan oracle models registered claim retention/withdrawal from signed support, trusted configuration changes, exact expiry and the explicit ordered eviction rule. It never calls the reverse index to derive expected sets. Numerical/final-class expectations are hand-declared, including authentic disagreement. B1 independently recomputes producer rules, but shared cache-miss code is not a second independent oracle. Existing numerical/governance/private/audit tests remain necessary evidence.

## Conventional screening implementations

Five paths are tested under the same complete head snapshots, trust content, disclosure, event time and capacity:

1. Current B3 = ordinary indexed-cache equivalence control (no new algorithm).
2. Ordinary minimum-support expiry: one cached minimum expiry per certificate, retaining exact source/head comparisons.
3. Ordinary scheduled expiry: a bounded ordered `(expiry, claim)` set replaces full active-claim expiry scans. Admission, eviction and invalidation remove scheduling entries; no stale unbounded queue is hidden.
4. Ordinary positive signatures: bounded positive-only full-message/signature/public-key cache, with hashing, hits and retained entry counts reported. Full role/configuration/commitment/rule checks still execute; invalid signatures never become positive entries. Decision-cache capacity zero still permits explicitly counted signature reuse.
5. Ordinary scheduled expiry plus positive signatures, combining the same conventional mechanisms.

The default connected runtime keeps its existing cache configuration. These explicit comparator constructors change conventional reuse work, not decision semantics. The default uncached checker uses a zero-capacity signature cache. No old signed bytes, fixtures, keys or resource reports are rewritten.

Snapshot reconciliation and content binding remain charged for every update/query. Updates are offered once per declared update operation, followed by batches of queries equally for all candidates; no path receives a free authenticated delta stream. Conventional batching at this interface is common to all candidates, not an invented B3 advantage. Signature caching uses extra memory (bounded at 1,024 entries) and its hashing cost is reported; claiming equal total RAM without measurement would be incorrect.

## Factorial screen and preservation rules

The fixed local screen has 324 cells: 1/16/128 signed claim variants × 0/128/4096 unrelated head entries × requested changed fractions 0/0.01/1 × query:update ratios 100:1/1:1/1:100 × capacity policies zero/one/working-set/half. Changes are rounded up to an integer count over the complete snapshot; actual head/change counts are recorded. A 1% requested change is not asserted to be exactly 1% on four keys. Two groups of synthetic event-bound support provide disjoint and shared dependencies. Salted proposal variants represent the same two events; they are not independent trials, devices or observations.

Per-cell data separates admission from the declared query:update mix and subsequent full correctness/expiry audits. Timing uses monotonic elapsed time for in-process updates/checks. Full content hashes, index maintenance and positive-signature hashing are included. Source generation, parse/export, process startup and reset setup/destruction are outside these lookup/update times and remain outside any performance claim. Local elapsed results are screening observations, not the contract's confirmatory whole-service CPU endpoint, environmental replication or measured energy. Every cell and adverse direction is preserved; no post-hoc favorable subset may establish superiority.

Attempt 01 is retained at `runs/cache-screen-20261214-attempt01`. Its 324 factor cells passed, but its acceptance report correctly failed: the initial hand-written missing-ballot fixture had two agreeing numerical voters and therefore legitimately met majority. The governing nominal quorum rule independently requires acceptance for that input. The next version preserves that input as an explicit agreeing-pair case and adds a true split pair (790/900 ppm with synthetic 0.8/0.2 participating weights gives fused 812 ppm; Sensor NORMAL, Aggregator ANOMALY, absent Decision vote). This is a fixture-design correction, not changing policy or matching expected answers to an implementation bug. First-attempt reports remain unmodified. Exact isolated acceptance inputs were not exported by version 1 of that screen; that reproducibility limitation is recorded rather than reconstructing nonexistent signed bytes. Version 2 exports those inputs and all publication journals prospectively.

## Contribution and Pi decision

**No distinct cache algorithm or additional verification guarantee has been established.** Reverse dependencies, minimum expiry, scheduled expiration, positive signature reuse and batched checking are available to a competent ordinary cache under the identical contract. The newer ordinary variants strengthen the comparison; they do not rescue C3 by being renamed evidence-aware.

The strongest conventional implementation can depend on workload and memory budget. Retain the screened Pareto candidates and all adverse results; no universal fastest implementation follows from one noisy local grid. A later legitimate resource study would preselect the comparator on development data and freeze its configuration before held-out sessions. It is unnecessary to select a universal timing winner to reject the current methodological novelty claim: the claimed mechanism itself is conventional.

**Stop further Pi runs aimed at proving B3 novelty.** Current C3 remains closed as mechanism equivalence; G3–G5 superiority/novelty gates cannot pass without a specified additional mechanism/property and the accepted evidence. C1/C2 protocol definition, reproducible independent verification and C4's limited weighted-fusion privacy/resource case remain engineering/experimental contributions to substantiate. Originality or publication suitability is not established, and these do not waive proposal §5. AM21/AM22 remain explicit completion blockers. Further required service engineering or physical/privacy validation has its own purpose and must not be represented as a route that automatically establishes cache novelty.

An independent re-check of the code path, the raw artifacts and the re-executed tests is recorded in [the C3 novelty audit](../docs/contribution-novelty-audit-2026-12-14.md). It confirms this disposition, adds no new evidence and changes no claim status.

Reproduction:

```sh
cargo test --locked --offline --workspace
cargo test --locked --offline -p veri-adam-records --example cache_screen
cargo run --release --locked --offline -p veri-adam-records --example cache_screen -- runs/cache-screen-NEW
python3 scripts/summarize_cache_screen.py runs/cache-screen-NEW runs/cache-screen-NEW-analysis.json
```

The summary exits nonzero on any executed acceptance mismatch and separately records blocked live paths. G1 is not complete merely because all executable local cases pass. Proof scope, full context/seven fields, weighted calibration semantics, deadlines, quorum, procurement and physical/replay distinctions are unchanged.
