//! mold: the mold design data of the mold research (CamCraftLabs#231: the rule table, processes,
//! materials and machines, each value with its source and printed page) and the part check
//! (CamCraftLabs#232): a part along a pull direction with a flat parting plane, checked for
//! draft, undercuts, walls, corners, ribs and bosses, as findings in the shared form of the
//! `findings` crate. The part is read like `machinability` reads it (STEP through the reader
//! container, a SolidCraft design through SolidCraft headless).
//! Provenance: our own code and rule texts; the numbers and their sources are named in
//! data/mold/, from docs/decisions/226-mold-research.md. The shot, clamp and machine fit
//! (CamCraftLabs#233) is in `fit`; the two-plate mold as a SolidCraft command script
//! (CamCraftLabs#234) in `make` and `make_script`, its gate types (CamCraftLabs#577) in
//! `make_gate`, the three-plate mold of a pin gate (CamCraftLabs#608) in `make_three_plate`;
//! gravity casting (CamCraftLabs#235) in
//! `cast` (the CAST-* part checks), `cast_feed` (the feed system's sizes), `cast_make` (the
//! mold), `cast_junction` (hot spots where walls meet, CamCraftLabs#646, on the cuts of
//! `section`), `cast_riser`, `cast_path` and `cast_core` (feeders, the way of the feed and
//! floating cores, found by `cast_space` on `cast_columns`, CamCraftLabs#1406), `cast_sand`
//! (thin sand between two metal faces), `cast_thin_feed` (a thin section far from
//! a feeder, with the way to it in `cast_thin_way`) and `cast_findings` (the feed and melt checks of the mold); the same mold cast in
//! epoxy (`epoxy`) and the silicone molds of resin and pewter casting (`silicone`,
//! `silicone_findings`, `silicone_script`, `silicone_vents`) are CamCraftLabs#236; the page and
//! its pictures (CamCraftLabs#237) in `page`, `picture` and `render_cli`; the gate, weld-line
//! and vent hints (CamCraftLabs#571) in `hints`, from the fill estimate of `flow`; an undercut
//! that a side action frees (CamCraftLabs#569) in `side_action`; the web beside a hole
//! (CamCraftLabs#613) in `hole_edge`; rotational molding of hollow parts (CamCraftLabs#618) in
//! `rotational`, `rotational_skin`, `rotational_part` and `rotational_size`; molded rubber
//! (CamCraftLabs#619) in `rubber`, `rubber_knife` and `rubber_part`; marked molded threads
//! (CamCraftLabs#644) in `thread`; molded lettering (CamCraftLabs#620, MOLD-TEXT) in `text` and
//! `text_find`; the air that a silicone mold traps (CamCraftLabs#961) in `air`, `air_columns`,
//! `air_crowns`, `air_fine`, `air_level`, `air_mesh`, `air_text` and `air_cli`; the look at a finished silicone mold in `finished`, `finished_gap`, `finished_open` and `finished_scale`, and at its rigid shell in `shell`, `shell_hook`, `shell_room` and `shell_points`; what the demolding stretch of `stretch` is compared with, for one silicone or two layers, in `stretch_layers`; the check of a part for a silicone mold as a process of `mold check` (trapped air, stretch and the bubble estimate together) in `silicone_check`, with what the user says in `silicone_ask`, the liquids in `silicone_liquid`, the two ways up and the six that are tried in `silicone_ways`, the thinnest wall, the vents and the amounts in `silicone_extra`, the narrowest space of the part in `silicone_gaps`, and the trapped air held against the stretch in `silicone_agree`; the texts of the findings (CamCraftLabs#711) in `catalog`.

/// The rule files and the sketches, as build.rs collects them (CamCraftLabs#695).
mod collected {
    include!(concat!(env!("OUT_DIR"), "/collected.rs"));
}

