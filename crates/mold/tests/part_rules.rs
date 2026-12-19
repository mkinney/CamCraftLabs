//! The part check (CamCraftLabs#232) reads the one rule table and the one material table of
//! CamCraftLabs#231: its ten rules are in the table with their limits, every limit is read by
//! the code, and its plastics have a checked wall range and strippable undercut.

use mold::hit::{HitSpec, hit};
use mold::{data, material, rules};
use std::path::Path;

#[test]
fn a_strippable_undercut_is_not_reported_as_too_deep_to_strip() {
    // The part check fires MOLD-STRIP for an undercut under the material's limit (research
    // file, section 2, MOLD-STRIP row); the title of the rule must not say the opposite.
    let path = format!(
        "{}/../../data/mold/parts/strip.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let c = mold::check_file(&path, &mold::Settings::default()).expect("check");
    let f = c
        .report
        .findings
        .iter()
        .find(|f| f.rule_id == "MOLD-STRIP")
        .expect("the strip part gives MOLD-STRIP");
    assert!(!f.what.contains("deeper"), "{}", f.what);
    assert!(f.what.contains("stripped off"), "{}", f.what);
}

#[test]
fn the_rules_of_the_part_check_are_in_the_table_with_their_sources() {
    let r = rules::rules().expect("rules");
    assert!(r.part_check().count() >= 11);
    for (id, rule) in r.part_check() {
        assert!(!rule.suggestions.is_empty(), "{id}");
        assert!(rule.processes.iter().any(|p| p == "injection"), "{id}");
    }
    assert_eq!(rules::check_sources(&r), Vec::<String>::new());
}

#[test]
fn a_finding_of_the_part_check_takes_its_texts_and_checked_source_from_the_table() {
    let r = rules::rules().expect("rules");
    for (id, _) in r.part_check() {
        let h = hit(
            &r,
            HitSpec {
                rule: id,
                severity: None,
                what: "w".into(),
                detail: "d".into(),
                measure: None,
                extra: String::new(),
                first_fix: None,
                faces: vec![],
                at: [0.0; 3],
            },
        );
        let f = &h.finding;
        assert!(f.what.starts_with(&r.rules[id].title), "{id}: {}", f.what);
        let doc = f.why.source.document.clone().unwrap_or_default();
        assert!(
            !doc.is_empty()
                && (r.rules[id].source_checked || !r.rules[id].open.is_empty())
                && (r.rules[id].source_checked != doc.contains("not yet checked")),
            "{id}: {doc}"
        );
        // a rule of PAGES_NOT_READ is always said to the user as "page not yet checked"
        let unread = rules::PAGES_NOT_READ.iter().any(|(rule, _)| *rule == id);
        assert!(!unread || doc.contains("not yet checked"), "{id}: {doc}");
    }
}

#[test]
fn the_plastics_of_the_part_check_are_whole() {
    let t = data::materials().expect("materials");
    assert_eq!(material::check_table(&t), Vec::<String>::new());
    assert!(material::lookup(material::DEFAULT).is_ok());
    assert!(
        material::lookup(" PP ").is_ok(),
        "names are trimmed and lower-cased"
    );
    assert!(
        material::lookup("zamak-3").is_err(),
        "a metal is not a plastic of the part check"
    );
}

#[test]
fn the_part_check_reads_the_checked_values_of_the_material_table() {
    let t = data::materials().expect("materials");
    let (_, pp) = material::lookup("pp").expect("pp");
    let row = &t.rows["pp"];
    assert_eq!(
        pp.wall_mm,
        Some([
            row.values["wall"].min.unwrap_or(0.0),
            row.values["wall"].max.unwrap_or(0.0)
        ])
    );
    assert_eq!(pp.strip_pct, row.values["strip_undercut"].max);
    assert!(pp.draft_min.is_none() && pp.bend.is_none());
}

#[test]
fn an_open_wall_or_strip_limit_is_held_by_its_question_and_never_guessed() {
    // CamCraftLabs#609: no cited page gives the engineering resins a wall range, nor unfilled
    // PA66 a strip limit; their rows name the open question and the check takes them.
    for id in ["pom", "pa66", "pa66-gf", "pa6", "pa6-gf", "pc", "tpu"] {
        let (_, m) = material::lookup(id).expect(id);
        assert_eq!(m.wall_mm, None, "{id}");
        assert_eq!(m.wall_open.as_deref(), Some("OPEN-RESIN-WALL"), "{id}");
    }
    let (_, pa66) = material::lookup("pa66").expect("pa66");
    assert_eq!(
        (pa66.strip_pct, pa66.strip_open.as_deref()),
        (None, Some("OPEN-PA66-STRIP"))
    );
    let limits: Vec<(&str, f64)> = ["pom", "pa66-gf", "pa6", "pa6-gf", "pc", "tpu"]
        .iter()
        .map(|id| (*id, material::lookup(id).expect(id).1.strip_pct.expect(id)))
        .collect();
    assert_eq!(
        limits,
        [
            ("pom", 5.0),
            ("pa66-gf", 3.0),
            ("pa6", 5.0),
            ("pa6-gf", 2.0),
            ("pc", 2.0),
            ("tpu", 5.0)
        ]
    );
    // Glass-filled grades raise the draft limit to 1 deg and carry the bend note.
    for id in ["pa66-gf", "pa6-gf"] {
        let (_, m) = material::lookup(id).expect(id);
        assert_eq!(m.draft_min.and_then(|d| d.value), Some(1.0), "{id}");
        assert!(m.bend.is_some(), "{id}");
    }
    // A wall that is neither a range nor an open question is still refused.
    let row: mold::data::Row = serde_json::from_str(
        r#"{"name": "X", "kind": "plastic", "values": {
            "strip_undercut": {"max": 2, "unit": "%", "src": "menges", "page": "447", "checked": true}}}"#,
    )
    .expect("row");
    assert!(material::from_row("x", &row).is_err_and(|e| e.contains("no wall")));
}

