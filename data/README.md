# Locale data

Source of truth for every locale unifake ships. Human-editable:
one value per line, UTF-8, sorted.

```text
data/locales/<code>/
  PROVENANCE.md     source, license, methodology (required)
  person/           first/middle/last x male/female pools
  address/          (future) streets, cities, postal formats, ...
```

Rules:

- Pools within a locale are **disjoint** (no value in two pools);
  that is what makes unique batches disjoint across columns.
- Edit here, then run `cargo xtask sync-data` to refresh the copies
  embedded in `crates/unifake/data/`, and `cargo xtask validate-data`
  to prove counts/uniqueness/disjointness.
- No provenance, no merge. See `docs/DATA_LICENSING.md` and
  `docs/ADDING_A_LOCALE.md`.
