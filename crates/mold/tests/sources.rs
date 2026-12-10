//! The rule table and the material table are whole, and every limit of the table is used.

use mold::{material, rules};
use std::path::Path;

const ALL: [&str; 10] = [
    "MOLD-DRAFT",
    "MOLD-DRAFT-TEXTURE",
    "MOLD-UNDERCUT",
    "MOLD-STRIP",
    "MOLD-WALL",
    "MOLD-WALL-UNIFORM",
    "MOLD-THICK",
    "MOLD-CORNER",
    "MOLD-RIB",
    "MOLD-BOSS",
];

#[test]
fn the_rule_table_has_the_ten_rules_of_the_issue_with_their_sources() {
    let r = rules::rules().expect("rules");
    let ids: Vec<&str> = r.rules.keys().map(String::as_str).collect();
    let mut want = ALL.to_vec();
    want.sort();
    assert_eq!(ids, want);
    assert_eq!(rules::check_sources(&r), Vec::<String>::new());
}

#[test]
fn the_material_table_is_whole() {
    let t = material::table().expect("materials");
    assert_eq!(material::check_table(&t), Vec::<String>::new());
    assert!(material::lookup(material::DEFAULT).is_ok());
    assert!(
        material::lookup(" PP ").is_ok(),
        "names are trimmed and lower-cased"
    );
}

#[test]
fn every_limit_of_the_table_is_read_by_the_code() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let code: String = std::fs::read_dir(&src)
        .expect("src")
        .map(|e| std::fs::read_to_string(e.expect("entry").path()).expect("read"))
        .collect();
    let r = rules::rules().expect("rules");
    for (id, m) in &r.rules {
        for key in m.limits.keys() {
            assert!(
                code.contains(&format!("\"{key}\"")),
                "{id}: limit {key} is not used"
            );
        }
    }
}

#[test]
fn the_thick_section_ratio_is_marked_as_our_own_choice_with_its_origin() {
    // 0.6 is not in the books MOLD-THICK cites (Rosato p. 727, Malloy p. 66); it is the
    // upper end of the Protolabs 40-60 % neighbouring-wall ratio, so #231 checks it there.
    let r = rules::rules().expect("rules");
    let m = &r.rules["MOLD-THICK"];
    assert_eq!(m.limits.get("wall_ratio"), Some(&0.6));
    let why = &m.rule.why;
    assert!(why.contains("our own choice"), "{why}");
    assert!(
        why.contains("Protolabs") && why.contains("40-60 %"),
        "{why}"
    );
    assert!(why.contains("MOLD-WALL-UNIFORM row"), "{why}");
}

#[test]
fn a_rule_without_a_source_or_with_a_bad_limit_is_reported() {
    let bad = r#"{ "rules": { "MOLD-X": { "title": "t", "severity": "costly", "why": "w",
        "source": "", "source_checked": false, "suggestions": [] },
        "MOLD-Y": { "title": "t", "severity": "costly", "why": "w", "source": "A; B", "source_checked": false,
        "pages": ["1"], "suggestions": [{ "fix": "f", "trade_off": "t" }], "limits": { "k": 0 } } } }"#;
    let r = rules::parse_rules(bad).expect("parse");
    let p = rules::check_sources(&r);
    assert!(p.iter().any(|s| s == "MOLD-X: no source"), "{p:?}");
    assert!(
        p.iter().any(|s| s.starts_with("MOLD-Y: 1 page(s) for 2")),
        "{p:?}"
    );
    assert!(p.iter().any(|s| s.contains("MOLD-Y: a limit")), "{p:?}");
    assert!(r.limit("MOLD-Y", "nope").is_err());
}
