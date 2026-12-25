//! The limits of another way to make the part (CamCraftLabs#1296): what is said in each material,
//! for a bend that no table covers, for a plate too thick for a tool, and under a way that saves
//! nothing.
//! Provenance: our own tests and our own parts (tools/solidcraft-parts/other-ways).

mod common;

use common::data;
use machinability::other_ways::{OtherWay, parse_own};
use machinability::{Analysis, Settings, analyze, reader};

fn rated_with(part: &str, s: &Settings) -> Analysis {
    let b = reader::load(&data(&format!("{part}.brep.json"))).expect("load");
    analyze(part, &b, s).expect("analyze")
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

/// A slice of a ring is no turned part in a material that is never bent either.
#[test]
fn a_look_alike_is_silent_in_other_materials_too() {
    for part in [
        "ring_pad",
        "curved_plate",
        "milled_frame",
        "chamfered_plate",
    ] {
        for material in ["acetal", "plywood", "cast-iron-gray"] {
            let w = rated_with(&format!("other-ways/{part}"), &of(material)).other_ways;
            assert!(w.iter().all(|w| w.id == "print"), "{part}, {material}");
        }
    }
}

/// "Do not mill it" needs a radius from a table; a plate with no flat leg is rolled.
#[test]
fn a_bend_that_no_table_covers_is_not_promised() {
    let text = |part: &str, material: &str| {
        let w = rated_with(&format!("other-ways/{part}"), &of(material)).other_ways;
        w[0].text()
    };
    let tight = text("thick_u", "aluminum-6061");
    assert!(!tight.contains("Do not mill"), "{tight}");
    assert!(tight.contains("probably too small"), "{tight}");
    assert!(tight.contains("needs 2.5 x its thickness, and this bend has 0.2 x"));
    let asked = text("thick_u", "steel-1018");
    assert!(!asked.contains("Do not mill"), "{asked}");
    assert!(asked.contains("ask the seller"), "{asked}");
    assert!(text("thick_u", "steel-sheet").contains("Do not mill"));
    let rolled = text("curved_plate", "aluminum-6061");
    assert!(
        rolled.contains("rolled to an inside radius of 195.00 mm"),
        "{rolled}"
    );
    assert!(
        !rolled.contains("grain") && !rolled.contains("vise"),
        "{rolled}"
    );
}

/// Each tool is named only up to the thickness and for the materials that its source gives.
#[test]
fn a_tool_is_named_only_for_a_thickness_that_it_cuts() {
    let tools = |part: &str, material: &str| {
        let s = Settings {
            own: parse_own("laser").expect("own"),
            ..of(material)
        };
        let w = rated_with(&format!("other-ways/{part}"), &s).other_ways;
        (w[0].tools.join(" "), w[0].have, w[0].text())
    };
    let (thin, have, text) = tools("gusset", "aluminum-6061");
    assert_eq!((thin.as_str(), have), ("waterjet laser saw", Some(true)));
    assert!(text.contains("plasma torch"), "{text}");
    let (thick, have, text) = tools("thick_outline", "aluminum-6061");
    assert_eq!((thick.as_str(), have), ("waterjet saw", Some(false)));
    assert!(
        !text.contains("laser") && !text.contains("plasma"),
        "{text}"
    );
    assert_eq!(tools("gusset", "copper-c110").0, "waterjet saw");
    assert_eq!(tools("gusset", "plywood").0, "saw");
}

#[test]
fn the_joint_and_the_stock_fit_the_material() {
    let text = |part: &str, material: &str| {
        let w = rated_with(&format!("other-ways/{part}"), &of(material)).other_ways;
        w.iter().map(OtherWay::text).collect::<Vec<_>>().join(" ")
    };
    assert!(text("post_on_base", "aluminum-6061").contains("rivet or weld"));
    let hard = text("post_on_base", "aluminum-7075");
    assert!(hard.contains("pin or rivet") && !hard.to_lowercase().contains("weld"));
    let wood = text("post_on_base", "plywood");
    assert!(wood.contains("screw or pin") && !wood.to_lowercase().contains("weld"));
    assert!(text("open_tray", "aluminum-6061").contains("a casting"));
    assert!(!text("open_tray", "plywood").contains("a casting"));
}

/// "Wastes less" only below a way that does: not below a print, and not below a bar for a thin ring.
#[test]
fn the_waste_line_points_up_only_to_a_way_that_saves() {
    let last = |part: &str, material: &str| {
        let w = rated_with(&format!("other-ways/{part}"), &of(material)).other_ways;
        (ids(&w).join(" "), w[w.len() - 1].detail.clone())
    };
    let (ways, ring) = last("thin_ring", "aluminum-6061");
    assert_eq!(ways, "turn waste");
    assert!(ring.contains("such as a tube"), "{ring}");
    let (ways, tray) = last("open_tray", "acetal");
    assert_eq!(ways, "print waste");
    assert!(tray.contains("nearer to the shape"), "{tray}");
    assert!(last("l_bracket", "aluminum-6061").1.contains("wastes less"));
}
