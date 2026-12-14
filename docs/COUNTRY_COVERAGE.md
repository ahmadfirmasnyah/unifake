# UniFake country dataset tracker

The [country coverage table](../data/country-coverage.csv) has one row for
each of the 193 UN Member States and two non-member Observer States (Holy
See, State of Palestine): **195** under this definition. Territories and
other jurisdictions are not silently merged into this count; if supported
later they should be recorded in a separate territory roster, not added to
the UN-state denominator.

Roster source: [UN Member States](https://www.un.org/about-us/member-states)
and [UN Observer States](https://www.un.org/en/about-us/non-member-states).
ISO alpha-2/alpha-3 and zero-padded numeric codes are cross-checked with
[UNSD M49](https://unstats.un.org/unsd/methodology/m49/overview/).
Roster retrieved 2026-12-14. Use ISO alpha-2 as the stable tracker key.
Country names follow the English UN roster labels for readability.

## How to read it

- `available`: the dataset is included in this source tree with provenance;
  this does not by itself say anything about registry publication or binding
  parity. `in_progress` is work not yet verified; `not_started` means there
  is no standalone country dataset of this type, even if a generator can
  produce fallback values.
- `reference_join`: a sourced postcode mapping joins the full corresponding
  administrative snapshot, but individual values are not confirmed against
  the live postal operator. `official_verified` is reserved for independently
  confirmed official postcode data.
- Four name locales are tracked: Indonesia, United States, Germany, Spain.
  Some datasets are constructed, as their individual provenance explains.
  Indonesia is the first country with a full administrative hierarchy and
  reference postcode join (Rust feature `id-address-full`). Its ADM2 GeoNames
  cross-check is tracked separately from the compiled administrative data.

For every new dataset, update the row and provenance in the **same PR**.
Mark the status only after the coverage checks pass. If the scope of the
country roster changes, document the authority and date explicitly; do not
silently edit the denominator. Run `python3 scripts/check_country_coverage.py`
before review; CI also checks roster counts, unique codes, statuses, and
the local provenance links.
