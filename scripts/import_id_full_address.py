#!/usr/bin/env python3
"""Pack the pinned Indonesian four-level directory and its postcode join."""

from __future__ import annotations

import argparse
from collections import Counter
from hashlib import file_digest, sha256
import json
from pathlib import Path
import re
import struct
import subprocess
import unicodedata

ROOT = Path(__file__).resolve().parent.parent
DEST = ROOT / "crates/unifake/data/id_ID/full_address"
SOURCE_HASHES = (
    "c4c3396d9380d4edee072af1d9dff83573b574d7cd00a6562cf82e200e954031",
    "29e89d294704af6b7fcdd4f3f23a2304988bde86688b878a4d8b5bbed6436d63",
    "4a40e41cc2be515ca5b88df17a91e3f7ac6161ce7326a9fd38691753efa6b3fd",
)
COUNTS = (38, 514, 7_285, 83_762)
PART_WIDTHS = (2, 2, 2, 4)
VILLAGE_CHUNK = 25_000
NAME_CHUNK_MAX = 240_000
ROW_PATTERN = re.compile(r"^\('([0-9.]+)','((?:[^'\\]|'')*)'\)[,;]\s*$")
SUMMARY_PATTERN = re.compile(
    r"^\s*\d+\s+(\d\d)\s+([A-Za-z ].+?)\s{2,}(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s+([0-9.]+)\s+"
)


def require(test: bool, message: str) -> None:
    if not test:
        raise SystemExit(message)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory_sql", type=Path)
    parser.add_argument("postcode_json", type=Path)
    parser.add_argument("official_decree_pdf", type=Path)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    for path, expected in zip(
        (args.directory_sql, args.postcode_json, args.official_decree_pdf), SOURCE_HASHES, strict=True
    ):
        with path.open("rb") as source:
            require(file_digest(source, sha256).hexdigest() == expected, f"Unreviewed snapshot: {path.name}")

    levels: list[dict[str, str]] = [{}, {}, {}, {}]
    for line in args.directory_sql.read_text(encoding="utf-8").splitlines():
        if not line.startswith("('"):
            continue
        match = ROW_PATTERN.fullmatch(line)
        require(match is not None, f"Unsupported data row: {line!r}")
        code, name = match.groups()
        parts = code.split(".")
        level = len(parts) - 1
        require(0 <= level < 4 and tuple(map(len, parts)) == PART_WIDTHS[:level + 1], f"Invalid code: {code}")
        require(code not in levels[level], f"Duplicate code: {code}")
        name = unicodedata.normalize("NFC", " ".join(name.replace("''", "'").split()))
        require(bool(name), f"Blank name for {code}")
        levels[level][code] = name
    require(tuple(map(len, levels)) == COUNTS, "Administrative coverage does not match the reviewed totals.")
    raw = json.loads(args.postcode_json.read_text(encoding="utf-8"))
    require(isinstance(raw, dict) and set(raw) == set(levels[3]), "Postcodes must join all and only village codes.")
    require(all(isinstance(x, str) and re.fullmatch(r"[1-9][0-9]{4}", x) for x in raw.values()),
            "Invalid postal format in source.")

    layout = subprocess.run(
        ["pdftotext", "-layout", "-f", "16", "-l", "17", str(args.official_decree_pdf), "-"],
        check=True, capture_output=True, encoding="utf-8",
    ).stdout
    expected_by_province = {
        m[1]: tuple(int(x.replace(".", "")) for x in m.groups()[2:])
        for line in layout.splitlines() if (m := SUMMARY_PATTERN.match(line))
    }
    require(set(expected_by_province) == set(levels[0]), "Official province coverage differs.")
    by_province: Counter[tuple[str, int]] = Counter()
    for level, rows in enumerate(levels[1:], 1):
        for code in rows:
            province, *_, local = code.split(".")
            if level == 1:
                index = int(int(local) >= 70)
            elif level == 2:
                index = 2
            else:
                require(local[0] in "123", f"Unknown village kind: {code}")
                index = 3 if local[0] == "1" else 4
            by_province[province, index] += 1
    for province, expected in expected_by_province.items():
        require(tuple(by_province[province, n] for n in range(5)) == expected,
                f"Provincial counts differ from Kemendagri: {province}")

    name_parts = [bytearray()]
    string_index: dict[str, tuple[int, int]] = {}

    def intern(name: str) -> tuple[int, int]:
        if name in string_index:
            return string_index[name]
        data = name.encode("utf-8")
        require(len(data) <= 255, f"Name is too long to pack: {name!r}")
        if len(name_parts[-1]) + len(data) > NAME_CHUNK_MAX:
            name_parts.append(bytearray())
        ref = ((len(name_parts) - 1) << 24) | len(name_parts[-1])
        name_parts[-1].extend(data)
        string_index[name] = (ref, len(data))
        return string_index[name]

    names = ("provinces", "regencies", "districts", "villages")
    parents: dict[str, int] = {}
    output: dict[str, bytes] = {}
    for level, rows in enumerate(levels):
        packed = bytearray()
        ordered = sorted(rows)
        for code in ordered:
            parent, _, local = code.rpartition(".")
            require(level == 0 or parent in parents, f"Orphan region: {code}")
            ref, length = intern(rows[code])
            packed.extend(struct.pack("<IHHB", ref, parents.get(parent, 0), int(local), length))
            if level == 3:
                packed.extend(struct.pack("<I", int(raw[code])))
        if level == 3:
            stride = VILLAGE_CHUNK * 13
            for i, at in enumerate(range(0, len(packed), stride)):
                output[f"villages-{i}.bin"] = bytes(packed[at:at + stride])
        else:
            output[f"{names[level]}.bin"] = bytes(packed)
        parents = {code: i for i, code in enumerate(ordered)}
    require(len(name_parts) == 3, f"Expected three name shards; got {len(name_parts)}. Update reader if intentional.")
    for i, data in enumerate(name_parts):
        output[f"names-{i}.bin"] = bytes(data)
    if args.check:
        for name, expected in output.items():
            require((DEST / name).read_bytes() == expected, f"Local binary differs: {name}")
    else:
        DEST.mkdir(parents=True, exist_ok=True)
        for name, data in output.items():
            (DEST / name).write_bytes(data)
    print("Verified all 38 provincial summaries, 91,599 records, and 83,762 postcode joins.")
    print(f"{len(output)} deterministic binary parts, {sum(map(len, output.values())):,} bytes.")


if __name__ == "__main__":
    main()
