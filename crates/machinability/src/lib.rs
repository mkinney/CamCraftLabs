//! machinability (CamCraftLabs#33): rates how easy a part is to mill on a 3-axis mill.
//! Reads a STEP file through an OpenCascade container, checks the B-rep and its mesh with
//! our own ray casting, and reports findings in the shared form of the `findings` crate.
//! Provenance: our own code; rule sources are named in data/machinability/rules.json.

/// The rule files and the sketches, as build.rs collects them (CamCraftLabs#695).
mod collected {
    include!(concat!(env!("OUT_DIR"), "/collected.rs"));
}

pub mod access;
pub mod advice;
pub mod analysis;
pub mod angles;
pub mod apply;
pub mod approach;
pub mod bodies;
mod bolt_down;
pub mod bore;
pub mod both_ends;
pub mod brep;
pub mod bvh;
pub mod card;
pub mod cbore;
pub mod cbore_table;
pub mod chamferfix;
pub mod chamfers;
pub mod checks;
mod clear;
pub mod closeup;
mod command;
mod cone_parts;
pub mod cones;
pub mod coolant;
mod cornerfree;
pub mod cornergeo;
mod cornerjudge;
mod cornerpath;
mod cornerroom;
pub mod corners;
mod cornersearch;
mod cornersection;
pub mod cornerwall;
pub mod cyl;
pub mod data_texts;
mod directions;
mod disc;
pub mod drafts;
mod drill_first;
mod drill_proof;
mod drill_room;
pub mod edgegeo;
pub mod edges;
pub mod engage;
pub mod exact_round;
mod false_folds;
mod find_again;
pub mod finish;
pub mod fix;
mod foot;
mod frame;
pub mod freeform;
pub mod geom;
pub mod groups;
pub mod harden;
pub mod hints;
pub mod hold;
mod holder_room;
pub mod holdgeo;
pub mod holdways;
mod hole_break;
mod hole_cone;
pub mod hole_cross;
pub mod hole_edge;
mod hole_kinds;
mod hole_ledge;
mod hole_mouth;
mod hole_notch;
pub mod hole_open;
mod hole_pair;
mod hole_side;
mod hole_sight;
mod hole_skin;
pub mod hole_small;
mod hole_stack;
mod hole_surface;
mod hole_tube;
mod hole_wall;
mod hole_wall_cell;
pub mod holefix;
pub mod holes;
pub mod jaws;
mod jaws_fit;
mod jaws_geo;
pub mod jaws_script;
mod jaws_soft;
pub mod look;
mod loose;
pub mod machines;
mod mark_corner;
pub mod material;
pub mod material_list;
pub mod mcp;
pub mod mcp_fix;
pub mod named;
pub mod near;
mod one_line;
mod one_tool;
pub mod other_ways;
mod outline;
mod outline_rests;
mod outlines;
pub mod outlook;
mod overlap;
mod own_piece;
mod own_piece_room;
pub mod page;
pub mod pair;
pub mod partpicture;
pub mod pictures;
pub mod plan;
mod plate_stock;
pub mod questions;
mod radii;
pub mod raygrid;
mod reach;
pub mod reader;
pub mod relief;
pub mod relief_apply;
pub mod render;
mod rim;
mod room_below;
pub mod rotate;
mod rounds;
mod rounds_over;
mod roundstock;
pub mod rules;
mod saw_slot;
mod scoring;
pub mod settings;
pub mod sheet;
pub mod sheet_bend;
pub mod sheet_corners;
pub mod sheet_flat;
pub mod sheet_holes;
mod sheet_skins;
pub mod shop;
pub mod sizes;
mod slanted_end;
pub mod slotfix;
pub mod small;
mod small_setup;
mod soft_body;
mod soft_contact;
mod soft_places;
mod soft_tips;
pub mod specs;
pub mod squarefit;
mod stand;
pub mod stock;
mod stockhold;
pub mod summary;
pub mod table;
pub mod tapdrills;
pub mod tapped;
pub mod taproom;
pub mod tapstyle;
pub mod text;
pub mod textout;
pub mod threads;
pub mod through;
pub mod tubes;
pub mod unread;
mod upright;
mod verdict;
pub mod walls;
pub mod workhold;
pub mod worksheet;

pub use analysis::{Analysis, analyze};
pub use settings::Settings;

/// Reads a part (STEP or reader JSON) and analyzes it.
pub fn analyze_file(path: &str, s: &Settings) -> Result<Analysis, String> {
    analyze_with_brep(path, s).map(|(_, a)| a)
}

/// Analyzes an uploaded part held in memory (see [`reader::load_upload`]).
pub fn analyze_upload(name: &str, bytes: &[u8], s: &Settings) -> Result<Analysis, String> {
    let b = reader::load_upload(name, bytes)?;
    analyze(name, &b, s)
}

/// Like `analyze_with_brep`, and says how to rotate a part that cannot be made from the top; `trying` is
/// called before the other sides are tried.
pub fn rate_file(
    path: &str,
    s: &Settings,
    trying: impl FnOnce(),
) -> Result<(brep::Brep, Analysis), String> {
    let b = reader::load(path)?;
    let a = rotate::rate_and_say(path, &b, s, trying)?;
    Ok((b, a))
}

/// Like `analyze_file`, and also gives the part, for a picture.
pub fn analyze_with_brep(path: &str, s: &Settings) -> Result<(brep::Brep, Analysis), String> {
    let b = reader::load(path)?;
    let a = analyze(path, &b, s)?;
    Ok((b, a))
}

#[cfg(test)]
mod tests;

pub mod slot_depth;
