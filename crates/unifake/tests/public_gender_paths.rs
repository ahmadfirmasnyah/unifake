//! Public import compatibility for the shared gender selector.

use unifake::{person, Gender};

#[test]
fn gender_is_available_at_both_public_paths() {
    let gender: Gender = person::Gender::Male;
    assert_eq!(gender, Gender::Male);
}
