# Pi 5 synthetic pilot test04 — 3 December 2026

This is a transcription of terminal results supplied by the user in this conversation, not independent inspection of the Pi or its original signed artifacts. Preserve `runs/pi5-test04` and `runs/measurements/pi5-test04-*` on the Pi. No runtime, policy or fixture was changed in response to these results.

## Requirement scope and evidence

REQ-01/02/03/04/06/07/09 have partial device execution evidence: actual local llama.cpp Decision Agent responses, independently checked signed records/private weighted-fusion claims and durable advisory authorizations were reported for three synthetic cases. This is not physical sensor validation, proof of the full private agent process, completed six-case acceptance, or evidence of REQ-08 efficiency/novelty.

The setup uses Pi 5 `evidra`, 4 GB RAM, CPU-only llama.cpp and the declared Qwen3 0.6B Q4_K_M candidate. The earlier setup checkout was reported as `b0729fbc7822aeb1ce6162442e62409634166bc3`; the saved run commit/model preparation/checksum artifacts have not been inspected here. The user replaced the adapter after earlier undervoltage and recovered server access. No new purchase is recorded.

| Case | Reported inference duration | Outcome |
| --- | --- | --- |
| weighted-normal | 27.5122670369999 s | One response, no repair/error; public verification, private fusion verification and durable authorization reported |
| weighted-anomaly | 28.415495835 s | One response, no repair/error; public verification, private fusion verification and durable authorization reported |
| temporal-spike | 28.866829945999825 s | One response, no repair/error; public verification, private fusion verification and durable authorization reported |
| degraded-crew | No completed response reported | `timed_out`; `reasoner_exhausted_event_budget`; `agent reply missing before deadline`; no authorization |
| missing-ballot | No completed response reported | Same reasoner timeout; no authorization; the intended quorum refusal was not reached |
| tampered-source | No inference reported | `invalid signature`; no authorization, as intended |

The degraded case does not yet demonstrate permitted degraded-crew completion. The missing-ballot case demonstrates deadline withholding, not isolated quorum rejection. The final three false private-proof booleans do not show a failed proof verification: no proof was produced/checked on those paths.

## Timing and resource limits

Agent command wall time was 2:27.26, user CPU 2.57 s, system CPU 0.53 s, reported CPU 2%, maximum RSS 26,528 KiB (about 25.9 MiB), process swaps 0, exit 0. These describe the timed agent command/process tree and exclude the separately running model server. They do not establish total model RAM, total CPU utilization, total network traffic or system-wide absence of swap pressure. Exit 0 means reports were produced, not universal case acceptance.

Before the run: 56.0°C, `throttled=0x0`. After inventory: 68.1°C, `throttled=0xe0000`; another post-run reading was 69.2°C. The newly set historical flags report frequency capping, throttling and a soft-temperature-limit event during the observation interval, with no current low-bit flags or undervoltage flags in that reading. These snapshots neither locate the peak nor prove that heat alone caused the model timeouts. Model inference is demonstrably near the unchanged 30-second shared event budget, leaving little room for signing, checking, proof and recording work.

Some inner stage/checker reason strings still describe the earlier component boundary as awaiting/unimplemented durable release. Outer authorization receipts and journal evidence are separate; those strings must not be interpreted as proof that the connected audit gate is absent. Preserve the existing signed bytes rather than rewriting their diagnostics.

## Next acceptance work

1. Retain the original run, model preparation, full authorized records, proof reports, audit journal/checkpoint, authorization receipts and before/after/process measurements. Recheck serialized evidence independently, including receipt membership and rollback-pin limitations.
2. Collect server CPU/RSS and actual response usage/timings (prompt processing versus generation), plus runtime/model/project identities. Agent-only process measurements are insufficient.
3. Establish stable thermal conditions with available airflow/cooling before repeatable timing claims. Keep the new adapter and record its actual rating. Historical flags persist; compare a documented baseline rather than erasing the result.
4. Repeat the same six cases in a fresh directory under recorded settings. Compare thread/runtime choices only as declared exploratory configurations at the same decision/verification semantics. Do not extend the deadline, lower quorum, drop required context or count deterministic fallback as successful model inference.
5. Only after diagnosing device feasibility, proceed with Pi 4 independent file checks, authenticated semantic-history device testing and actual sensor/labeled-dataset ingestion. Persistent device/peer/recovery and confirmatory research gates remain open.

No approved policy deviation or client acceptance is inferred from this pilot. The current purchase scope is unchanged.
