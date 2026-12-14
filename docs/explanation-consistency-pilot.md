# Explanation consistency experiment — 14 December 2026

The user authorized an explanation-consistency check, a prompt refinement and separate tests after contradictory Pi 5 explanations were found. This supports partial REQ-03/04/09 evaluation, not a change to the ADAM decision or private-proof statement. The seven-field output, complete context/history, model recommendation independence, 30-second deadline, quorum, proof, recording and authorization policy remain unchanged. Existing signed artifacts and frozen v1 bundle are preserved. No Git/GitHub mutation was performed.

## Implemented behaviour

`scripts/explanation_consistency.py` audits explicit literal comparisons, current-field comparisons (including half-of references), and labeled quoted fused/dispersion/threshold numbers against the supplied engine context using Decimal arithmetic. False comparisons and misquoted values produce review issues. Unsupported phrasing, negation, hypothetical/history statements, units, temporal claims, severity and policy interpretation are not certified. The module does not authenticate context or recompute fusion. Its statuses distinguish not-reviewable/no-supported-claims/no-detected-contradiction/contradiction-detected. No status certifies prose truth.

`VERI_ADAM_EXPLANATION_REVIEW=1` opts the shared adapter into an arithmetic-reference prompt and adds the limited review to response metadata. Actual model output is retained verbatim, including errors. Without the flag, the prior prompt remains the default. The model can still disagree with fusion; no recommendation, confidence, action or human-review flag is rewritten. Rust retains existing repair/fallback/governance ownership. A contradictory explanation is flagged for operator review; there is no new automatic authorization veto or claim that previously issued receipts were revoked.

The updated monitored runner takes `--explanation-review`, pins both adapter and checker hashes and records the prompt variant. It explicitly clears inherited experiment flags when baseline mode is selected. Existing tested native decoder/build report is reused. `scripts/install_explanation_review.py` refuses unknown source edits, backs up the installed adapter into a fresh evidence directory, and copies only the adapter/checker. A separate checksummed transfer bundle is `runs/pi5-explanation-review-v1`; the old decoder bundle and old archives are untouched.

## Validation and adverse result

All 27 Python tests passed (11 new numerical/adapter/installer tests plus 16 compact/runtime/history regressions). Packaged new tests also pass independently: see `runs/explanation-review-local-20261214/bundle-tests.txt`. Cases cover values below, equal to and above thresholds, another threshold, fractional comparisons, wrong dispersion, unsupported/historical text, unchanged contexts/raw replies/schema/budget, recommendation independence, unknown-edit refusal and original-adapter backup.

A real CPU-only Mac smoke test ran four fresh prompt-only fixtures: fused 799/800/801 at threshold 800 and fused 1010 at threshold 1000, all with dispersion 20. Each pair of synthetic readings is fused-10/fused+40 with 0.8/0.2 weights (20 ppm population dispersion). These are isolated prompt tests without authenticated evidence, crew votes, proofs or release. Native server is installed b1b770d90 with ordinary schema decoding, not the compact patch. It uses the existing 522,640,096-byte Mac GGUF SHA-256 `7f4030143c1c477224c5434f8272c662a8b042079a0a584f0a27a1684fe2e1fa`, not the Pi GGUF. No Pi or matched-decoder performance claim follows.

All four actual responses completed, but the prompt did not solve reliability. Equal-threshold prose subsequently says it exceeds the threshold and invents a health/safety conclusion; the other-threshold reply says dispersion 20 exceeds half of 1010. Other replies contain unsupported numerator/weight, temporal or severity interpretations. The checker was extended after observing those explicit comparisons; the post-hoc findings are regression evidence, not held-out accuracy. It detects contradictions in two of these four replies while remaining unable to certify the others. Original metadata/raw replies remain unchanged. Detailed adverse findings and limits are in `runs/explanation-review-local-20261214/report.json` and `posthoc-review.json`.

The new derived audit also flags errors in the existing Pi archives but misses unsupported wording such as “within” in places. It is a review aid, not a general natural-language verifier. The refined prompt is an experimental candidate and has not been promoted as an accurate reasoner. No real Pi run of this revision, new cross-device verification or reliable model-explanation milestone is complete.

## Pi trial commands

First finish/save any remaining unchanged baseline repetitions. Installing this adapter changes its file hash, so the frozen v1 runner will refuse it afterwards. Retain the installer backup; do not overwrite the original v1 bundle. The following is a diagnostic trial of the new prompt/checker, not an accuracy fix or authorized actuation.

On the Mac:

```sh
cd /Users/greatadams/Desktop/dev/verifiableA
rsync -av runs/pi5-explanation-review-v1 \
  ben@evidra.local:Documents/verifiable-ADAM/runs/
```

On Pi 5, run each step in order and stop on checksum/test/installation failure:

```sh
cd "$HOME/Documents/verifiable-ADAM"
BUNDLE=runs/pi5-explanation-review-v1
(cd "$BUNDLE" && sha256sum -c SHA256SUMS)
python3 -B -m unittest discover -s "$BUNDLE/scripts" \
  -p test_explanation_consistency.py -v

NAME="pi5-explanation-trial-$(date -u +%Y%m%dT%H%M%SZ)"
python3 "$BUNDLE/scripts/install_explanation_review.py" \
  --evidence-dir "runs/setup-$NAME"

vcgencmd measure_temp
vcgencmd get_throttled
ps -C llama-server -o pid,etime,rss,args
```

Use the same fan arrangement, approximately 43–46 C starting temperature and flags 0x0; port 8081 must be free. The runner owns its server. Do not extend deadlines to obtain successful responses.

```sh
python3 "$BUNDLE/scripts/run_pi_compact_pilot.py" \
  --build-report runs/setup-compact-decoder-20261211-01/build-report.json \
  --explanation-review \
  --run "runs/$NAME" \
  --measurements "runs/measurements/$NAME"
RUN_EXIT=$?
printf 'Runner exit: %s\nRun: %s\n' "$RUN_EXIT" "$NAME"

python3 "$BUNDLE/scripts/explanation_consistency.py" \
  --run "runs/$NAME" \
  --output "runs/measurements/$NAME/explanation-review.json"
REVIEW_EXIT=$?
printf 'Review exit: %s\nRun: %s\n' "$REVIEW_EXIT" "$NAME"
```

Audit exit 1 means detected numerical contradictions; retain the report and original run. Exit 0 means the review completed without detected contradictions, not verified prose. Operational errors also require inspection. Runner exit 0 and `reports_produced` do not establish scenario acceptance. Record case outcomes, raw responses, proof/receipt/journal checks, deadlines and resources independently. Added prompt tokens may cause deadline failures; retain them as experimental results.

Copy back on the Mac using the exact NAME printed by the Pi:

```sh
NAME="PASTE-THE-ACTUAL-RUN-NAME"
ARCHIVE="runs/${NAME}-review"
mkdir -p "$ARCHIVE/run" "$ARCHIVE/measurements" "$ARCHIVE/setup"
rsync -av "ben@evidra.local:Documents/verifiable-ADAM/runs/$NAME/" "$ARCHIVE/run/"
rsync -av "ben@evidra.local:Documents/verifiable-ADAM/runs/measurements/$NAME/" "$ARCHIVE/measurements/"
rsync -av "ben@evidra.local:Documents/verifiable-ADAM/runs/setup-$NAME/" "$ARCHIVE/setup/"
```

Next gates: finish the baseline series, independently inspect the trial evidence, and choose a stronger model or a separately specified explanation/review policy if reliability remains inadequate. No safety, full-private-process, physical-sensing or novelty claim is made.
