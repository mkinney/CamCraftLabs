//! Another way to make the part (CamCraftLabs#1296): each of the six cases speaks on its made-up
//! part and is silent on a look-alike that is right to mill, the flat piece of a bent part is the
//! one that SolidCraft's own unfolding gives, and the stored parts get the advice listed here.
//! Provenance: our own tests and our own parts (tools/solidcraft-parts/other-ways); flat.json is
//! what SolidCraft answered about them.

mod common;
#[path = "common/turned.rs"]
mod turned;

use common::data;
use machinability::other_ways::{OtherWay, parse_own, table};
use machinability::{Analysis, Settings, analyze, mcp, page, reader, shop, textout};
use std::collections::BTreeMap;

const BENT: [&str; 7] = [
    "hinge_leaf",
    "l_bracket",
    "thick_u",
    "two_way_bracket",
    "u_channel",
    "window_bracket",
    "z_bracket",
];

fn rated_with(part: &str, s: &Settings) -> Analysis {
    let b = reader::load(&data(&format!("{part}.brep.json"))).expect("load");
    analyze(part, &b, s).expect("analyze")
}

fn ways(part: &str) -> Vec<OtherWay> {
    rated_with(&format!("other-ways/{part}"), &Settings::default()).other_ways
}

fn ids(ways: &[OtherWay]) -> Vec<&str> {
    ways.iter().map(|w| w.id.as_str()).collect()
}

fn of(material: &str) -> Settings {
    Settings {
        material: material.into(),
        ..Settings::default()
    }
}

#[test]
fn each_case_speaks_and_its_look_alike_stays_a_milled_part() {
    for (part, want) in [
        ("hinge_leaf", &["bend"][..]),
        ("l_bracket", &["bend", "waste"]),
        ("two_way_bracket", &["bend", "waste"]),
        ("u_channel", &["bend", "waste"]),
        ("z_bracket", &["bend", "waste"]),
        ("window_bracket", &["bend", "waste"]),
        ("thick_u", &["bend"]),
        ("curved_plate", &["bend"]),
        ("machined_angle", &[]),
        ("milled_frame", &[]),
        ("square_tube", &["waste"]),
        ("ribbed_flange", &[]),
        ("turned_pin", &["turn"]),
        ("split_collar", &["turn"]),
        ("thin_ring", &["turn", "waste"]),
        ("block_with_boss", &[]),
        ("ring_pad", &[]),
        ("gusset", &["plate"]),
        ("thick_outline", &["plate"]),
        ("gusset_pocket", &[]),
        ("chamfered_plate", &[]),
        ("countersunk_plate", &[]),
        ("neck_blocks", &["pieces"]),
        ("waisted_block", &[]),
        ("post_on_base", &["pieces", "waste"]),
        ("stepped_block", &[]),
        ("open_tray", &["waste"]),
        ("shallow_tray", &[]),
        ("sensor_clip", &[]),
    ] {
        assert_eq!(ids(&ways(part)), want, "{part}");
    }
}

/// SolidCraft's `sheet.flat_pattern` with the same neutral axis is the reference.
#[test]
fn the_flat_piece_is_the_one_that_solidcraft_unfolds() {
    let text = std::fs::read_to_string(data("other-ways/flat.json")).expect("flat.json");
    let json: serde_json::Value = serde_json::from_str(&text).expect("json");
    let sizes: BTreeMap<String, [f64; 3]> =
        serde_json::from_value(json["flat_size_mm"].clone()).expect("sizes");
    assert_eq!(sizes.keys().collect::<Vec<_>>(), BENT.each_ref());
    for (part, want) in sizes {
        let got = ways(&part)[0].size.expect("a size");
        for (g, w) in got.iter().zip(want) {
            assert!(
                (g - w).abs() < 0.002,
                "{part}: {got:?}, SolidCraft {want:?}"
            );
        }
    }
}

#[test]
fn a_part_that_is_turned_in_space_gets_the_same_advice() {
    for part in BENT.into_iter().chain([
        "turned_pin",
        "split_collar",
        "gusset",
        "neck_blocks",
        "post_on_base",
    ]) {
        let b = reader::load(&data(&format!("other-ways/{part}.brep.json"))).expect("load");
        let straight = ways(part);
        let turned = analyze(part, &turned::turn(&b, 30.0), &Settings::default()).expect("analyze");
        assert_eq!(ids(&straight), ids(&turned.other_ways), "{part}");
        assert_eq!(straight[0].detail, turned.other_ways[0].detail, "{part}");
        for (a, b) in straight.iter().zip(&turned.other_ways) {
            let near =
                |x: [f64; 3], y: [f64; 3]| x.iter().zip(y).all(|(x, y)| (x - y).abs() < 0.01);
            assert_eq!(a.size.is_some(), b.size.is_some(), "{part}");
            assert!(a.size.zip(b.size).is_none_or(|(x, y)| near(x, y)), "{part}");
        }
    }
}

