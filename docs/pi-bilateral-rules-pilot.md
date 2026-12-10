# Bilateral synthetic rules pilot — 7 December 2026

## Scope and requirements

Partial acceptance evidence for REQ-01/02/03/04/05/06/07/09. No behaviour or approved scope was changed. These are synthetic readings/calibration, local logical workers on each producer and operator-transferred file verification, not physical sensing or a live distributed crew. Original device artifacts supplied by the operator have now been inspected locally and rechecked with the Mac verifier; device execution itself is not remotely attested.

## Evidence reviewed

Archive: `runs/pi-evidence-20261207T165003Z` (internal, contains authorized disclosures). The retained separately selected operator roots and restricted packages are in `runs/from-pi4-rules-20261207T141926Z` and `runs/from-pi5-rules-crossover-20261207T163044Z`. The archive's `review/independent-review.json` records verifier hash/source revision, reports and 189 original-file SHA-256 values; `review/archive-sha256.txt` is the hash inventory. `review/review_archive.py` reproduces checks when invoked from the repository with the archived inputs and built debug verifier. Hashes record the reviewed bytes, not an independently protected long-term timestamp or immutable custody system.

Pi 4's setup commit file and Pi 5's run commit file both identify `b0729fbc7822aeb1ce6162442e62409634166bc3`. Pi 4 setup source status is empty; Pi 5 run source status contains only untracked `incoming/`. These source records do not establish hashes of the exact device executables. Both run inventories identify ARM64 Raspberry Pi hardware and Rust/Cargo 1.98.1.

## Saved-artifact rechecks

A fresh locked/offline Mac debug build completed. All 34 checker invocations matched their expected results (17 per original producer):

- Five private two-reading weighted-fusion proofs accepted.
- Four full-disclosure records verified processing; missing-ballot remained unconfirmed.
- Four historical advisory authorizations verified with live currentness explicitly false.
- One exported audit journal verified against the separately retained latest checkpoint.
- One altered proof and one expired-support request rejected, each with exit 1.

All restricted-export files matched the separately transferred package copies. Trust/checkpoint bytes matched the original producer records. Cross-device terminal reports remain the evidence of checker execution on each Pi; these 34 new invocations are Mac rechecks and supply no new Pi timing measurements.

The missing-ballot private numerical claim is valid while the authenticated crew class is absent and no authorization receipt exists. The four resolved crew classes are NORMAL (weighted-normal, temporal-spike) and ANOMALY (weighted-anomaly, degraded-crew). Both archived tampered-source rounds contain `invalid signature` and no decision record.

## Rejection-test input construction

Both archived corrupted proofs differ from their own original proof only by a single bit in byte zero; all other proof fields are identical. Both archived expiry requests differ from their own original request only in `now_ms`, which equals the earliest fusion observation's capture time plus the trusted evidence TTL. This resolves the uncertainty from the interrupted Python paste. Both input sets independently reject in the Mac checker with exit 1. The earlier Pi 5 expiry transcript omitted its exit status; the later Pi 4 transcript supplied exit 1.

## Resource and inventory observations

| Producer | Whole six-case rules run | Peak RSS | Temperature snapshots | Throttling snapshots |
| --- | --- | --- | --- | --- |
| Pi 4 gateway | 3.31 s | 5,336 KiB | 40.4 to 41.8 degrees C | 0x0 before and after |
| Pi 5 evidra | 2.61 s | 4,688 KiB | 53.8 to 53.2 degrees C | 0x0 before and after |

Both timed processes report zero swaps and exit 0. Both inventories report NTP synchronization, not measured inter-device clock offset. Snapshots do not establish temperature peaks or uninterrupted power stability. These single rules runs contain no model inference and cannot be compared as an algorithmic speedup, a per-proof benchmark, or a resolution of earlier model thermal/timeouts.

## Cache evidence and remaining gates

Both runs show five full checks and 37 signature verifications in each of the ordinary and dependency-cache paths, with zero cache hits. Both paths hash 73,924 input bytes. The dependency path additionally records maintenance (13,410 hashed bytes, 24 link visits, 10 snapshot keys scanned, four expiry claims scanned and four invalidations). These are development counters, not total-time measurements. There is no demonstrated B3 efficiency gain, and these cold runs do not settle the broader comparison.

Remaining work includes matched warm/update/adverse workloads against a competent equivalent indexed ordinary cache; held-out evaluation and prior-work comparison; per-operation/replicated resource measurements; stable on-Pi model feasibility; fresh clock/challenge/peer-head services; persistent protected device keys and recovery; physical SCD40/BH1750 acquisition/calibration plus labelled replay ingestion; and unpublished-input disclosure assessment. Full private temporal/model/governance processing, physical truth, Byzantine tolerance, industrial actuation and research novelty are not established. The static generated `pi_deployment=false` field is retained as original bytes and does not describe whether a synthetic command was executed on a Pi; it must not be used as acquisition or production-deployment evidence.

The earlier client DOCX is a historical snapshot preceding this artifact review. See `specs/requirements-traceability.md` for source authority and project boundaries.
