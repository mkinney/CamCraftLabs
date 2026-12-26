//! The clampings of the Make it page (CamCraftLabs#1295): one way that suits most small parts. The
//! block is thicker than the part; from the first side the top, the whole outline and all that this
//! side reaches are cut; then the part is turned over, held on its finished sides, and the rest of
//! the block is cut off. A side that still has something to cut comes after that.
//! Provenance: our own order of work, general shop practice; the sides and the ways to hold are
//! those of the setup plan and of hold-ways.json.

use super::grip;
use super::stock::CLEAR;
use crate::analysis::Analysis;
use crate::brep::Brep;
use crate::directions::label;
use crate::geom::{Mesh, dot, scale};
use crate::holdways::{self, Way};
use crate::jaws::{self, JawType, Jaws, Sizes};
use crate::plan::{self, Hold, Setup};
use crate::settings::Settings;
use crate::sizes::extent;

/// Normals within about 1 degree count as the same direction (as in plan.rs).
pub const ALIGN: f64 = 0.9998;
/// The ways to hold that this page knows. The others need stock that is gone when the part is turned
/// over, clamps where the tool goes, or experience: tape and glue let go when they get warm or wet.
const KNOWN: [&str; 4] = ["vise", "v_jaw", "chuck_collet", "soft_jaws"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The block in the vise.
    First,
    /// Turned over: the rest of the block comes off.
    Turn,
    /// One more side.
    Side,
}

/// One clamping: what is cut in it, and how the part is held.
pub struct Clamp {
    pub kind: Kind,
    pub setup: Setup,
    /// The best way to hold it that is left; none for the first clamping, which holds the block.
    pub way: Option<Way>,
    pub jaws: Option<Jaws>,
    /// The jaws close on it, but on too little metal: that is no hold.
    pub weak: bool,
}

/// The clampings of the part, in order.
pub fn route(brep: &Brep, mesh: &Mesh, a: &Analysis, s: &Settings) -> Result<Vec<Clamp>, String> {
    // The side with the most to cut comes first; the first one of the plan on a tie.
    let first = a.setup_plan.iter().rev().max_by_key(|p| p.faces.len());
    let up = first.map_or([0.0, 0.0, 1.0], |p| p.direction);
    let down = scale(up, -1.0);
    let cut = |d| {
        let same = a
            .setup_plan
            .iter()
            .filter(move |p| dot(p.direction, d) > ALIGN);
        same.flat_map(|p| p.faces.clone()).collect::<Vec<usize>>()
    };
    let side_of = |f: &crate::brep::Face, d| f.kind == "plane" && dot(f.normal, d) > ALIGN;
    let low = f64::MAX;
    let level = |f: &crate::brep::Face| f.vertices.iter().map(|v| dot(*v, up)).fold(low, f64::min);
    let bottom = brep.faces.iter().map(level).fold(low, f64::min);
    let walls = brep.faces.iter().filter(|f| {
        let upright = f.kind == "plane" && dot(f.normal, up).abs() < 1.0 - ALIGN;
        upright || side_of(f, up)
    });
    let mut top_faces = cut(up);
    top_faces.extend(walls.map(|f| f.id));
    let mut turn_faces = cut(down);
    let under = brep.faces.iter();
    let under = under.filter(|f| side_of(f, down) && level(f) - bottom < 0.01);
    turn_faces.extend(under.map(|f| f.id));
    let setup = |d, mut faces: Vec<usize>| {
        faces.sort_unstable();
        faces.dedup();
        Setup {
            side: label(d),
            direction: d,
            faces,
            hold: Hold::Stock,
        }
    };
    // A side that a later clamping cuts is not cut from the first one.
    let sides = a.setup_plan.iter();
    let sides = sides.filter(|p| dot(p.direction, up).abs() <= ALIGN);
    let sides: Vec<Setup> = sides.map(|p| setup(p.direction, p.faces.clone())).collect();
    let later = |f: &usize| {
        turn_faces.contains(f) && !cut(up).contains(f) || sides.iter().any(|p| p.faces.contains(f))
    };
    top_faces.retain(|f| !later(f));
    let mut plan = vec![setup(up, top_faces), setup(down, turn_faces)];
    plan.extend(sides);
    let ways = holdways::advices(brep, mesh, &plan, s)?;
    let sizes = Sizes::load()?;
    let mut out = Vec::new();
    for (i, (p, ways)) in plan.iter().zip(ways).enumerate() {
        let kind = match i {
            0 => Kind::First,
            1 => Kind::Turn,
            _ => Kind::Side,
        };
        let rest = &plan[i + 1..];
        let mut p = p.clone();
        let later: Vec<usize> = rest.iter().flat_map(|q| q.faces.clone()).collect();
        p.hold = match kind {
            Kind::First => Hold::Stock,
            _ => {
                let cut = (&p.faces[..], &later[..]);
                plan::hold_before(brep, mesh, p.direction, cut, s.min_grip, s.vise_width)
            }
        };
        let mut chosen = (None, None);
        // Only of use when no way is left.
        let mut weak = false;
        if kind != Kind::First {
            // The tool cuts the whole upper face of the turned part, so all that holds it stays under it.
            let lower = if kind == Kind::Turn { CLEAR } else { 0.0 };
            let enough = extent(brep, p.direction) - lower >= s.min_grip - 1e-6;
            let left = ways.into_iter();
            weak = !enough;
            for w in left.filter(|w| enough && KNOWN.contains(&w.id.as_str())) {
                let Some(jaw) = JawType::of_way(&w.id) else {
                    chosen = (Some(w), None);
                    break;
                };
                if jaw == JawType::Soft {
                    // The page names the soft jaws in words and does not draw them yet; the
                    // plugin's Show jaws draws them (CamCraftLabs#1294).
                    chosen = (Some(w), None);
                    break;
                }
                let placed = jaws::place(brep, (&p, rest), jaw, s, &sizes);
                // A bar that lies in the V touches it along its length.
                let fits = |j: &Jaws| {
                    let lying = jaw == JawType::V && j.grip_length > j.grip_height + 1e-6;
                    lying || j.grip_height >= s.min_grip - 1e-6
                };
                let Some(mut j) = placed.ok() else {
                    continue;
                };
                let drop = scale(p.direction, -lower);
                j.frame.origin = crate::geom::add(j.frame.origin, drop);
                j.grip_height -= lower;
                if !fits(&j) || jaws::overlap(brep, &j).is_some() {
                    continue;
                }
                match grip::real(brep, mesh, j, &p, kind).filter(fits) {
                    Some(j) => {
                        chosen = (Some(w), Some(j));
                        break;
                    }
                    None => weak = true,
                }
            }
        }
        out.push(Clamp {
            kind,
            setup: p,
            way: chosen.0,
            weak,
            jaws: chosen.1,
        });
    }
    Ok(out)
}
