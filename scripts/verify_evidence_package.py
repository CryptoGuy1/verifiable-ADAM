import argparse
import csv
import hashlib
import json
import re
from pathlib import Path


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def verify(root, source=None):
    rows = list(csv.DictReader((root / "evidence/inventory.tsv").open(), delimiter="\t"))
    assert len({r["original_path"] for r in rows}) == len(rows), "duplicate original path"
    published = set()
    for row in rows:
        original = Path(row["original_path"])
        assert not original.is_absolute() and ".." not in original.parts, original
        assert row["status"] in ("published-original", "withheld"), row
        assert bool(row["published_path"]) == (row["status"] == "published-original"), row
        if row["published_path"]:
            relative = Path(row["published_path"])
            assert relative == Path("evidence/raw") / original, relative
            path = root / relative
            assert not path.is_symlink(), relative
            assert path.stat().st_size == int(row["bytes"]), relative
            assert digest(path) == row["sha256"], relative
            published.add(path)
            if path.suffix in (".json", ".jsonl"):
                docs = [json.loads(s) for s in path.read_text().splitlines() if s.strip()] if path.suffix == ".jsonl" else [json.loads(path.read_text())]
                for doc in docs:
                    check_disclosure(doc, relative)
        if source:
            path = source / original
            assert path.stat().st_size == int(row["bytes"]), original
            assert digest(path) == row["sha256"], original
    actual = {p for p in (root / "evidence/raw").rglob("*") if p.is_file()}
    assert actual == published, "unlisted or missing raw file"
    provenance = json.loads((root / "evidence/provenance.json").read_text())
    for item in provenance["unchanged_document_copies"]:
        assert digest(root / item["published_path"]) == item["sha256"], item
    links = 0
    for path in [root / "evidence/README.md", root / "specs/novelty-candidate-v1.md", root / "specs/novelty-screen-v1.md"]:
        for target in re.findall(r"\]\(([^)]+)\)", path.read_text()):
            if "://" in target or target.startswith("#"):
                continue
            name, _, anchor = target.partition("#")
            resolved = (path.parent / name).resolve()
            assert resolved.is_relative_to(root), target
            assert resolved.exists(), (path, target)
            if anchor.startswith("L") and anchor[1:].isdigit():
                assert int(anchor[1:]) <= len(resolved.read_text().splitlines()), target
            links += 1
    print(f"OK: {len(rows)} inventoried; {len(published)} unchanged raw originals; {len(rows) - len(published)} withheld; {links} local links")
    if source:
        print(f"OK: all {len(rows)} retained originals match inventory")


def check_disclosure(value, path):
    forbidden = {
        "co2_ppm", "openings", "blinding", "trace_salt", "reasoner_salt",
        "weighted_sum", "fused_ppm", "dispersion_ppm", "unquantized_fused_ppm",
        "quantization_delta_ppm",
    }
    if isinstance(value, dict):
        assert not forbidden.intersection(value), f"internal disclosure field: {path}"
        for item in value.values():
            check_disclosure(item, path)
    elif isinstance(value, list):
        for item in value:
            check_disclosure(item, path)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="Check the bounded evidence publication, without running experiments.")
    parser.add_argument("--source", type=Path, help="Optional original checkout, including retained ignored runs")
    args = parser.parse_args()
    verify(Path(__file__).resolve().parents[1], args.source)
