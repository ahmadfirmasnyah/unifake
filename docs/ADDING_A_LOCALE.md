# Adding a locale (new country/language)

Example: adding `id_ID` (Indonesian, Indonesia).

1. **Source the data legally first.** Prefer official statistics,
   CC0, or CC-BY sources. Record everything in
   `data/locales/id_ID/PROVENANCE.md` (source, URL, license,
   retrieval date, transformations). See DATA_LICENSING.md.
   No provenance, no merge.
2. **Create the data directory** mirroring an existing locale:
   ```text
   data/locales/id_ID/
     PROVENANCE.md
     person/first_male.txt  middle_male.txt  last_male.txt
     person/first_female.txt middle_female.txt last_female.txt
     address/               # when address data exists
   ```
   One name per line, sorted, UTF-8. Pools must be **disjoint**:
   no name in two pools of the same locale (that is what makes
   unique batches disjoint across columns). If a culture does not
   use middle names or gendered pools, document the adaptation in
   PROVENANCE.md and keep the file layout.
3. **Register it in the core**:
   - `crates/unifake/Cargo.toml`: add feature `locale-id-id`.
   - `crates/unifake/src/locale.rs`: add `Locale::IdId` variant
     (feature-gated), code, parsing, `all()`.
   - `crates/unifake/src/data/mod.rs`: add the `include_str!` pools.
   - `xtask/src/main.rs`: add `"id_ID"` to `LOCALES`.
4. **Sync and validate**:
   ```bash
   cargo xtask sync-data
   cargo xtask validate-data   # counts, uniqueness, disjointness
   cargo test --workspace
   ```
5. **Document it**: README locale table, CHANGELOG entry, and the
   pool sizes (unique capacity) users can rely on.
6. **Bindings need no code changes** if they enable all locales;
   verify each binding's locale list test still passes.

Small locales are fine: if a pool holds 400 names, unique capacity
is 400 and larger requests error clearly. Never pad pools with
invented or duplicated names to hit a round number.