#[test]
fn every_limit_of_the_table_is_read_by_the_code() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let code: String = [src.join("checks"), src]
        .iter()
        .flat_map(|dir| std::fs::read_dir(dir).expect("src"))
        .map(|e| e.expect("entry").path())
        .filter(|p| p.is_file())
        .map(|p| std::fs::read_to_string(p).expect("read"))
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
    // upper end of the Protolabs 40-60 % neighbouring-wall ratio.
    let r = rules::rules().expect("rules");
    let m = &r.rules["MOLD-THICK"];
    assert_eq!(m.limits.get("wall_ratio"), Some(&0.6));
    let why = &m.why;
    assert!(why.contains("our own choice"), "{why}");
    assert!(
        why.contains("Protolabs") && why.contains("40-60 %"),
        "{why}"
    );
    assert!(why.contains("MOLD-WALL-UNIFORM row"), "{why}");
}

#[test]
fn a_bad_limit_or_a_part_rule_without_a_suggestion_is_reported() {
    let json = r#"{"version": 1, "note": "test",
        "sources": {"b": {"kind": "book", "cite": "Author, A Book (Publisher, 2000)"}},
        "rules": {
          "T-1": {"severity": "costly", "title": "t", "why": "w", "numbers": "n", "processes": [],
            "source": "Author, A Book (Publisher, 2000), topic", "source_checked": true, "pages": ["12"],
            "suggestions": [{"fix": "f", "trade_off": "o"}], "limits": {"k": 0}},
          "T-2": {"severity": "costly", "title": "t", "why": "w", "numbers": "n", "processes": [],
            "source": "Author, A Book (Publisher, 2000), topic", "source_checked": true, "pages": ["12"],
            "suggestions": [], "limits": {"k": 1}}},
        "service_tips": {}, "open_questions": {}}"#;
    let r = rules::parse_rules(json).expect("parse");
    let p = rules::check_sources(&r);
    assert!(p.iter().any(|s| s.contains("T-1: a limit")), "{p:?}");
    assert!(
        p.iter()
            .any(|s| s.contains("T-2: a rule of the part check has no suggestion")),
        "{p:?}"
    );
    assert!(r.limit("T-2", "k").is_ok());
    assert!(r.limit("T-2", "nope").is_err());
}
