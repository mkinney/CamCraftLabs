//! The material list of CamCraftLabs#289: the groups in their order, each from the easiest to the
//! hardest to cut, the shop names that a search finds, every new material with its rating and a
//! printed page, the notes on wood and composites (no score change), the stricter wall for wood,
//! and the checks of the table. The CLI and MCP: tests/materials_cli.rs. Our own test.

mod common;

use common::data;
use findings::Severity;
use machinability::material_list::{GROUPS, check, check_table, list, search};
use machinability::rules::rules;
use machinability::{Settings, analyze_file, material};

/// The materials that CamCraftLabs#289 adds: id, list group, rating (none for a non-metal).
const NEW: [(&str, &str, Option<f64>); 20] = [
    ("aluminum-6063", "Aluminium", Some(190.0)),
    ("aluminum-2024", "Aluminium", Some(150.0)),
    ("aluminum-cast-a356", "Aluminium", Some(140.0)),
    ("bronze-c932", "Copper alloys", Some(210.0)),
    ("copper-c110", "Copper alloys", Some(60.0)),
    ("steel-a36", "Steel", Some(72.0)),
    ("tool-steel-o1", "Steel", Some(44.0)),
    ("tool-steel-a2", "Steel", Some(44.0)),
    ("cast-iron-gray", "Cast iron", Some(70.0)),
    ("acrylic", "Plastics", None),
    ("hdpe-uhmw", "Plastics", None),
    ("abs", "Plastics", None),
    ("pvc", "Plastics", None),
    ("g10-fr4", "Plastics", None),
    ("softwood", "Wood and composites", None),
    ("hardwood", "Wood and composites", None),
    ("plywood", "Wood and composites", None),
    ("mdf", "Wood and composites", None),
    ("phenolic", "Wood and composites", None),
    ("carbon-fibre", "Wood and composites", None),
];

fn with(material: &str) -> Settings {
    Settings {
        material: material.into(),
        ..Settings::default()
    }
}

