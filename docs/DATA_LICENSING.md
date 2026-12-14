# Data sources & licensing

Data is the product. Every locale must be legally clean and
traceable, or it does not ship.

## Rules

1. **Provenance first.** Each locale has `PROVENANCE.md`: source,
   URL, license, retrieval date, and every transformation applied
   (filtering, deduplication, disjoint-pool construction, casing).
2. **Preferred sources**: official statistics (public domain where
   applicable, e.g. US SSA/Census), CC0 (Wikidata), CC-BY (GeoNames,
   with attribution), Unicode CLDR (Unicode License v3).
3. **Existing faker libraries** (Faker.js, Python Faker, gofakeit —
   MIT; fake-rs — MIT/Apache) may be used as cross-checks. Adapting
   their lists requires keeping their notices, and their upstream
   provenance is often undocumented and pools are shallow, so they
   are not primary sources.
4. **Keep ODbL data (OpenStreetMap) out of the embedded core**;
   share-alike obligations do not fit a permissively licensed
   library. Revisit only as an optional, separate data pack.
5. **Ship attribution**: the repo `NOTICE` file aggregates every
   locale's required notices and is included in every package.

## Current locales

| Locale | Person data | Source | License |
|---|---|---|---|
| en_US | 3,000 FN + 3,000 MN + 3,000 LN per gender, disjoint | SSA baby names (via pybabynames) + Census 2020 surnames | Public domain (US federal) |
| id_ID | 18,000 across six disjoint pools | 4,587 CC0-attested names; the remaining entries are constructed | CC0 source; see provenance |
| de_DE | 18,000 across six disjoint pools | Constructed from German naming elements | See provenance |
| es_ES | 18,000 across six disjoint pools | Constructed from Spanish naming elements | See provenance |

See [US](../data/locales/en_US/PROVENANCE.md), [Indonesia](../data/locales/id_ID/PROVENANCE.md), [Germany](../data/locales/de_DE/PROVENANCE.md), and [Spain](../data/locales/es_ES/PROVENANCE.md) for exact methodology. Constructed entries are not census records.

## Indonesia address datasets

- [GeoNames regional cross-check](../data/locales/id_ID/address/PROVENANCE.md): 38 provinces and 514 kabupaten/kota, CC BY 4.0 with attribution; reference TSV, not compiled.
- [Opt-in full-address snapshot](../crates/unifake/data/id_ID/full_address/PROVENANCE.md): administrative directory and separate postcode join, MIT upstream licenses carried beside the embedded data. Covers 38 provinces, 514 kabupaten/kota, 7,285 kecamatan, and 83,762 desa/kelurahan/desa adat in the pinned snapshot. A joined postcode is not proof of deliverability.
