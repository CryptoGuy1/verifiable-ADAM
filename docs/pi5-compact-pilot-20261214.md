# Pi 5 compact decoder pilot archive review — 14 December 2026

## Scope and evidence

Partial pilot evidence for REQ-01/02/03/04/06/07/09. The operator supplied the native build/test output and copied the original files into `runs/pi5-compact-review-20261214-01`. The run/setup/measurement names contain 20261211 because the commands were prepared on that date; the actual inventory/resource timestamps are 14 December 2026. This is a synthetic, no-history local-actor model run, not physical acquisition, a distributed crew or remote-attested device execution. No behavioural deviation was approved or introduced.

The original archive is preserved. `review/independent-review.json` records all checker results, formatting observations, timings, provenance consistency and limits. `review/archive-sha256.txt` hashes 101 original files, and `review/review_archive.py` reproduces this local review from the repository. Those hashes document reviewed bytes, not immutable custody or an independent timestamp service.

## Acceptance evidence

A fresh locked/offline Mac CLI build completed. All 15 serialized checker invocations matched their expected outcomes:

- Five full-disclosure checks: four verified processing and missing-ballot unconfirmed.
- Five private weighted-fusion claims accepted; missing-ballot has no authenticated crew class.
- Four historical advisory authorization receipts verified with live currentness and full private processing explicitly false.
- One exported journal verified against the supplied latest checkpoint.

Exported records, proofs, replay requests, private reports, issued receipts and journal bytes match the corresponding originals. Missing-ballot has no authorization receipt. Tampered-source has invalid signature and no decision record. Each of the five model-dependent cases contains one completed actual response, no format-repair attempt and no inference error. Actual response inspection confirms all seven fields and no formatting whitespace outside strings in all five replies. String text was not edited or minified after generation.

The native Pi build report and copied logs show 25 default-mode cases and 25 compact-mode cases with zero failures, plus the three upstream grammar/schema regressions. Build reports agree across setup and measurements, source converter hash matches the prepared patch, and recorded adapter hashes match reviewed source. Model preparation identifies the exact 396,705,472-byte Pi candidate (SHA-256 ac2d97712095a558e31573f62f466a3f9d93990898b0ec79d7c974c1780d524a). Native source revision is b1b770d90d94cad9e9ea5b993bdbc383a522fb28 with the opt-in source patch. The application remains b0729fbc7822aeb1ce6162442e62409634166bc3 plus the recorded two-file prompt refinement. ARM executable/library hashes were checked by the operator runner and recorded, but the ARM binaries were not copied for independent hashing in this review. This is consistent provenance evidence, not runtime attestation.

## Case outcomes and timing limits

| Case | Actual inference wall time | Signed authorization time after event start | Remaining budget at that signed timestamp | Outcome |
| --- | --- | --- | --- | --- |
| weighted-normal | 28.821 s | 29.384 s | 0.616 s | Verified processing, private proof and historical authorization |
| weighted-anomaly | 25.618 s | 26.181 s | 3.819 s | Verified processing, private proof and historical authorization |
| temporal-spike | 24.176 s | 24.743 s | 5.257 s | Verified processing, private proof and historical authorization |
| degraded-crew | 28.891 s | 29.472 s | 0.528 s | Verified processing, private proof and historical authorization |
| missing-ballot | 27.384 s | None | Not applicable | Actual model reply; fixed eligible quorum not reached; no authorization |
| tampered-source | No inference | None | Not applicable | Invalid signature; withheld before decision |

The authorization payload timestamp is taken before signing finishes. These remaining-budget figures are therefore **not exact final-completion margins**. The existing runtime separately checks completion/expiry after signing before returning a receipt. Normal and degraded-crew have little recorded budget remaining; repeatability and tolerance to load remain unestablished. Do not extend the 30-second deadline, weaken quorum or shorten required substantive evidence to force completion. This single observed four-authorized/two-withheld run is not a controlled causal estimate of decoder benefit.

Saved requests use synthetic epoch/replay time. Historical authorization verification does not establish a fresh advisory now. The supplied trust/checkpoint records define the review baseline; a checkpoint beside a producer log does not demonstrate protected independent rollback-pin custody. This compact model package has been rechecked on the Mac, not newly cross-checked on Pi 4; earlier bilateral device checks used separate rules runs.

## Resource observations

There are 69 resource samples, from 12:03:47 to 12:06:05 UTC on 14 December. Sampled temperature spans 45.5–71.9 degrees C; every sampled throttling value is 0x0, with ARM clocks approximately 2.4 GHz. Before/after inventory temperatures are 46.1/62.6 degrees C and flags 0x0/0x0. NTP is reported synchronized, not a measured cross-device offset. Samples do not establish unsampled peaks or continuous stability.

Timed agent command: 2m18.31s elapsed, user 3.07s, system 0.29s, peak RSS 26,528 KiB, zero swaps, exit 0. Timed server lifetime: 2m21.59s, user 307.84s, system 0.50s, peak RSS 1,859,536 KiB (about 1.77 GiB), zero swaps, exit 0. The agents' low RSS/CPU excludes the separately measured model server; server lifetime includes startup and non-inference work, not just event latency. System memory samples and zero swaps do not validate energy use or absence of pressure under other workloads.

## Numerical explanation reliability remains incomplete

The anomaly response correctly quotes fused 820 ppm but incorrectly quotes dispersion as 16 ppm; the registered dispersion is 160 ppm. The degraded-crew explanation says 890 ppm is “within” a threshold of 800 ppm, despite classifying ANOMALY. Several parenthetical half-concentration references are ambiguous and cannot support an accuracy claim. Cryptographic fusion validity, authentic ballots and ordinary governance do not certify free-text truth. Authorization here is a synthetic advisory receipt, not sensor accuracy, safety advice or physical actuation. Original signed text is preserved; these errors are not silently corrected.

## Milestone position and next gates

The compact decoder has now produced five genuinely compact replies on the exact Pi candidate, and one complete synthetic scenario run has the intended four authorizations and two refusals with serialized evidence rechecked. This advances partial device feasibility; it does not establish repeatable model accuracy, full private-process assurance, matched baseline efficiency, physical validation, complete secure peer/recovery services or novelty. Follow-up work is to repeat this fixed configuration under declared conditions, evaluate numerical explanations with an independent rubric, retain independent trusted roots before checking on Pi 4, and continue the secure-service/physical/matched-evaluation gates in the traceability register. The previous client DOCX dated 11 December remains an unchanged historical snapshot.
