#!/usr/bin/env python3
"""Prepare exposed v2 development checks from an archived actual actor run.

Expected classes/outcomes below are declared from the reviewed scenarios, never
copied from checker output. This generator does not create held-out evidence.
"""
import argparse
import copy
import hashlib
import json
from pathlib import Path


def prepare(source):
    trust = json.loads((source / "trust.json").read_text())
    cases, steps = {}, []

    def load(name):
        folder = source / name
        return dict(record=json.loads((folder / "record.json").read_text()),
                    disclosure=json.loads((folder / "authorized-disclosure.json").read_text()),
                    trust=copy.deepcopy(trust),
                    request=json.loads((folder / "request.json").read_text()))

    def step(name, case, outcome="verified_current_awaiting_recording", fusion="NORMAL",
             crew="NORMAL", *, family="stable", reset=False, invalidated=()):
        cases[name] = copy.deepcopy(case)
        steps.append(dict(name=name, family=family, case=name, reset=reset,
                          expected=dict(outcome=outcome, fusion=fusion, crew=crew,
                                        private_proof_verified=False, action_released=False),
                          expected_invalidated_cases=list(invalidated)))

    normal = load("weighted-normal")
    step("cold", normal)
    step("warm", normal)
    large = copy.deepcopy(normal)
    large["request"]["heads"].update({f"unrelated-{i}": "ab" * 32 for i in range(128)})
    step("unrelated-large-snapshot", large, family="unrelated")
    step("stable-large-snapshot", large, family="stable")
    replaced = copy.deepcopy(large)
    replaced["request"]["heads"]["sensor-a"] = "cd" * 32
    step("support-replaced", replaced, "unconfirmed", None, None,
         family="replacement", invalidated=["cold"])
    step("support-restored", normal, family="replacement")
    dropout = copy.deepcopy(normal)
    dropout["request"]["heads"].clear()
    step("partition", dropout, "unconfirmed", None, None, family="dropout", invalidated=["cold"])
    step("restored-after-partition", normal, family="dropout")
    expired = copy.deepcopy(normal)
    obs = [o["payload"] for o in normal["record"]["observations"] if o["payload"]["purpose"] == "fusion"]
    expiry = min(o["captured_at_ms"] + trust["policy"]["evidence_ttl_ms"] for o in obs)
    expired["request"]["now_ms"] = expiry - 1
    step("before-exact-expiry", expired, family="expiry")
    expired["request"]["now_ms"] = expiry
    step("exact-expiry", expired, "unconfirmed", None, None, family="expiry", invalidated=["cold"])
    historical = copy.deepcopy(expired)
    historical["request"]["current"] = False
    step("historical-after-expiry", historical, "verified_historical_awaiting_recording", family="history")
    step("restart-cold", normal, family="restart", reset=True)
    policy = copy.deepcopy(normal)
    policy["trust"]["policy"]["threshold_ppm"] += 1
    step("policy-content-without-version", policy, "rejected", None, None,
         family="configuration", invalidated=["cold"])
    step("restore-policy", normal, family="configuration")
    calibration = copy.deepcopy(normal)
    calibration["trust"]["calibration"]["provenance"] += " changed"
    step("calibration-content", calibration, "rejected", None, None,
         family="configuration", invalidated=["cold"])
    step("restore-calibration", normal, family="configuration")
    revoked = copy.deepcopy(normal)
    revoked["trust"]["registry"]["members"][0]["revoked"] = True
    step("registry-revocation", revoked, "rejected", None, None,
         family="configuration", invalidated=["cold"])
    step("restore-registry", normal, family="configuration")
    bad = copy.deepcopy(normal)
    bad["record"]["ballots"][0]["signature"] = "00" * 64
    step("forged-ballot", bad, "rejected", None, None, family="attack")
    bad = copy.deepcopy(normal)
    bad["request"]["context"]["event_id"] = "different-event"
    step("cross-event", bad, "rejected", None, None, family="attack")
    bad = copy.deepcopy(normal)
    bad["disclosure"]["openings"][0]["co2_ppm"] += 1
    step("altered-opening", bad, "rejected", None, None, family="attack")
    bad = copy.deepcopy(normal)
    bad["record"]["ballots"].append(copy.deepcopy(bad["record"]["ballots"][0]))
    step("duplicate-ballot", bad, "rejected", None, None, family="attack")
    for name, fusion, crew in [("weighted-anomaly", "ANOMALY", "ANOMALY"),
                                ("temporal-spike", "NORMAL", "NORMAL"),
                                ("degraded-crew", "ANOMALY", "ANOMALY"),
                                ("missing-ballot", None, None)]:
        case = load(name)
        step(name, case, "unconfirmed" if crew is None else "verified_current_awaiting_recording",
             fusion, crew, family="actual-actor-cases", reset=True)
        step(name + "-repeat", case, "unconfirmed" if crew is None else "verified_current_awaiting_recording",
             fusion, crew, family="actual-actor-cases")
    return dict(schema_version=1, evidence_kind="exposed-development-replay", capacity=4,
                cases=cases, steps=steps)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("new_output", type=Path)
    args = parser.parse_args()
    workload = prepare(args.source)
    # Exclusive output creation preserves original records and previous attempts.
    args.new_output.mkdir(parents=True, exist_ok=False)
    raw = (json.dumps(workload, indent=2) + "\n").encode()
    (args.new_output / "workload.json").write_bytes(raw)
    manifest = dict(evidence_kind="exposed-development-replay", source=str(args.source.resolve()),
                    workload_sha256=hashlib.sha256(raw).hexdigest(),
                    expected_outcomes="hand-declared in scripts/prepare_matched_cache.py; not generated by the verifier",
                    source_hashes={str(p.relative_to(args.source)): hashlib.sha256(p.read_bytes()).hexdigest()
                                   for p in sorted(args.source.rglob("*.json"))})
    (args.new_output / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print(args.new_output / "workload.json")


if __name__ == "__main__":
    main()