#[test]
fn the_pieces_and_the_rest_for_the_mill_are_named() {
    let post = &ways("post_on_base")[0];
    assert!(
        post.detail
            .contains("90.0 x 20.0 x 20.0 mm; 100.0 x 60.0 x 10.0 mm"),
        "{}",
        post.detail
    );
    assert_eq!(post.faces.len(), 1);
    let pin = &ways("turned_pin")[0];
    assert!(
        pin.what.contains("30.0 mm thick and 80.0 mm long"),
        "{}",
        pin.what
    );
    assert!(
        pin.detail
            .contains("not round: 1; holes beside the axis: 1"),
        "{}",
        pin.detail
    );
}

/// The least radius comes from the material's own rows, else from the rows of other-ways.json, and
/// with neither the text asks instead of giving a number.
#[test]
fn the_tightest_bend_is_held_against_the_material() {
    let detail = |material: &str| {
        let w = rated_with("other-ways/l_bracket", &of(material)).other_ways;
        (w[0].detail.clone(), w[0].sources.clone())
    };
    let (steel, from) = detail("steel-sheet");
    assert!(steel.contains("takes 2.00 mm or more"), "{steel}");
    assert_eq!(from.len(), 2);
    let (hard, from) = detail("aluminum-6061");
    assert!(hard.contains("needs 5.00 mm or more"), "{hard}");
    assert!(from[1].ends_with("p. 9"), "{from:?}");
    let (other, from) = detail("steel-1018");
    assert!(other.contains("ask the seller"), "{other}");
    assert_eq!(from.len(), 1);
}

#[test]
fn only_a_metal_sheet_is_bent_and_no_laser_is_named_for_a_plastic() {
    for material in ["acetal", "plywood", "aluminum-cast-a356", "cast-iron-gray"] {
        let w = rated_with("other-ways/l_bracket", &of(material)).other_ways;
        assert!(!ids(&w).contains(&"bend"), "{material}");
    }
    let w = rated_with("other-ways/gusset", &of("pvc")).other_ways;
    assert!(!w[0].text().contains("laser"), "{}", w[0].text());
    assert!(!w[0].tools.contains(&"laser".to_string()));
}

#[test]
fn a_print_comes_first_for_a_plastic_or_a_prototype_that_is_no_simple_block() {
    let print = |part: &str, s: &Settings| {
        let w = rated_with(&format!("other-ways/{part}"), s).other_ways;
        ids(&w).contains(&"print")
    };
    assert!(print("sensor_clip", &of("acetal")));
    assert!(!print("sensor_clip", &Settings::default()));
    assert!(!print("stepped_block", &of("acetal")));
    let fine = Settings {
        finish_ra: 0.8,
        ..of("acetal")
    };
    assert!(!print("sensor_clip", &fine));
    let prototype = Settings {
        prototype: true,
        ..Settings::default()
    };
    assert!(print("sensor_clip", &prototype));
}

#[test]
fn the_ways_that_the_owner_can_do_come_first() {
    let with = |own: &str| {
        let s = Settings {
            prototype: true,
            own: parse_own(own).expect("own"),
            ..Settings::default()
        };
        rated_with("other-ways/l_bracket", &s).other_ways
    };
    assert_eq!(ids(&with("")), ["bend", "print", "waste"]);
    assert_eq!(ids(&with("vise")), ["bend", "print", "waste"]);
    let printer = with("mill, Printer");
    assert_eq!(ids(&printer), ["print", "bend", "waste"]);
    assert_eq!(
        (printer[0].have, printer[1].have, printer[2].have),
        (Some(true), Some(false), None)
    );
    assert!(printer[1].text().contains("a shop can do it"));
    let e = parse_own("lathe, anvil").expect_err("no anvil");
    assert!(e.contains("'anvil'") && e.contains("waterjet"), "{e}");
}