mod abrupt;
pub mod air;
pub mod air_cli;
mod air_columns;
mod air_crowns;
mod air_fine;
mod air_level;
mod air_mesh;
pub mod air_text;
mod air_width;
mod axis;
pub mod boss_gaps;
mod boss_height;
pub mod bosses;
pub mod bubbles;
pub mod bubbles_cli;
pub mod cards;
pub mod cast;
mod cast_columns;
pub mod cast_core;
pub mod cast_feed;
pub mod cast_findings;
pub mod cast_junction;
pub mod cast_layout;
pub mod cast_make;
pub mod cast_notes;
pub mod cast_part;
mod cast_path;
mod cast_riser;
pub mod cast_sand;
mod cast_space;
mod cast_square;
mod cast_thin_feed;
mod cast_thin_way;
pub mod catalog;
pub mod check;
pub mod checks;
mod copies;
pub mod core_way;
pub mod corner_out;
pub mod corners;
pub mod data;
pub mod data_texts;
pub mod draft;
mod edge_normals;
#[cfg(test)]
mod edge_normals_tests;
pub mod epoxy;
mod faceids;
pub mod finished;
pub mod finished_cli;
pub mod finished_gap;
mod finished_open;
mod finished_scale;
pub mod fit;
mod fit_checks;
mod fit_flow;
pub mod flow;
#[cfg(test)]
mod freeform_crease_tests;
pub mod gate_place;
pub mod gate_side;
pub mod gate_weld;
mod gusset_braced;
pub mod gussets;
pub mod hinge;
mod hinge_judge;
pub mod hints;
pub mod hit;
pub mod hole_edge;
pub mod hole_floors;
mod hole_side;
pub mod make;
pub mod make_cavities;
pub mod make_checks;
pub mod make_cli;
pub mod make_feed;
pub mod make_gate;
mod make_gate_tunnel;
pub mod make_pin;
pub mod make_plan;
pub mod make_runner;
pub mod make_runner_shape;
pub mod make_script;
mod make_three_parts;
pub mod make_three_plate;
pub mod material;
pub mod mcp;
pub mod melt;
mod melt_ball;
mod melt_fill;
mod melt_grid;
mod melt_join;
mod melt_last;
mod melt_weld;
pub mod mesh;
pub mod page;
mod partial;
pub mod parting;
pub mod picture;
mod picture_size;
pub mod pour;
pub mod press;
mod readings;
mod rect;
mod refine;
mod release;
pub mod render_cli;
mod repeat;
pub mod rib_limits;
pub mod rib_spacing;
pub mod rib_tip;
pub mod ribs;
mod ring;
pub mod rotational;
pub mod rotational_part;
pub mod rotational_size;
pub mod rotational_skin;
mod round_end;
mod round_radius;
mod rounds;
pub mod rubber;
mod rubber_flat;
#[cfg(test)]
mod rubber_flat_tests;
mod rubber_knife;
mod rubber_part;
mod rubber_round;
mod rubber_tip;
pub mod rules;
pub mod sample;
pub mod score;
pub mod section;
pub mod settings;
pub mod shape;
mod shape_turn;
mod sharp;
mod sharp_cubic;
#[cfg(test)]
mod sharp_edge_tests;
pub mod shell;
pub mod shell_cli;
pub mod shell_hook;
mod shell_points;
mod shell_room;
pub mod shop;
pub mod shutoff;
pub mod side_action;
pub mod silicone;
pub mod silicone_agree;
pub mod silicone_ask;
pub mod silicone_check;
pub mod silicone_core;
pub mod silicone_extra;
mod silicone_findings;
pub mod silicone_gaps;
pub mod silicone_liquid;
pub mod silicone_script;
pub mod silicone_vents;
pub mod silicone_ways;
pub mod snap;
pub mod snap_root;
mod spread;
pub mod stretch;
pub mod stretch_cli;
mod stretch_joint;
mod stretch_layers;
mod stretch_loops;
mod stretch_opening;
mod stretch_section;
mod stretch_space;
#[cfg(test)]
mod tangent_round_tests;
pub mod text;
pub mod text_find;
pub mod thread;
pub mod topo;
pub mod undercut;
pub mod undercut_find;
pub mod voxels;
pub mod wall_var;
pub mod walls;
mod warp;
mod weld;
mod whole_round;

/// The test geometry of `tests/support/ribbed_plate.rs`, as one module of the unit tests: it is
/// loaded once here, so that the file is not a module twice in one build (CamCraftLabs#1342).
#[cfg(test)]
#[path = "../tests/support/ribbed_plate.rs"]
#[allow(dead_code)]
mod ribbed_plate;

pub use check::{Check, check};
pub use settings::Settings;

/// The head of the shipped rule table, `data/mold/rules.json`; `rules::rules()` reads it all.
pub const RULES_JSON: &str = include_str!("../../../data/mold/rules.json");
/// The shipped process table, `data/mold/processes.json`.
pub const PROCESSES_JSON: &str = include_str!("../../../data/mold/processes.json");
/// The shipped material table, `data/mold/materials.json`.
pub const MATERIALS_JSON: &str = include_str!("../../../data/mold/materials.json");
/// Machine table metadata; use [`data::machines`] for rows collected from `machines/`.
pub const MACHINES_JSON: &str = include_str!("../../../data/mold/machines.json");
/// The shipped crucible table, `data/mold/crucibles.json` (CAST-MELT).
pub const CRUCIBLES_JSON: &str = include_str!("../../../data/mold/crucibles.json");

/// The shipped score weights, `data/mold/score.json`.
pub const SCORE_JSON: &str = include_str!("../../../data/mold/score.json");

/// Reads a part (STEP, SolidCraft design or reader JSON) and checks it.
pub fn check_file(path: &str, s: &Settings) -> Result<Check, String> {
    let b = machinability::reader::load(path)?;
    check(path, &b, s)
}

/// Reads a part and makes its mold (CamCraftLabs#234).
pub fn make_file(path: &str, s: &make::MakeSettings) -> Result<make::Made, String> {
    let b = machinability::reader::load(path)?;
    make::make(path, &b, s)
}

/// Reads a part and makes its mold with the given runner section (CamCraftLabs#580).
pub fn make_file_with(
    path: &str,
    s: &make::MakeSettings,
    runner: &make_runner_shape::Runner,
) -> Result<make::Made, String> {
    let b = machinability::reader::load(path)?;
    make::make_with(path, &b, s, runner)
}

/// Reads a part and makes its silicone mold (CamCraftLabs#236).
pub fn make_silicone_file(
    path: &str,
    s: &make::MakeSettings,
) -> Result<silicone::SiliconeMade, String> {
    let b = machinability::reader::load(path)?;
    silicone::make(path, &b, s)
}

/// The name of the first solid in a STEP file (`MANIFOLD_SOLID_BREP('name', ...)`), which
/// SolidCraft gives the body when it opens the file.
pub fn step_body_name(step: &str) -> Option<String> {
    let at = step.find("MANIFOLD_SOLID_BREP(")?;
    let rest = &step[at + "MANIFOLD_SOLID_BREP(".len()..];
    let rest = rest.trim_start().strip_prefix('\'')?;
    let end = rest.find('\'')?;
    let name = &rest[..end];
    (!name.is_empty()).then(|| name.to_string())
}
