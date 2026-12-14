# en_US — provenance

## Person names

Pools: `person/{first,middle,last}_{male,female}.txt`,
3,000 names each, 18,000 total, all unique across pools.

### First & middle names

- Source: US Social Security Administration baby-name data,
  via the `pybabynames` package (SSA data 1880–2017).
- Filter: births 1940–2017; names at least 90% associated with one
  sex; length ≥ 2; alphabetic.
- Ranking: by total births. Ranks 1–3,000 per gender → first-name
  pool; ranks 3,001–6,000 per gender → middle-name pool. This makes
  first/middle pools disjoint by construction.
- Casing fix: `Mc` prefix restored (e.g. `Mckenzie` → `McKenzie`).
- License: public domain (US federal government data).

### Last names

- Source: US Census Bureau 2020 surname frequencies
  (parquet copy bundled in the `ethnicolr` package; only
  surname/rank/count columns used, no demographic data).
- Selection: surnames in rank order, **skipping any surname that
  also appears in a first/middle pool** (e.g. Daniel, Ryan), until
  6,000 collected; split 3,000 male / 3,000 female pools.
  This makes last-name pools disjoint from given-name pools.
- Casing: Faker `en_US` casing map where available, `Mc`/`Mac`
  rules otherwise.
- License: public domain (US federal government data).

### Verification

Dataset audited three ways (openpyxl, raw XLSX XML, shell
sort/uniq): 18,000 entries, 18,000 unique, 0 duplicates.
In-repo: `cargo xtask validate-data` re-proves counts, uniqueness,
disjointness, and sync with the embedded copies.

Note: because pools must be fully disjoint at 3,000 per column,
some middle names and surnames are genuine but uncommon US names.
That is the cost of the uniqueness guarantee, and it is deliberate.
