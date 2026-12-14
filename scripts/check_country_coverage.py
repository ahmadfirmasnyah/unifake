"""Validate the frozen 193 + 2 country roster and dataset evidence links."""

from collections import Counter
import csv
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parent.parent
TABLE = ROOT / "data/country-coverage.csv"


def main() -> None:
    with TABLE.open(encoding="utf-8", newline="") as source:
        rows = list(csv.DictReader(source))
    counts = Counter(row["un_status"] for row in rows)
    if counts != {"member": 193, "observer": 2}:
        raise SystemExit(f"Invalid UN roster counts: {counts}")
    if {r["iso_alpha2"] for r in rows if r["un_status"] == "observer"} != {"PS", "VA"}:
        raise SystemExit("Observer States must be Palestine and the Holy See.")
    for key, pattern in {
        "iso_alpha2": r"[A-Z]{2}", "iso_alpha3": r"[A-Z]{3}", "m49": r"[0-9]{3}", "country": r"\S.*",
    }.items():
        values = [row[key] for row in rows]
        if len(set(values)) != 195 or not all(re.fullmatch(pattern, v) for v in values):
            raise SystemExit(f"Invalid or duplicate country value: {key}")
    sets = ("person_names", "administrative_hierarchy", "postcode_reference", "geonames_adm2_crosscheck")
    for row in rows:
        for col in sets:
            allowed = {"not_started", "in_progress", "available"}
            if col == "postcode_reference":
                allowed = {"not_started", "in_progress", "reference_join", "official_verified"}
            if row[col] not in allowed:
                raise SystemExit(f"Unknown status: {row['iso_alpha2']} {col}: {row[col]}")
        for col, needed in (
            ("person_provenance", row["person_names"] == "available"),
            ("address_provenance", row["administrative_hierarchy"] == "available" or
             row["postcode_reference"] in {"reference_join", "official_verified"}),
        ):
            value = row[col]
            if needed and (not value or not (TABLE.parent / value).resolve().is_file()):
                raise SystemExit(f"Missing evidence: {row['iso_alpha2']} {col}")
    print("195 unique countries: 193 UN members + Holy See and State of Palestine.")
    for col in sets:
        print(f"{col}: {dict(Counter(row[col] for row in rows))}")


if __name__ == "__main__":
    main()