/// The advice stands above the findings in each report, and it is no finding.
#[test]
fn it_stands_above_the_findings_and_is_none() {
    let b = reader::load(&data("other-ways/hinge_leaf.brep.json")).expect("load");
    let a = analyze("hinge_leaf.step", &b, &Settings::default()).expect("analyze");
    let first = "This is a bent strip. Do not mill it: cut a flat piece of 3.0 x 40.0 x 84.8 mm";
    let finding = "MACH-SHEET-PART";
    let reports = [
        textout::text(&a, textout::Options::default()),
        textout::markdown(&a, textout::Options::default()),
        page::html(&b, &a),
        shop::report(&a, &shop::face_numbers(&a)).to_markdown(),
    ];
    for r in &reports {
        let flat = r.split_whitespace().collect::<Vec<_>>().join(" ");
        let (at, found) = (flat.find(first), flat.find(finding));
        assert!(at.is_some(), "{r}");
        assert!(found.is_none() || at < found, "{r}");
    }
    assert!(
        a.report
            .findings
            .iter()
            .all(|f| f.rule_id.starts_with("MACH-"))
    );
    let plain = analyze(
        "part",
        &reader::load(&data("parts/clean.brep.json")).expect("load"),
        &Settings::default(),
    );
    let json = serde_json::to_value(plain.expect("analyze")).expect("json");
    assert!(json.get("other_ways").is_none());
}

/// Every stored part of this tool: the parts that are not here get no advice.
#[test]
fn the_stored_parts_get_this_advice() {
    let want: BTreeMap<&str, Vec<&str>> = [
        ("parts/round_bar", vec!["turn"]),
        ("parts/sheet_bracket", vec!["bend", "waste"]),
        ("parts/sheet_holes_bad", vec!["bend", "waste"]),
        ("parts/sheet_holes_channel", vec!["bend", "waste"]),
        ("parts/sheet_holes_ok", vec!["bend", "waste"]),
        ("parts/slot_plate", vec!["plate"]),
        ("solidcraft/slot_plate", vec!["plate"]),
    ]
    .into();
    let mut count = 0;
    for dir in ["parts", "solidcraft"] {
        for e in std::fs::read_dir(data(dir)).expect("dir").flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let Some(name) = name.strip_suffix(".brep.json") else {
                continue;
            };
            let part = format!("{dir}/{name}");
            let a = rated_with(&part, &Settings::default());
            let none = Vec::new();
            assert_eq!(
                &ids(&a.other_ways),
                want.get(part.as_str()).unwrap_or(&none),
                "{part}"
            );
            count += 1;
        }
    }
    assert!(count >= 45, "{count} parts");
}

#[test]
fn the_numbers_about_bending_name_their_page() {
    let t = table().expect("table");
    assert_eq!(t.neutral_axis.k, 0.445);
    assert!(t.neutral_axis.source.contains("aircraftsystemstech.com"));
    assert!(t.bend_radius.source.ends_with("p. 9"));
    for (id, rows) in &t.bend_radius.rows {
        let (_, m) = machinability::material::lookup(id).expect("a material of the list");
        assert!(m.bend_k.is_empty(), "{id} has two sets of radii");
        assert!(
            rows.windows(2)
                .all(|w| w[0].up_to < w[1].up_to && w[0].k <= w[1].k),
            "{id}"
        );
    }
    let cuts = t.cut.rows.iter().flat_map(|r| &r.materials);
    for id in t.not_bent.iter().chain(cuts).chain(&t.weld.materials) {
        machinability::material::lookup(id).expect("a material of the list");
    }
    let pages = t.cut.rows.iter().map(|r| &r.source).chain(&t.weld.sources);
    // The publisher and the title, with no web address: the example pages of the site show these
    // lines, and its check lets no host name through.
    let named = |s: &String| s.contains(", ") && !s.contains(".com") && !s.contains(".edu");
    assert!(pages.into_iter().all(named));
}

#[test]
fn an_agent_can_say_what_is_there() {
    let s = mcp::settings_from(&serde_json::json!({"own": ["lathe", "vise"], "prototype": true}));
    let s = s.expect("settings");
    assert_eq!(
        (s.own, s.prototype),
        (vec!["lathe".to_string(), "vise".into()], true)
    );
    for bad in [
        serde_json::json!({"own": "lathe"}),
        serde_json::json!({"own": ["anvil"]}),
        serde_json::json!({"prototype": "yes"}),
    ] {
        assert!(mcp::settings_from(&bad).is_err(), "{bad}");
    }
}
