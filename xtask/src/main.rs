//! Repository maintenance tasks. Run from the repo root:
//!
//! ```text
//! cargo xtask sync-data      # data/locales/** -> crates/unifake/data/**
//! cargo xtask validate-data  # counts, uniqueness, disjointness, sync
//! ```
//!
//! `data/locales/` is the human-editable source of truth. The copies
//! under `crates/unifake/data/` exist so the published crate is
//! self-contained; they are generated, never edited by hand.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const LOCALES: &[&str] = &["en_US", "id_ID", "de_DE", "es_ES"];
const PERSON_FILES: &[&str] = &[
    "first_male.txt",
    "middle_male.txt",
    "last_male.txt",
    "first_female.txt",
    "middle_female.txt",
    "last_female.txt",
];

fn repo_root() -> PathBuf {
    // xtask lives at <root>/xtask, its manifest dir's parent is root.
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask must live in the repo root")
        .to_path_buf()
}

fn read_lines(path: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    text.lines().map(|l| l.trim().to_string()).collect()
}

fn sync_data() {
    let root = repo_root();
    for locale in LOCALES {
        for file in PERSON_FILES {
            let src = root
                .join("data/locales")
                .join(locale)
                .join("person")
                .join(file);
            let dst = root.join("crates/unifake/data").join(locale).join(file);
            std::fs::create_dir_all(dst.parent().unwrap()).unwrap();
            std::fs::copy(&src, &dst)
                .unwrap_or_else(|e| panic!("copy {} -> {}: {e}", src.display(), dst.display()));
            println!("synced {locale}/person/{file}");
        }
    }
}

fn validate_data() -> bool {
    let root = repo_root();
    let mut ok = true;
    for locale in LOCALES {
        let mut all: HashSet<String> = HashSet::new();
        let mut total = 0_usize;
        for file in PERSON_FILES {
            let src = root
                .join("data/locales")
                .join(locale)
                .join("person")
                .join(file);
            let dst = root.join("crates/unifake/data").join(locale).join(file);
            let names = read_lines(&src);
            let unique: HashSet<String> = names.iter().map(|n| n.to_lowercase()).collect();
            let blanks = names.iter().filter(|n| n.is_empty()).count();
            let synced = read_lines(&dst) == names;
            println!(
                "{locale}/{file}: {} entries, {} unique, {blanks} blank, synced={synced}",
                names.len(),
                unique.len()
            );
            if names.len() != unique.len() || blanks > 0 || !synced {
                ok = false;
            }
            total += names.len();
            all.extend(unique);
        }
        println!(
            "{locale}: {total} entries, {} unique across all pools",
            all.len()
        );
        if total != all.len() {
            println!("FAIL: pools overlap in {locale}");
            ok = false;
        }
    }
    println!("{}", if ok { "PASS" } else { "FAIL" });
    ok
}

fn main() -> ExitCode {
    match std::env::args().nth(1).as_deref() {
        Some("sync-data") => {
            sync_data();
            ExitCode::SUCCESS
        }
        Some("validate-data") => {
            if validate_data() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        _ => {
            eprintln!("usage: cargo xtask <sync-data|validate-data>");
            ExitCode::FAILURE
        }
    }
}
