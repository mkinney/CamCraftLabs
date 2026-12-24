//! Casting-part English output regressions. Provenance: our pre-extraction output and fixtures.
#[path = "../../plugin-panel/tests/code_text/mod.rs"]
mod code_text;
mod common;
mod markup;

use machinability::cyl::CylGroup;
use machinability::geom::Sample;
use machinability::reader;
use mold::Settings;
use mold::cast_part;
use mold::catalog::CATALOGS;
use mold::data::{Value, materials};
use mold::rules::rules;
use mold::sample::Field;
use serde_json::{Value as Json, json};

fn rendered() -> Vec<Json> {
    let mut out = Vec::new();
    for process in ["gravity-permanent", "gravity-sand", "gravity-plaster"] {
        for name in ["draft", "hole_edge", "wall_uniform"] {
            let path = common::data(&format!("parts/{name}.brep.json"));
            let b = reader::load(&path).expect("part");
            let s = Settings {
                process: process.into(),
                material: "aluminium-a356".into(),
                ..Default::default()
            };
            let check = mold::check("catalog-part", &b, &s).expect("check");
            for f in check.report.findings {
                if [
                    "CAST-DRAFT",
                    "CAST-DRAFT-SAND",
                    "CAST-WALL",
                    "CAST-CORED-HOLE",
                ]
                .contains(&f.rule_id.as_str())
                {
                    out.push(json!([process, name, f]));
                }
            }
        }
    }
    let rules = rules().expect("rules");
    let field = Field {
        samples: vec![Sample {
            p: [1.0, 2.0, 3.0],
            n: [1.0, 0.0, 0.0],
            face: 0,
            w: 1.0,
        }],
        ray: vec![Some((1.234, 1))],
        facing: vec![-1.0],
        back: vec![[-1.0, 0.0, 0.0]],
        ball: vec![1.234],
        spacing: 2.0,
    };
    let b = reader::load(&common::data("parts/draft.brep.json")).expect("part");
    for radius in [1.234, 4.567, 15.678] {
        let hole = CylGroup {
            faces: vec![0],
            axis: [0.0, 0.0, 1.0],
            radius,
            depth: 10.0,
            centre: [1.234, 2.345, 3.456],
            angle: std::f64::consts::TAU,
        };
        for h in cast_part::cored_holes(&rules, &b, &field, &[hole], &Settings::default(), 0.0)
            .expect("holes")
        {
            out.push(json!(["hole", radius, h.finding]));
        }
    }
    let mut mats = materials().expect("materials");
    let row = mats.rows.get_mut("aluminium-a356").expect("metal");
    row.values.clear();
    for open in [None, Some("CAST-UNKNOWN".into())] {
        row.values.insert(
            "wall_sand".into(),
            Value {
                min: None,
                max: None,
                unit: None,
                text: None,
                src: None,
                page: None,
                checked: false,
                open,
            },
        );
        for h in cast_part::wall(&rules, &b, &field, "gravity-sand", row, Some(1.234)) {
            out.push(json!(["unknown wall", h.finding]));
        }
    }
    out
}

#[test]
fn casting_part_findings_keep_their_english_output() {
    let expected: Vec<Json> = include_str!("fixtures/cast_part_text.jsonl")
        .lines()
        .map(|line| serde_json::from_str(line).expect("fixture"))
        .collect();
    assert_eq!(rendered(), expected);
}

#[test]
fn casting_part_text_stays_in_the_catalog() {
    assert!(
        code_text::sources(std::path::Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/src"
        )))
        .iter()
        .any(|path| path.ends_with("cast_part.rs"))
    );
    let wrong: Vec<_> = code_text::literals(include_str!("../src/cast_part.rs"))
        .into_iter()
        .filter(|(_, text)| markup::is_text(text))
        .collect();
    assert!(wrong.is_empty(), "inline casting text: {wrong:?}");
    for (id, english) in CATALOGS
        .english
        .iter()
        .filter(|(id, _)| id.starts_with("cast_part."))
    {
        for language in ["", "unknown", "xx"] {
            assert_eq!(CATALOGS.text(language, id), *english, "{id}");
        }
    }
}

#[test]
fn value_qualifiers_and_citation_pages_keep_their_formatting() {
    let rules = rules().expect("rules");
    let mut value: Value = serde_json::from_value(json!({
        "min": 675, "max": 790, "unit": "C", "checked": true
    }))
    .expect("value");
    for (qualifier, expected) in [
        (None, "675-790 C"),
        (Some("under"), "under 675-790 C"),
        (Some("about"), "about 675-790 C"),
        (Some("remark"), "675-790 C (remark)"),
    ] {
        value.text = qualifier.map(str::to_owned);
        assert_eq!(cast_part::show(&value), expected);
    }
    for (page, expected) in [
        ("5", "no source, p. 5"),
        ("5-7", "no source, pp. 5-7"),
        ("5, 7", "no source, pp. 5, 7"),
        (" PDF p. 8 ", "no source, PDF p. 8"),
    ] {
        value.page = Some(page.into());
        assert_eq!(cast_part::cite(&rules, &value), expected);
    }
}
