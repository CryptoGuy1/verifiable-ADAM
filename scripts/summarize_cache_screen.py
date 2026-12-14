#!/usr/bin/env python3
"""Summarize all local screen cells; retain adverse directions and no significance claim."""
import argparse
import hashlib
import json
import statistics
from pathlib import Path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("screen", type=Path)
    parser.add_argument("new_report", type=Path)
    args = parser.parse_args()
    rows = [json.loads(line) for line in (args.screen / "cells.jsonl").read_text().splitlines()]
    raw = json.loads((args.screen / "summary.json").read_text())
    acceptance = json.loads((args.screen / "acceptance.json").read_text())
    publication_path = args.screen / "publication.json"
    publication = json.loads(publication_path.read_text()) if publication_path.exists() else None
    candidates = {}
    cell_results = []
    for row in rows:
        measured = row["measured_before_audit"]["candidates"]
        initial = {c["name"]: c for c in row.get("after_admission", {}).get("candidates", [])}
        totals = {c["name"]: c["timing"]["query_ns"] + c["timing"]["update_ns"] for c in measured}
        base = totals["current_b3_equals_ordinary_indexed"]
        cell_results.append(dict(cell=row["cell"], passed=row["full_acceptance_report"]["passed"],
                                 elapsed_ns_including_admission=totals))
        for c in measured:
            name = c["name"]
            entry = candidates.setdefault(name, dict(ratios=[], total_ns=0, faster_cells=0,
                                                    slower_cells=0, full_checks=0, signatures_verified=0,
                                                    positive_signature_hits=0, signature_hash_bytes=0,
                                                    expiry_scans=0, expiry_queue_pops=0, worst_adverse=None,
                                                    peak_signature_entries=0))
            ratio = totals[name] / base
            entry["ratios"].append(ratio)
            entry["total_ns"] += totals[name]
            entry["faster_cells"] += totals[name] < base
            entry["slower_cells"] += totals[name] > base
            entry["full_checks"] += c["cache_work"]["full_checks"]
            entry["signatures_verified"] += c["cache_work"]["signatures_verified"]
            entry["positive_signature_hits"] += c["signature_cache_hits_bytes_entries"][0]
            entry["signature_hash_bytes"] += c["signature_cache_hits_bytes_entries"][1]
            entry["peak_signature_entries"] = max(entry["peak_signature_entries"], c["signature_cache_hits_bytes_entries"][2])
            entry["expiry_scans"] += c["index_work"]["expiry_claims_scanned"]
            entry["expiry_queue_pops"] += c["index_work"]["expiry_queue_pops"]
            if entry["worst_adverse"] is None or ratio > entry["worst_adverse"]["ratio"]:
                entry["worst_adverse"] = dict(ratio=ratio, cell=row["cell"], claims=row["claims"],
                                             unrelated_heads=row["unrelated_heads"], fraction=row["requested_changed_fraction"],
                                             queries=row["queries"], updates=row["updates"], capacity=row["capacity_name"])
            if initial:
                start = initial[name]["timing"]
                steady = totals[name] - start["query_ns"] - start["update_ns"]
                entry["declared_mix_ns_excluding_admission"] = entry.get("declared_mix_ns_excluding_admission", 0) + steady
    for entry in candidates.values():
        ratios = entry.pop("ratios")
        entry["median_cell_ratio"] = statistics.median(ratios)
        entry["best_cell_ratio"] = min(ratios)
        entry["worst_cell_ratio"] = max(ratios)
    report = dict(screen=str(args.screen), original_all_passed=raw["all_passed"],
                  cache_matrix_passed=all(r["full_acceptance_report"]["passed"] for r in rows) and len(rows) == 324,
                  local_acceptance_passed=acceptance["passed"],
                  original_publication_passed=publication["passed"] if publication else None,
                  cell_count=len(rows),
                  candidates=candidates, cells=cell_results,
                  inference="No significance, universal winner, deployment advantage or distinct contribution is established.",
                  timing_limits="One exposed local factorial screen; elapsed times include content hashing, admissions, maintenance and lookups. CPU/RAM/energy not measured per candidate. Noise and different signature-cache memory are retained, not controlled away.",
                  stop_decision="No new Pi runs for cache-novelty validation: current B3 remains a conventional indexed cache; no distinct verification property or algorithm has been identified.",
                  files_sha256={str(p.relative_to(args.screen)): hashlib.sha256(p.read_bytes()).hexdigest()
                                for p in sorted(args.screen.rglob("*")) if p.is_file()})
    with args.new_report.open("x") as stream:
        json.dump(report, stream, indent=2)
        stream.write("\n")
    print(json.dumps({"original_all_passed": report["original_all_passed"],
                      "cache_matrix_passed": report["cache_matrix_passed"],
                      "cells": len(rows), "candidates": candidates}, indent=2))


if __name__ == "__main__":
    main()
