//! Indexed Indonesian administrative hierarchy and synthetic address formatting.

use alloc::{format, string::String};

const PROVINCES: &[u8] = include_bytes!("../../data/id_ID/full_address/provinces.bin");
const REGENCIES: &[u8] = include_bytes!("../../data/id_ID/full_address/regencies.bin");
const DISTRICTS: &[u8] = include_bytes!("../../data/id_ID/full_address/districts.bin");
const VILLAGES: [&[u8]; 4] = [
    include_bytes!("../../data/id_ID/full_address/villages-0.bin"),
    include_bytes!("../../data/id_ID/full_address/villages-1.bin"),
    include_bytes!("../../data/id_ID/full_address/villages-2.bin"),
    include_bytes!("../../data/id_ID/full_address/villages-3.bin"),
];
const NAMES: [&[u8]; 3] = [
    include_bytes!("../../data/id_ID/full_address/names-0.bin"),
    include_bytes!("../../data/id_ID/full_address/names-1.bin"),
    include_bytes!("../../data/id_ID/full_address/names-2.bin"),
];
const ENTRY_SIZE: usize = 9;
const LEAF_SIZE: usize = 13;
const LEAF_SHARD: usize = 25_000;
pub(super) const COUNT: usize =
    (VILLAGES[0].len() + VILLAGES[1].len() + VILLAGES[2].len() + VILLAGES[3].len()) / LEAF_SIZE;

/// Type of the lowest administrative level in an Indonesian address.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IndonesianVillageKind {
    /// Desa, including regional equivalents.
    Village,
    /// Kelurahan.
    UrbanVillage,
    /// Desa adat.
    CustomaryVillage,
}

/// A coherent nationwide administrative path with a sourced postal mapping.
///
/// This is a versioned dataset for test fixtures, not a delivery lookup.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IndonesianArea {
    /// Province name.
    pub province: &'static str,
    /// Kabupaten/kota name, including its designation.
    pub regency_or_city: &'static str,
    /// Kecamatan name.
    pub district: &'static str,
    /// Desa/kelurahan name from the directory.
    pub village: &'static str,
    /// Desa, kelurahan, or desa adat.
    pub village_kind: IndonesianVillageKind,
    /// Five-digit postcode from the pinned village-code mapping.
    pub postal_code: u32,
    codes: [u16; 4],
}

impl IndonesianArea {
    /// Administrative code in dotted Kemendagri format (not a postcode).
    #[must_use]
    pub fn administrative_code(&self) -> String {
        let [p, r, d, v] = self.codes;
        format!("{p:02}.{r:02}.{d:02}.{v:04}")
    }
}

/// Indonesian test address: synthetic street/number and RT/RW with reference geography.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IndonesianAddress {
    /// Fictional street and house number.
    pub street_address: String,
    /// Synthetic neighbourhood unit (RT).
    pub rt: u16,
    /// Synthetic community unit (RW).
    pub rw: u16,
    /// Correlated administrative names and postcode.
    pub area: IndonesianArea,
}

impl IndonesianAddress {
    /// Multiline Indonesian-style fixture, not a deliverable address.
    #[must_use]
    pub fn full_address(&self) -> String {
        let area = &self.area;
        let prefix = match area.village_kind {
            IndonesianVillageKind::Village if !area.village.starts_with("Desa ") => "Desa ",
            IndonesianVillageKind::UrbanVillage if !area.village.starts_with("Kelurahan ") => {
                "Kelurahan "
            }
            _ => "",
        };
        format!(
            "{}\nRT {:03}/RW {:03}, {}{}, Kec. {}\n{}, {} {:05}\nINDONESIA",
            self.street_address,
            self.rt,
            self.rw,
            prefix,
            area.village,
            area.district,
            area.regency_or_city,
            area.province,
            area.postal_code
        )
    }
}

struct Entry {
    name: &'static str,
    parent: usize,
    code: u16,
}