fn r() -> machinability::rules::Rules {
    rules().unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn the_shipped_table_passes_its_checks() {
    assert_eq!(check_table(&r()), Vec::<String>::new());
}

#[test]
fn the_groups_come_in_the_order_of_the_issue_and_the_default_stays() {
    let l = list().expect("list");
    let mut groups: Vec<&str> = Vec::new();
    for e in &l {
        if groups.last() != Some(&e.group.as_str()) {
            groups.push(&e.group);
        }
    }
    assert_eq!(groups, GROUPS);
    assert_eq!(
        GROUPS,
        [
            "Aluminium",
            "Copper alloys",
            "Steel",
            "Stainless",
            "Cast iron",
            "Titanium and nickel alloys",
            "Plastics",
            "Wood and composites"
        ]
    );
    let defaults: Vec<&str> = l
        .iter()
        .filter(|e| e.default)
        .map(|e| e.id.as_str())
        .collect();
    assert_eq!(defaults, [material::DEFAULT]);
    assert_eq!(material::DEFAULT, "aluminum-6061");
    assert_eq!(l[0].id, "aluminum-6061", "the default leads the list");
    // ids() (the plugin's dialog) gives the same order
    let ids: Vec<String> = l.iter().map(|e| e.id.clone()).collect();
    assert_eq!(material::ids().expect("ids"), ids);
}

#[test]
fn inside_a_group_the_rated_materials_go_from_the_easiest_to_the_hardest() {
    let l = list().expect("list");
    for g in GROUPS {
        let ratings: Vec<f64> = l
            .iter()
            .filter(|e| e.group == g)
            .filter_map(|e| e.material.rating)
            .collect();
        assert!(ratings.windows(2).all(|w| w[0] >= w[1]), "{g}: {ratings:?}");
    }
    let ids = |g: &str| -> Vec<String> {
        l.iter()
            .filter(|e| e.group == g)
            .map(|e| e.id.clone())
            .collect()
    };
    assert_eq!(
        ids("Copper alloys"),
        ["brass-c360", "bronze-c932", "copper-c110"]
    );
    assert_eq!(
        ids("Steel"),
        [
            "steel-12l14",
            "steel-a36",
            "steel-1018",
            "steel-sheet",
            "steel-4140",
            "steel-1045",
            "tool-steel-o1",
            "tool-steel-a2"
        ]
    );
    assert_eq!(
        ids("Wood and composites"),
        [
            "softwood",
            "plywood",
            "mdf",
            "hardwood",
            "phenolic",
            "carbon-fibre"
        ]
    );
}

#[test]
fn every_new_material_is_in_its_group_with_its_rating_and_a_printed_page() {
    let l = list().expect("list");
    for (id, group, rating) in NEW {
        let e = l
            .iter()
            .find(|e| e.id == id)
            .unwrap_or_else(|| panic!("{id} is not in the list"));
        assert_eq!(e.group, group, "{id}");
        assert_eq!(e.material.rating, rating, "{id}");
        assert!(e.material.rating_source.contains("p. "), "{id}");
        material::lookup(id).unwrap_or_else(|err| panic!("{id}: {err}"));
        // it analyzes, and the factor follows from the rating (floor 0.6)
        let a = analyze_file(&data("parts/clean.brep.json"), &with(id)).expect("analyze");
        let want = rating.map_or(1.0, |r| 0.6 + 0.4 * (r / 100.0).min(1.0));
        assert!((a.material_factor - want).abs() < 1e-9, "{id}");
        assert_eq!(a.material, id);
    }
}

#[test]
fn the_names_carry_the_shop_names_and_a_search_finds_them() {
    let name = |id: &str| material::lookup(id).expect(id).1.name;
    assert_eq!(name("steel-1018"), "Mild steel 1018 (cold-rolled / CRS)");
    assert_eq!(name("steel-12l14"), "Free-machining steel 12L14 (leaded)");
    assert_eq!(name("steel-a36"), "Hot-rolled steel A36");
    assert_eq!(name("acetal"), "Delrin / acetal (POM)");
    assert_eq!(name("acrylic"), "Acrylic (PMMA)");
    assert_eq!(name("hdpe-uhmw"), "UHMW / HDPE");
    let found = |q: &str| -> Vec<String> {
        search(q)
            .expect("search")
            .into_iter()
            .map(|e| e.id)
            .collect()
    };
    for (q, id) in [
        ("crs", "steel-1018"),
        ("cold rolled", "steel-1018"),
        ("A36", "steel-a36"),
        ("hrs", "steel-a36"),
        ("hot rolled", "steel-a36"),
        ("Delrin", "acetal"),
        ("plexiglass", "acrylic"),
        ("uhmw", "hdpe-uhmw"),
        ("baltic birch", "plywood"),
        ("maple", "hardwood"),
        ("C93200", "bronze-c932"),
        ("fr4", "g10-fr4"),
        ("micarta", "phenolic"),
    ] {
        assert!(found(q).contains(&id.to_string()), "{q}: {:?}", found(q));
    }
    assert_eq!(found("stainless 30"), ["stainless-303", "stainless-304"]);
    assert!(found("unobtainium").is_empty());
    assert_eq!(found("").len(), list().expect("list").len());
}

#[test]
fn wood_gets_a_note_on_dust_and_grain_and_no_score_change() {
    for id in ["softwood", "hardwood", "plywood", "mdf"] {
        let a = analyze_file(&data("parts/clean.brep.json"), &with(id)).expect("analyze");
        assert_eq!(a.score, 100.0, "{id}");
        assert_eq!(a.material_factor, 1.0, "{id}");
        assert!(
            a.deductions.iter().all(|d| d.rule_id != "MACH-MATERIAL"),
            "{id}"
        );
        let f: Vec<_> = a
            .report
            .findings
            .iter()
            .filter(|f| f.rule_id == "MACH-MATERIAL")
            .collect();
        assert_eq!(f.len(), 1, "{id}");
        assert_eq!(f[0].severity, Severity::Note, "{id}");
        f[0].validate().expect("complete finding");
        let text = &f[0].why.text;
        assert!(text.contains("dust"), "{id}: {text}");
        assert!(text.contains("Filson et al. p. 147"), "{id}: {text}");
        assert!(text.contains("The score does not change"), "{id}: {text}");
    }
    let text = |id: &str| {
        analyze_file(&data("parts/clean.brep.json"), &with(id))
            .expect("analyze")
            .report
            .findings[0]
            .why
            .text
            .clone()
    };
    assert!(text("hardwood").contains("grain"));
    assert!(text("softwood").contains("grain"));
    assert!(text("phenolic").contains("layers"));
    assert!(text("carbon-fibre").contains("dust"));
    assert!(text("g10-fr4").contains("carbide"));
}

#[test]
fn wood_and_soft_plastics_get_the_thicker_least_wall_and_laminates_do_not() {
    let s = Settings::default();
    for id in [
        "softwood",
        "hardwood",
        "plywood",
        "mdf",
        "hdpe-uhmw",
        "pvc",
        "abs",
        "acrylic",
    ] {
        let (_, m) = material::lookup(id).expect(id);
        assert!(
            (material::apply(&s, &m).min_wall - 1.5 * s.min_wall).abs() < 1e-9,
            "{id}"
        );
    }
    for id in ["g10-fr4", "phenolic", "carbon-fibre", "cast-iron-gray"] {
        let (_, m) = material::lookup(id).expect(id);
        assert_eq!(material::apply(&s, &m).min_wall, s.min_wall, "{id}");
    }
    // the plastics keep the shallower drilled hole; wood does not get it (no source gives one)
    let (_, pvc) = material::lookup("pvc").expect("pvc");
    assert!((material::apply(&s, &pvc).max_hole_ratio - 2.0).abs() < 1e-3);
    let (_, oak) = material::lookup("hardwood").expect("oak");
    assert_eq!(material::apply(&s, &oak).max_hole_ratio, s.max_hole_ratio);
}

#[test]
fn tool_steel_copper_and_cast_iron_lower_the_score_and_say_why() {
    let a = analyze_file(&data("parts/clean.brep.json"), &with("tool-steel-o1")).expect("analyze");
    assert!((a.material_factor - 0.776).abs() < 1e-9);
    assert!((a.score - 77.6).abs() < 1e-9, "{}", a.score);
    let f = &a.report.findings[0];
    assert_eq!(
        (f.rule_id.as_str(), f.severity),
        ("MACH-MATERIAL", Severity::Costly)
    );
    assert!(
        f.why.text.contains("Machinery's Handbook p. 1001"),
        "{}",
        f.why.text
    );
    let a = analyze_file(&data("parts/clean.brep.json"), &with("copper-c110")).expect("analyze");
    assert_eq!(a.report.findings[0].severity, Severity::Note);
    assert!(a.report.findings[0].why.text.contains("non-ferrous"));
    let a = analyze_file(&data("parts/clean.brep.json"), &with("cast-iron-gray")).expect("analyze");
    assert!(a.report.findings[0].why.text.contains("cast iron (ISO K)"));
    // a metal at or above B1112 still has no finding
    let a = analyze_file(&data("parts/clean.brep.json"), &with("bronze-c932")).expect("analyze");
    assert!(a.report.findings.is_empty());
}

#[test]
fn a36_takes_the_hot_rolled_plate_rating_of_its_catalogue_page() {
    let (_, m) = material::lookup("steel-a36").expect("a36");
    assert_eq!(m.rating, Some(72.0));
    assert!(
        m.rating_source
            .starts_with("Metal Supermarkets p. 65: hot-rolled"),
        "{}",
        m.rating_source
    );
    assert!(m.rating_source.contains("pp. 93, 127"));
    let a = analyze_file(&data("parts/clean.brep.json"), &with("steel-a36")).expect("analyze");
    // 0.6 + 0.4 x 0.72
    assert!((a.material_factor - 0.888).abs() < 1e-9);
    let f = &a.report.findings[0];
    assert_eq!(
        (f.rule_id.as_str(), f.severity),
        ("MACH-MATERIAL", Severity::Note)
    );
    assert!(
        f.why.text.contains("Metal Supermarkets p. 65"),
        "{}",
        f.why.text
    );
}

/// A table with all eight groups; `body` gives the Aluminium ids and the materials.
fn table(aluminium: &str, materials: &str, swap: bool) -> String {
    let mut groups: Vec<String> = GROUPS
        .iter()
        .map(|g| {
            let ids = if *g == "Aluminium" { aluminium } else { "" };
            format!(r#"{{ "group": "{g}", "ids": [{ids}] }}"#)
        })
        .collect();
    if swap {
        groups.swap(0, 1);
    }
    format!(
        r#"{{ "default": "a", "list": [{}], "materials": {{ {materials} }} }}"#,
        groups.join(", ")
    )
}

fn row(rating: &str, source: &str) -> String {
    format!(
        r#"{{ "name": "n", "group": "N", "rating": {rating}, "rating_source": "{source}", "wall_factor": 1.0, "hole_ratio_factor": 1.0, "coolant": {{ "need": "mist", "why": "w", "source": "MH 28e p. 1115" }} }}"#
    )
}

#[test]
fn the_check_refuses_a_wrong_order_a_missing_group_and_a_source_without_a_page() {
    let rules = r();
    let good = table(
        r#""a", "b""#,
        &format!(
            r#""a": {}, "b": {}"#,
            row("200", "TMEH p. 11-4: x"),
            row("100", "Rolled Alloys 72")
        ),
        false,
    );
    let t = material::parse_table(&good).expect("good table");
    assert_eq!(check(&t, &rules), Vec::<String>::new());

    let bad = table(
        r#""a", "b""#,
        &format!(
            r#""a": {}, "b": {}, "c": {}"#,
            row("100", "Bralla p. 1.47: x"),
            row("200", "Bralla: no page"),
            row("null", "Somebody p. 3: y")
        ),
        true,
    );
    let t = material::parse_table(&bad).expect("bad table");
    let problems = check(&t, &rules).join("\n");
    for want in [
        "list groups",
        "b (rating 200) comes after a (rating 100)",
        "cites the book Bralla without its printed page",
        "c is in no list group",
        "'Somebody p. 3: y' does not start with a source of MACH-MATERIAL",
    ] {
        assert!(problems.contains(want), "{want}:\n{problems}");
    }
}
