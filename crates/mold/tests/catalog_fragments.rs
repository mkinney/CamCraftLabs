//! Independent catalog collection regressions. Provenance: our own synthetic fragment files.
#[path = "../build_catalog.rs"]
mod build_catalog;
#[path = "../../../build-support/inputs.rs"]
mod inputs;
#[path = "../src/catalog/order.rs"]
mod order;

use std::path::PathBuf;

struct Directory(PathBuf);

impl Drop for Directory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn new_fragments_are_collected_and_removed_without_a_registry() {
    let root = std::env::temp_dir().join(format!("mold-catalog-fragments-{}", std::process::id()));
    std::fs::create_dir(&root).expect("unique directory");
    let root = Directory(root);
    let dir = root.0.join("src/catalog/en");
    let out = root.0.join("out");
    std::fs::create_dir_all(&dir).expect("catalog directory");
    std::fs::create_dir(&out).expect("output directory");
    for name in ["second.rs", "first.rs"] {
        std::fs::write(dir.join(name), "pub const ENTRIES: Entries = &[];").expect("fragment");
    }
    build_catalog::write(&root.0, &out).expect("collect");
    let text = std::fs::read_to_string(out.join("catalog_parts.rs")).expect("generated");
    assert!(text.find("first.rs").expect("first") < text.find("second.rs").expect("second"));
    assert!(text.contains("collected_0::ENTRIES, collected_1::ENTRIES, S_TO_W"));
    std::fs::remove_file(dir.join("first.rs")).expect("remove fragment");
    build_catalog::write(&root.0, &out).expect("recollect");
    let text = std::fs::read_to_string(out.join("catalog_parts.rs")).expect("generated");
    assert!(!text.contains("first.rs"));
    assert!(text.contains("second.rs"));
    std::fs::write(dir.join("misspelled.txt"), "text").expect("invalid fragment");
    let error = build_catalog::write(&root.0, &out).expect_err("reject extension");
    assert!(
        error
            .to_string()
            .contains("expected a Rust catalog fragment")
    );
}

#[test]
fn ordering_keeps_duplicates_for_catalog_validation() {
    const SORTED: [(&str, &str); 5] = order::sorted([
        ("z", "last"),
        ("aa", "second"),
        ("a", "first"),
        ("aa", "duplicate"),
        ("ä", "UTF-8"),
    ]);
    assert_eq!(
        SORTED,
        [
            ("a", "first"),
            ("aa", "second"),
            ("aa", "duplicate"),
            ("z", "last"),
            ("ä", "UTF-8"),
        ]
    );
    let catalog = findings::catalog::Catalogs {
        english: &SORTED,
        others: &[],
    };
    assert_eq!(catalog.problems().len(), 1);
}

// Const evaluation must stay below rustc's default lint budget for misplaced fragments.
static REVERSED: [(&str, &str); 2048] = {
    let mut entries = [("", ""); 2048];
    let mut i = 0;
    while i < entries.len() {
        entries[i] = if i < 1024 {
            ("z.last", "last")
        } else {
            ("a.first", "first")
        };
        i += 1;
    }
    order::sorted(entries)
};

#[test]
fn large_misplaced_fragments_sort_in_const_evaluation() {
    assert!(
        REVERSED[..1024]
            .iter()
            .all(|entry| *entry == ("a.first", "first"))
    );
    assert!(
        REVERSED[1024..]
            .iter()
            .all(|entry| *entry == ("z.last", "last"))
    );
    assert_eq!(order::sorted([]), []);
    assert_eq!(order::sorted([("one", "value")]), [("one", "value")]);
    assert_eq!(
        order::sorted([("c", "3"), ("b", "2"), ("a", "1")]),
        [("a", "1"), ("b", "2"), ("c", "3")]
    );
}