fn entry(data: &[u8]) -> Entry {
    let reference = u32::from_le_bytes(data[..4].try_into().expect("packed name reference"));
    let chunk = (reference >> 24) as usize;
    let offset = (reference & 0x00ff_ffff) as usize;
    let len = usize::from(data[8]);
    Entry {
        name: core::str::from_utf8(&NAMES[chunk][offset..offset + len]).expect("packed UTF-8 name"),
        parent: usize::from(u16::from_le_bytes([data[4], data[5]])),
        code: u16::from_le_bytes([data[6], data[7]]),
    }
}

fn upper(table: &[u8], index: usize) -> Entry {
    let start = index * ENTRY_SIZE;
    entry(&table[start..start + ENTRY_SIZE])
}

pub(super) fn area(index: usize) -> IndonesianArea {
    let start = (index % LEAF_SHARD) * LEAF_SIZE;
    let row = &VILLAGES[index / LEAF_SHARD][start..start + LEAF_SIZE];
    let village = entry(row);
    let district = upper(DISTRICTS, village.parent);
    let regency = upper(REGENCIES, district.parent);
    let province = upper(PROVINCES, regency.parent);
    let village_kind = match village.code / 1000 {
        1 => IndonesianVillageKind::UrbanVillage,
        2 => IndonesianVillageKind::Village,
        3 => IndonesianVillageKind::CustomaryVillage,
        _ => unreachable!("validated village type"),
    };
    IndonesianArea {
        province: province.name,
        regency_or_city: regency.name,
        district: district.name,
        village: village.name,
        village_kind,
        postal_code: u32::from_le_bytes(row[ENTRY_SIZE..].try_into().expect("packed postal code")),
        codes: [province.code, regency.code, district.code, village.code],
    }
}

#[cfg(test)]
mod tests {
    use super::{area, IndonesianVillageKind, COUNT};
    use alloc::collections::BTreeSet;

    #[test]
    fn every_row_decodes_with_unique_code_and_full_coverage() {
        assert_eq!(COUNT, 83_762);
        let mut provinces = BTreeSet::new();
        let mut regencies = BTreeSet::new();
        let mut districts = BTreeSet::new();
        let mut villages = BTreeSet::new();
        let mut kinds = [0; 3];
        for i in 0..COUNT {
            let a = area(i);
            let [province, regency, district, village] = a.codes;
            provinces.insert((province, a.province));
            regencies.insert((province, regency, a.regency_or_city));
            districts.insert((province, regency, district, a.district));
            assert!(villages.insert((province, regency, district, village)));
            assert!((10_000..=99_999).contains(&a.postal_code));
            assert_ne!(a.village, "");
            match a.village_kind {
                IndonesianVillageKind::Village => kinds[0] += 1,
                IndonesianVillageKind::UrbanVillage => kinds[1] += 1,
                IndonesianVillageKind::CustomaryVillage => kinds[2] += 1,
            }
        }
        assert_eq!(
            (
                provinces.len(),
                regencies.len(),
                districts.len(),
                villages.len()
            ),
            (38, 514, 7_285, 83_762)
        );
        assert_eq!(kinds, [75_252, 8_496, 14]);
    }

    #[test]
    fn real_pairs_include_surabaya_tarakan_and_papua() {
        let cases = [
            (
                [35, 78, 1, 1001],
                "Jawa Timur",
                "Kota Surabaya",
                "Karang Pilang",
            ),
            ([65, 71, 1, 1001], "Kalimantan Utara", "Kota Tarakan", ""),
            (
                [91, 3, 1, 3007],
                "Papua",
                "Kabupaten Jayapura",
                "Desa Adat Yoboi",
            ),
        ];
        for (codes, province, regency, village) in cases {
            let a = (0..COUNT)
                .map(area)
                .find(|a| a.codes == codes)
                .expect("known area");
            assert_eq!((a.province, a.regency_or_city), (province, regency));
            if !village.is_empty() {
                assert_eq!(a.village, village);
            }
        }
    }
}
