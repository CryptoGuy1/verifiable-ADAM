# Reproduce a recorded one-event private check

Use the **internal case directory** from a new synthetic `adam-agent-run`, not `private-export/`. The replay command reads saved inputs and runs the existing private checker again. It does not rerun the producer, access openings, consult live sources, write the journal or authorize an action.

```sh
cargo run --locked --offline -- adam-agent-run runs/NEW rules
cargo run --locked --offline -- adam-private-replay runs/NEW/weighted-normal
```

Use a new output directory for the first command. The second command can be repeated without changing that run.

| Exit | Interpretation |
| --- | --- |
| 0 | `exact_replay_matches: true` and a matching **acceptance** in `result`. |
| 1 | `exact_replay_matches: true` and a matching **refusal** in `result`. A reproduced refusal is not a successful proof check. |
| 2 | No match established. Inspect the diagnostic for unavailable input, an unsupported version, inconsistent files, or a different result. |

An acceptance applies only to the saved mode and snapshot. It is not evidence of fresh support now, private verification of all decision processing, or advisory authorization.

## Which request?

`request.json` is the original request used for the disclosed checks and proof generation. The private checker receives a clone with an adjusted `now_ms`. The synthetic round clock starts at the event's supplied start time and adds local monotonic progress. The base sample precedes the disclosed checks. A separate interval starts just before proving and is sampled after cloning, in whole milliseconds. The checker receives the base time plus that interval, saturating at the integer maximum. This is not an independent clock observation, does not include all intervening work and does not refresh the source heads.

At the exclusive expiry boundary a current check can refuse even when `adam-private-check` using the earlier base accepts. That is a different query. Legacy packages without the extra file remain usable for caller-specified checks, but **exact replay is unavailable**. Do not infer a missing timestamp from a verdict or substitute the base.

## Internal `private-check.json`, schema version 1

The [capture and replay code](../crates/cli/src/authenticated/private_capture.rs) writes a separate unsigned JSON object when the case is saved. It does not change signed formats or the [restricted export](../crates/cli/src/authenticated.rs). Keep the capture and diagnostics internal.

| Field | Meaning |
| --- | --- |
| `schema_version`, `context` | Integer `1` and event ID, session ID, location ID, nonce and event start. |
| `trust_id` | ID of the typed run-level `../trust.json` (`trust`). |
| `record_id`, `proof_id`, `base_request_id` | IDs of `record.json`, `private-proof.json` and `request.json` in the case directory (`record`, `private-proof`, `request`); null if absent. |
| `attempt_id` | ID of the complete `attempt` object (`private-check-attempt-v1`). |
| `attempt.stage` | `checked`, `proof_unavailable` or `not_run`. The last two contain only the stage and actual `reason`, not a private request, clock or result. |
| `attempt.request` | For `checked`: exact context, `current` flag (false means historical), `now_ms` argument and `heads` source-to-observation map. |
| `attempt.clock` | For `checked`: an object with a single millisecond delta, `synthetic_round_base_plus_proof_elapsed_ms` for the connected run or `controlled_base_plus_supplied_ms` for controlled fixtures. |
| `attempt.result` | For `checked`: the full report, including reason, acceptance, fusion verification, optional crew classification, full-processing and release flags. Must match `private-verification.json`. |

IDs use [`canonical::id`](../crates/records/src/canonical.rs) with the domains in parentheses, not hashes of JSON file bytes. Replay checks the associations and base-to-private transformation, invokes the checker on `attempt.request`, then compares the entire result. These checks detect inconsistent copies, not coordinated rewrites of an unsigned run. Case files and journal entries are not an atomic transaction; interrupted saves may be incomplete.

## Implementation coverage

This is a reproduction aid for the [connected weighted runtime](../specs/weighted-agent-runtime.md), not a change to the [requirements](../specs/requirements-traceability.md) or the separate two-event warrant.

* REQ-02/03/05: the [fixed-clock tests](../crates/cli/src/authenticated/private_capture/tests.rs) preserve the signed record and test exact support, the last valid millisecond, expiry and later refusal, missing/replaced heads, historical mode and mismatched files.
* REQ-06/07/10: the [connected command test](../crates/cli/tests/commands.rs) checks actual results, separate internal capture, non-execution and withholding. A valid private weighted-class result can coexist with unresolved ballots and no authorization. The unchanged recording, governance, currentness and deadline gates still apply.
