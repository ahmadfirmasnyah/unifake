# GeoNames ADM1/ADM2 cross-check for Indonesia

The checked-in `regions.tsv` pairs **38 provinces and 514 kabupaten/kota**
using [GeoNames Indonesia ID.zip](https://download.geonames.org/export/dump/ID.zip)
(retrieved 2026-12-14, last modified 2026-12-14 02:43:21 UTC;
SHA-256 `d8a3763f8de8f7184f7bc3cc6b2f92ecf2aac4b6c79f1109e0af1f3cd81b1de9`).
GeoNames contributions are licensed
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
Attribution: GeoNames contributors, [GeoNames](https://www.geonames.org/).

Fields: GeoNames ADM2 ID, GeoNames ADM1 ID, type, normalized Indonesian
name, Indonesian province name. Filter to feature class A, ADM1/ADM2,
country ID; match by province and name or alternate name rather than assuming
GeoNames numeric region codes are Kemendagri codes. Normalize using the
[Kemendagri 2025 annex](https://peraturan.bpk.go.id/Details/322942/keputusan-mendagri-no-nomor-30022-2138-tahun).
The import script records six reviewed alias matches, checks the unique
one-to-one coverage of ADM2 codes, and compares statutory totals by province.
For instance, GeoNames' Tarakan label was corrected to Kota Tarakan based
on the official entry under Kalimantan Utara. This TSV does not change
the existing default address generator.
