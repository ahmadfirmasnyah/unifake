#!/usr/bin/env python3
"""Build the audited id_ID region snapshot from local GeoNames and decree files."""

from __future__ import annotations

import argparse
from collections import Counter
from hashlib import sha256
from pathlib import Path
import re
import subprocess
import unicodedata
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parent.parent
DESTINATION = ROOT / "data/locales/id_ID/address/regions.tsv"
GEO_SHA256 = "d8a3763f8de8f7184f7bc3cc6b2f92ecf2aac4b6c79f1109e0af1f3cd81b1de9"
DECREE_SHA256 = "4a40e41cc2be515ca5b88df17a91e3f7ac6161ce7326a9fd38691753efa6b3fd"
# GeoNames ADM1 keys are not Kemendagri province codes.
PROVINCE_CODES = dict(pair.split(":") for pair in (
    "01:11 02:51 03:17 04:31 05:15 07:33 08:35 10:34 11:61 12:63 "
    "13:62 14:64 15:18 17:52 18:53 21:72 22:74 24:13 26:12 28:81 "
    "29:82 30:32 31:71 32:16 33:36 34:75 35:19 36:91 37:14 38:73 "
    "39:92 40:21 41:76 42:65 PD:96 PE:95 PS:93 PT:94"
).split())
# GeoNames ID to Kemendagri code: reviewed historic names or ambiguous aliases.
REVIEWED_MATCHES = {
    8224057: "1214",  # Nias Selatan, not Nias
    9165769: "1212",  # Toba Samosir -> Toba
    9166051: "1608",  # Ogan Komering Ulu Timur, not Ogan Komering Ulu
    9828704: "8103",  # Maluku Tenggara Barat -> Kepulauan Tanimbar
    9828890: "7601",  # Mamuju Utara -> Pasangkayu
    9846670: "7109",  # Siau Tagulandang Biaro -> Kepulauan Siau Tagulandang Biaro
}
PREFIX = r"((?:Kabupaten|Kab|Kota) .+?)\s{2,}"
OFFICIAL_PATTERNS = tuple(re.compile(p) for p in (
    r"^\s*\d+\s+(\d\d\.\d\d)(?!\.)\s+" + PREFIX + r"(?=\d)",
    r"^\s*(\d\d\.\d\d)(?!\.)\s+\d+\s+" + PREFIX,
    r"^\s*(\d\d\.\d\d)(?!\.)\s+" + PREFIX + r"(?=\d)",
))


def require(condition: bool, message: str) -> None:
    if not condition:
        raise SystemExit(message)


def digest(path: Path) -> str:
    with path.open("rb") as source:
        from hashlib import file_digest
        return file_digest(source, sha256).hexdigest()


def normalized(value: str) -> str:
    value = unicodedata.normalize("NFKD", value.casefold())
    value = re.sub(r"^(?:(?:kabupaten|kota|administrasi)\s+)+", "", value)
    value = re.sub(r"\s+regency$", "", value).replace("kep.", "kepulauan")
    return "".join(c for c in value if c.isascii() and c.isalnum())


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("geonames_zip", type=Path)
    parser.add_argument("kemendagri_pdf", type=Path)
    parser.add_argument("--check", action="store_true", help="Compare without writing.")
    args = parser.parse_args()
    require(digest(args.geonames_zip) == GEO_SHA256, "GeoNames input is not the reviewed snapshot.")
    require(digest(args.kemendagri_pdf) == DECREE_SHA256, "Kemendagri file differs from the reviewed copy.")

    layout = subprocess.run(
        ["pdftotext", "-layout", str(args.kemendagri_pdf), "-"],
        check=True, capture_output=True, text=True, encoding="utf-8",
    ).stdout
    start = layout.index("A. Rekapitulasi Kode, Data Wilayah Administrasi Pemerintahan")
    summary = layout[start:layout.index("KETERANGAN :", start)]
    provinces = {
        m[1]: (" ".join(m[2].split()), int(m[3]), int(m[4]))
        for line in summary.splitlines()
        if (m := re.match(r"^\s*\d+\s+(\d\d)\s+([A-Za-z ].+?)\s{2,}(\d+)\s+(\d+)\s+", line))
    }
    require(len(provinces) == 38, f"Expected 38 official provinces, found {len(provinces)}")
    candidates: dict[str, Counter[str]] = {}
    for line in layout.splitlines():
        for pattern in OFFICIAL_PATTERNS:
            if match := pattern.match(line):
                name = re.sub(r"^Kab ", "Kabupaten ", match[2].strip())
                code = match[1].replace(".", "")
                candidates.setdefault(code, Counter())[name] += 1
    official = {
        code: max(names, key=lambda n: (names[n], len(n), n))
        for code, names in candidates.items()
    }
    require(len(official) == 514, f"Expected 514 official divisions, found {len(official)}")

    province_geo_ids = {}
    geo_divisions = {}
    with ZipFile(args.geonames_zip) as archive, archive.open("ID.txt") as rows:
        for line in rows:
            cols = line.decode("utf-8").rstrip("\r\n").split("\t")
            if cols[6:9] == ["A", "ADM1", "ID"]:
                province_geo_ids[cols[10]] = int(cols[0])
            elif cols[6:9] == ["A", "ADM2", "ID"]:
                geo_divisions[int(cols[0])] = cols

    require(len(province_geo_ids) == 38 and len(geo_divisions) == 514, "Unexpected GeoNames coverage.")
    matched: dict[str, tuple[int, int, str, str, str]] = {}
    totals: Counter[tuple[str, str]] = Counter()
    for gid, cols in geo_divisions.items():
        parent = PROVINCE_CODES[cols[10]]
        if gid in REVIEWED_MATCHES:
            matches = [REVIEWED_MATCHES[gid]]
        else:
            aliases = {normalized(n) for n in (cols[1], cols[2], *cols[3].split(",")) if n}
            matches = [code for code, n in official.items() if code.startswith(parent) and normalized(n) in aliases]
            if len(matches) > 1:
                matches = [code for code in matches if cols[1].split()[0] == official[code].split()[0]]
        require(len(matches) == 1, f"No unique match for {gid} {cols[1]!r}: {matches}")
        code = matches[0]
        require(code.startswith(parent) and code not in matched, f"Invalid or duplicate official code: {code}")
        name = official[code].replace("Kabupaten Kep. ", "Kabupaten Kepulauan ", 1)
        kind = "city" if name.startswith("Kota ") else "regency"
        totals[parent, kind] += 1
        if name.startswith(("Kabupaten Administrasi ", "Kota Administrasi ")):
            kind = f"administrative_{kind}"
        matched[code] = (gid, province_geo_ids[cols[10]], kind, name, provinces[parent][0])

    for code, (name, regencies, cities) in provinces.items():
        require((totals[code, "regency"], totals[code, "city"]) == (regencies, cities), f"Count mismatch for {name}")
    require(set(matched) == set(official), "Official division coverage is not 1:1.")
    data = "".join("\t".join(map(str, matched[code])) + "\n" for code in sorted(matched)).encode("utf-8")
    if args.check:
        require(DESTINATION.read_bytes() == data, "The checked-in region dataset differs.")
    else:
        DESTINATION.write_bytes(data)
    print(f"Validated {len(provinces)} provinces and {len(matched)} ADM2 records against the decree.")


if __name__ == "__main__":
    main()
