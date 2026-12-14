# Independent audit of the C3 novelty disposition — 14 December 2026

Purpose: record an independent re-check of the statement that the project's methodological novelty claim is unsupported, so that the negative disposition rests on inspected code and artifacts rather than on the prose of the documents that assert it. Requested by the user on 14 December 2026; local project authorization only, no external-client acceptance is implied.

Scope: the C3 cache/reuse limb of [the comparison contract](../specs/contribution-and-comparison.md) and [the acceptance matrix](../specs/cache-acceptance-matrix.md). C1, C2 and C4 were read for scope but not re-derived. No signed bytes, fixtures, run archives, expected outcomes or claim thresholds were modified. This note adds no new evidence and changes no claim status; it records what an independent read of the existing evidence produced.

The audit was performed against commit `1ba4a60`. Nothing in this note is a novelty, compliance, efficiency, physical-validation or hardware result.

## What was re-checked

- Code path for the claimed mechanism, not the documents describing it.
- The two raw screen archives and the derived analysis, against the numbers printed in the prose.
- The comparator acceptance test and the records test suite, re-executed in the current worktree.

## Findings

**A1 — the mechanism claim is refuted at the code level, independent of timing.** `Dependencies::check` delegates to `OrdinaryCache::check` and then registers support ([crates/records/src/reuse.rs:263](../crates/records/src/reuse.rs#L263)); there is no second verifier, no distinct acceptance rule and no additional guarantee. `Dependencies::update` hashes the trusted configuration, reconciles the full old/new head snapshot and scans or pops expiry entries ([crates/records/src/reuse.rs:198](../crates/records/src/reuse.rs#L198)); the reverse map is an ordinary invalidation index of the kind documented for client-side caching in [the literature ledger](../specs/closest-work-screen.md). The disposition therefore does not depend on a noisy timing comparison, which is the strongest form the negative finding could take.

**A2 — the reported instance-level evidence matches the artifacts.** `runs/cache-screen-20261214-attempt02/acceptance.json` reports `passed: true` over `scenarios: 43`. The derived analysis reports `cell_count: 324`, five candidates, and median cell ratios of 1.0000, 0.9997, 0.9999, 1.0505 and 1.0490 relative to current B3; signature verifications fall from 127,152 to 63,720 for 743,394,168 bytes of additional positive-cache hash state and a peak of 516 retained entries. These are the figures quoted in [the screen report](cache-screen-20261214.md) and [the acceptance matrix](../specs/cache-acceptance-matrix.md); the prose is not inflated relative to the data. The design is also conservative against the novelty claim: every conventional candidate was built on the same interface and charged the same index maintenance, while current B3 was not optimized, as the matrix itself states.

**A3 — the verification is narrower than a superiority or equivalence trial.** No G2 preselection, G3 freeze or G4 held-out paired decision was executed, deliberately. The conclusion is mechanism equivalence with no demonstrated additional verification property. It is explicitly *not* a statistically established timing equivalence ([specs/cache-acceptance-matrix.md:65](../specs/cache-acceptance-matrix.md#L65)), and CPU, RAM and energy were not measured per candidate.

**A4 — the second novelty limb is unestablished rather than refuted.** Proposal §5 requires both an advantage over the strongest equivalent ordinary-cache/revalidation baseline and a verification property beyond prior signed-event and proof-carrying-agent protocols. The first limb fails as a mechanism claim. The second rests on an abstract-level screen plus three focused mechanism sections; full-text review, backward/forward citation search and the broader signed-event search remain the open G5 obligation in [the ledger](../specs/closest-work-screen.md). "No additional verification property has been demonstrated" is supported; "no such property exists in prior work" is not.

**A5 — the project's own claim boundaries are internally consistent.** [README.md](../README.md), [BUILD_PLAN.md](../BUILD_PLAN.md), [docs/project-status.md](project-status.md) and the 11 December client report already state that novelty and superiority are unproven, and the report predates this decision. No client-facing document requires retraction; what changes is only the sharpness of the disposition.

## Disposition recorded by this audit

| Claim | Status after audit |
| --- | --- |
| B3/current reuse is a distinct cache algorithm or adds a verification guarantee beyond an ordinary indexed cache | Refuted locally at mechanism level; no distinct operation, guarantee or output |
| A cost advantage over the strongest ordinary indexed cache | Not established; deliberately untested (G3/G4 not run); no bound either way |
| An additional verification property beyond prior signed-event/proof-carrying protocols | Unestablished; focused screen only, full-text review open |
| Proposal §5 methodological novelty | Unmet as written; the first limb fails, so the gate cannot pass regardless of the second |
| C1, C2, C4 as bounded engineering/experimental contributions | Unchanged by this audit; originality not established for any of them |

Correct wording in external material is "mechanism equivalence established locally; no additional verification property demonstrated". "Novelty is unsupported" is acceptable as a claim-status statement only when its scope is the C3 method; it must not be extended to mean the protocol model, the independent verifier or the private-predicate study have no value. No document may state that a superiority trial was run and lost, because none was run.

## Remaining gaps this audit does not close

- Full-text closest-work review, which is the only limb that could still be refuted or supported.
- Any specified candidate additional verification property. None is currently specified; without one, G2-G5 have no subject.
- AM21/AM22, protected provisioning, distributed recovery, physical acquisition and reasoner-prose accuracy, which are validation requirements independent of novelty.

## Reproduction

```sh
cargo test --locked --offline -p veri-adam-records
cargo test --locked --offline -p veri-adam-records --example cache_screen
python3 -c "import json;print(json.load(open('runs/cache-screen-20261214-attempt02/acceptance.json'))['passed'])"
```

Re-executed on 14 December 2026: 33 records tests pass, the conventional-comparator acceptance test passes, and the analysis figures above are read directly from `runs/cache-screen-20261214-attempt02-analysis.json`.
