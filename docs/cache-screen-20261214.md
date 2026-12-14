# Ordinary indexed-cache acceptance and screening result — 14 December 2026

**Decision: no distinct B3 cache algorithm or extra verification guarantee has been established. Do not perform further Pi runs to demonstrate novelty of the current cache method.** The full [acceptance inventory](../specs/cache-acceptance-matrix.md) explicitly leaves live/distributed paths AM21/AM22 incomplete. Passing the local screen does not waive those requirements or the proposal's novelty gate.

## Acceptance evidence

- The corrected local suite has 43 hand-declared scenario cases, checked cold and repeated against B1 and five indexed-cache variants. It covers both authentic-disagreement directions, nominal/degraded quorum, both missing-ballot outcomes, signatures/openings/trace/summary attacks, trust content/version changes, expiry/history, renewal with disjoint retained support and restart. All 43 pass.
- All 324 declared factor cells pass outcome, class, proof/release-flag and exact withdrawal/registered-set comparisons. The grid performs 57,996 query operations and 11,664 update operations; queries run through B1 and each of the five candidates. Every offered claim is audited after updates and again at exact expiry. These are repeated synthetic checks, not independent environmental trials or physical devices.
- A 30-step replay of actual archived Pi model-backed actor records also passes with the scheduled-expiry/positive-signature comparator. No new model inference or Pi execution was performed.
- Six serial publication scenarios pass after the writer is closed before independent receipt verification. They cover success/duplicate refusal, expiry during acknowledgment, expiry during signing, clock rollback, historical release refusal and replacement before publication. The original attempt02 receipt/journals independently verify post-close; a fresh publication-only regression also passes.
- The workspace test suite, the new conventional-cache acceptance example test, records all-target Clippy with warnings denied, formatting and whitespace checks pass.

AM21/AM22 remain blocked: authenticated concurrent remote-head change/recheck during publication and distributed head-update/recovery services are absent. Protected device provisioning, independent rollback pins, physical validation, full private processing and model-prose accuracy remain separate incomplete requirements. No overall G1 completion is claimed.

## Preserved failures

`runs/cache-screen-20261214-attempt01` remains an original failed attempt. Its 324 cells had no mismatches, but its initial missing-ballot test expected withholding despite two agreeing eligible voters. The nominal majority specification requires acceptance. The next version retains that agreeing case and adds a genuine split pair; it does not alter quorum or production outcomes. Attempt01's isolated acceptance inputs were not exported, a recorded reproducibility limitation.

`runs/cache-screen-20261214-attempt02/summary.json` still says `all_passed=false`. Its cache grid and 43 scenario cases pass, but the original publication harness tried independent receipt verification while holding the writer's exclusive journal lock. That refusal is correct locking behaviour. The failed report was not edited. Separate `runs/cache-screen-20261214-attempt02-post-close-review.json` verifies the original persisted evidence after close; `runs/cache-publication-regression-20261214/publication.json` records the focused corrected regression. The cost grid was not repeated merely to erase a harness failure.

## Ordinary comparator findings

All variants use the same complete trusted snapshots, content-bound records/disclosures/configuration, time, fixed eligible quorum, decision-cache capacities and independent numerical/governance rules. The candidate set includes the B3/ordinary-indexed equivalence control, cached minimum expiry, scheduled expiry, positive-only signature caching and their combination. B2-direct remains a separate ablation, not the strongest comparator.

The table summarizes the measured phases of the 324 exposed local cells, **including initial admission and excluding the later correctness/expiry audits**. Ratios are per-cell elapsed time relative to current B3; they are descriptive observations without confidence bounds or a significance claim. Costs include input hashing, lookup and update maintenance, but exclude process/setup/reset/export/transport/proof/journal/inference costs. They are not the confirmatory whole-service CPU endpoint.

| Ordinary variant | Median cell elapsed ratio | Cells slower than current B3 | Successful signature verifications | Additional positive-cache hash bytes |
| --- | ---: | ---: | ---: | ---: |
| Current B3 / indexed equivalence control | 1.0000 | — | 127,152 | 0 |
| Minimum support expiry | 0.9997 | 148 / 324 | 127,152 | 0 |
| Scheduled expiry | 0.9999 | 156 / 324 | 127,152 | 0 |
| Positive signature cache | 1.0505 | 256 / 324 | 63,720 | 743,394,168 |
| Scheduled expiry + signature cache | 1.0490 | 256 / 324 | 63,720 | 743,394,168 |

Positive caching avoids 63,432 successful primitive verifications in these measured phases, but its content-key encoding/hashing and extra retained state can offset the saving. These are the costs of this concrete conventional implementation, not a lower bound on the cost of all possible signature caches. It retains up to 516 observed positive entries in the measured cell snapshots under a 1,024-entry bound; total RAM was not measured per candidate. Scheduled expiry eliminates 93,384 full claim-expiry inspections in the measured phases, but does not remove full head-snapshot reconciliation or create an overall measured benefit. Exact-expiry queue pops occur in the separate correctness audit and remain in raw reports.

The combined ordinary candidate's worst observed cell ratio is 1.3431 (16 offered claims, 4,096 unrelated heads, all heads changed, 1 query/100 updates, half capacity). This adverse direction is preserved. One noisy local grid cannot establish a universal fastest implementation, statistical equivalence or deployment superiority. A legitimate later cost study would preselect conventional candidates under the intended workload and RAM budget, then freeze held-out analysis. It would still not establish originality of reverse indexing.

## Contribution disposition and exit

C3 fails the current distinction gate: the same ordinary indexed-cache mechanism provides the defined assurance, and all screened improvements are conventional. There is no justified additional Pi novelty campaign for this implementation. This is a mechanism-level conclusion, not a statistically established timing-equivalence claim.

C1/C2's precise protocol/invalidation model and reproducible verifier, plus C4's narrowly scoped two-hidden-reading weighted-fusion privacy/resource study, remain bounded engineering and experimental contributions. No additional original verification property has been demonstrated. Focused primary full-text checks in [the literature ledger](../specs/closest-work-screen.md) reinforce the need for a specific distinction; they are not an exhaustive originality proof. The agreed novelty gate remains unmet, and no external client's acceptance of a revised contribution is implied.

Requirement IDs: REQ-01/02/03/04/05/07/08, with REQ-06/09 boundaries preserved. No behavioural deviation, deadline relaxation, quorum reduction, proof substitution, procurement change or rewrite of signed history was introduced.

## Reproducibility artifacts

Original grids, scenario inputs, signed synthetic variants, journals and raw per-cell work/timing are under `runs/cache-screen-20261214-attempt01` and `runs/cache-screen-20261214-attempt02`. The second archive's `review/` retains its executed binary and provenance notes. The original screen driver hash differs from the later driver containing the prospective publication-only fix; checker/reuse source hashes identify the tested implementation. This is local provenance, not device attestation.

Derived analysis and file hashes: `runs/cache-screen-20261214-attempt02-analysis.json`. First failure disposition: `runs/cache-screen-20261214-attempt01-disposition.json`. Post-close receipt review and fresh publication regression remain separate as described above. All generated inputs are explicitly exposed development evidence; no confirmatory results are claimed.
