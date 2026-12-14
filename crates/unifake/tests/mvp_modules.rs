//! MVP + phase-2 integration: shard disjointness, schema FK
//! integrity, and a smoke pass over every module in both locales.

use std::collections::HashSet;
use unifake::{Faker, FieldKind, FieldSpec, Gender, Locale, TableSpec};

#[test]
fn shards_are_disjoint_and_union_is_full_capacity() {
    for locale in Locale::all() {
        for gender in [Gender::Male, Gender::Female] {
            let faker = Faker::with_locale(99, *locale);
            let capacity = faker.clone().person().unique_capacity(gender);
            let mut seen: HashSet<String> = HashSet::new();
            let mut total = 0;
            for shard in 0..7 {
                let batch = faker
                    .clone()
                    .person()
                    .unique_names_shard(99, gender, shard, 7)
                    .unwrap();
                total += batch.len();
                for name in &batch {
                    for part in [&name.first_name, &name.middle_name, &name.last_name] {
                        assert!(seen.insert(part.to_lowercase()), "shard overlap: {part}");
                    }
                }
            }
            assert_eq!(total, capacity);
            assert_eq!(seen.len(), 3 * capacity);
        }
    }
}

#[test]
fn shard_out_of_range_errors() {
    let mut faker = Faker::new(1);
    assert!(faker
        .clone()
        .person()
        .unique_names_shard(1, Gender::Male, 0, 0)
        .is_err());
    assert!(faker
        .person()
        .unique_names_shard(1, Gender::Male, 3, 3)
        .is_err());
}

#[test]
fn schema_foreign_keys_reference_parent_ids() {
    let mut faker = Faker::new(42);
    let tables = vec![
        TableSpec::new(
            "users",
            10,
            vec![
                FieldSpec::new("id", FieldKind::Id),
                FieldSpec::new("name", FieldKind::FullName),
                FieldSpec::new("email", FieldKind::Email),
            ],
        ),
        TableSpec::new(
            "posts",
            25,
            vec![
                FieldSpec::new("id", FieldKind::Id),
                FieldSpec::new("author_id", FieldKind::ForeignKey(0)),
                FieldSpec::new("title", FieldKind::Word),
            ],
        ),
    ];
    let db = faker.schema().generate(&tables).unwrap();
    let user_ids: HashSet<i64> = db[0]
        .1
        .iter()
        .map(|r| match r.get("id").unwrap() {
            unifake::Value::Int(i) => *i,
            _ => panic!("id must be int"),
        })
        .collect();
    assert_eq!(user_ids.len(), 10);
    for post in &db[1].1 {
        match post.get("author_id").unwrap() {
            unifake::Value::Int(i) => assert!(user_ids.contains(i)),
            _ => panic!("fk must be int"),
        }
    }
}

#[test]
fn every_module_smoke_both_locales() {
    for locale in Locale::all() {
        let mut f = Faker::with_locale(42, *locale);
        assert_ne!(f.address().full_address(), "");
        assert!(f.internet().email().contains("@example."));
        assert_ne!(f.phone().phone_number(), "");
        assert_ne!(f.company().company_name(), "");
        assert_ne!(f.finance().iban(), "");
        assert_ne!(f.commerce().product_name(), "");
        assert_eq!(f.datetime().date().to_string_iso().len(), 10);
        assert!(f.text().sentence(4).ends_with('.'));
        assert_eq!(f.string_id().uuid().len(), 36);
        assert_eq!(f.color().hex_color().len(), 7);
        assert_ne!(f.geo().country().name, "");
        assert_ne!(f.animal().animal(), "");
        assert_ne!(f.food().dish(), "");
        assert_ne!(f.vehicle().vehicle(), "");
        assert_ne!(f.sports().sport(), "");
        assert_ne!(f.book().title(), "");
        assert_ne!(f.music().genre(), "");
        assert_ne!(f.education().university_name(), "");
        assert_ne!(f.health().blood_type(), "");
        assert_ne!(f.hardware().device_type(), "");
        assert_ne!(f.cloud().bucket_name(), "");
        assert_ne!(f.git().branch_name(), "");
        assert_ne!(f.hacker().phrase(), "");
        assert_ne!(f.misc().avatar_url(), "");
        assert_ne!(f.log().error_message(), "");
        assert!((1..=10).contains(&f.random().int_range(1, 10)));
    }
}
