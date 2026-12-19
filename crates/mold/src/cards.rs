//! The finding cards of a mold check (CamCraftLabs#428), in machinability's card form: a close-up
//! of the part with the finding's faces marked and one sketch for each rule of the part check,
//! data/mold/pictures/<rule>.svg, built into the program so that a page makes no outside request.
//! Provenance: our own drawings, made from scratch for this project; the card, the close-up and
//! the grouping are machinability's.

use crate::check::Check;
use findings::Finding;
use machinability::brep::Brep;
use machinability::card::{Card, card};
use machinability::closeup;
use machinability::geom::Mesh;
use machinability::groups::{self, Group};
use std::collections::BTreeSet;

macro_rules! sketch_file {
    ($id:literal) => {
        (
            $id,
            include_str!(concat!("../../../data/mold/pictures/", $id, ".svg")),
        )
    };
}

/// The sketch of each rule of the part check (hit::PART_RULES and cast::PART_RULES).
pub const SKETCHES: &[(&str, &str)] = &[
    sketch_file!("CAST-COAT"),
    sketch_file!("CAST-CORED-HOLE"),
    sketch_file!("CAST-DRAFT"),
    sketch_file!("CAST-DRAFT-SAND"),
    sketch_file!("CAST-DRY"),
    sketch_file!("CAST-FILLET"),
    sketch_file!("CAST-JUNCTION"),
    sketch_file!("CAST-MACHINING"),
    sketch_file!("CAST-RISER"),
    sketch_file!("CAST-SHRINK"),
    sketch_file!("CAST-WALL"),
    sketch_file!("MOLD-BOSS"),
    sketch_file!("MOLD-BOSS-GAP"),
    sketch_file!("MOLD-CORNER"),
    sketch_file!("MOLD-DRAFT"),
    sketch_file!("MOLD-DRAFT-TEXTURE"),
    sketch_file!("MOLD-GUSSET"),
    sketch_file!("MOLD-HINGE"),
    sketch_file!("MOLD-HOLE-EDGE"),
    sketch_file!("MOLD-HOLE-FLOOR"),
    sketch_file!("MOLD-RIB"),
    sketch_file!("MOLD-RIB-TIP"),
    sketch_file!("MOLD-SIDE-ACTION"),
    sketch_file!("MOLD-STRIP"),
    sketch_file!("MOLD-THICK"),
    sketch_file!("MOLD-THREAD"),
    sketch_file!("MOLD-UNDERCUT"),
    sketch_file!("MOLD-WALL"),
    sketch_file!("MOLD-WALL-UNIFORM"),
    sketch_file!("MOLD-WALL-VAR"),
];

/// The SVG sketch of a rule, if it has one (the rules of the mold itself have none).
pub fn sketch(rule_id: &str) -> Option<&'static str> {
    SKETCHES
        .iter()
        .find(|(id, _)| *id == rule_id)
        .map(|(_, svg)| *svg)
}

/// The card of one problem: the group `g` of `all`, whose first findings are those of `c`. A
/// finding of the mold (`mold make`) marks no face of the part, so it gets no close-up.
pub fn of_group(mesh: &Mesh, c: &Check, g: &Group, all: &[Finding]) -> Option<Card> {
    let first = *g.findings.first()?;
    let f = all.get(first)?;
    let close = if first < c.marks.len() {
        let faces: BTreeSet<usize> = g
            .findings
            .iter()
            .filter_map(|&i| c.marks.get(i))
            .flat_map(|m| m.faces.iter().copied())
            .collect();
        closeup::of_faces(mesh, f, &faces, g.id + 1)
    } else {
        String::new()
    };
    Some(card(f, close, sketch(&f.rule_id).unwrap_or("")))
}

/// The cards of the findings of `c`, in their order, and the group of each finding. A problem in
/// several places is one card: its first finding has the close-up of all its places, and the
/// others have none (as machinability's `card::cards`).
pub fn cards(brep: &Brep, c: &Check) -> (Vec<Card>, Vec<Group>, Vec<usize>) {
    let mesh = Mesh::from_brep(brep);
    let all = &c.report.findings;
    let (groups, of) = groups::group(all);
    let cards = all
        .iter()
        .enumerate()
        .map(|(i, f)| {
            groups
                .iter()
                .find(|g| g.findings.first() == Some(&i))
                .and_then(|g| of_group(&mesh, c, g, all))
                .unwrap_or_else(|| card(f, String::new(), sketch(&f.rule_id).unwrap_or("")))
        })
        .collect();
    (cards, groups, of)
}
