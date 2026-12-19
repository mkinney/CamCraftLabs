//! The pin (pinpoint) gate of a three-plate mold (CamCraftLabs#608): its sizes from MOLD-GATE-PIN
//! and its place on a flat face of the part that faces the floating plate. The place is the one
//! with the shortest longest flow path, not on a cosmetic face, not into a section thinner than
//! the part's wall, and with steel round the drop all the way out of the cavity.
//! Provenance: our own geometry; the orifice and land are Gastrow's (Injection Molds, 4th ed.,
//! pp. 2-6) as data/mold/rules.json holds them; our own picks are in
//! docs/decisions/608-three-plate.md.

use crate::gate_place::GateChoice;
use crate::gate_side::first_hit;
use crate::mesh::Tri;
use crate::rules::Rules;
use machinability::brep::Brep;
use machinability::geom::{V, len, sub};
use serde::Serialize;

/// The pin gate and its drop: a straight land of the orifice's size at the part, then a cone
/// that widens away from the part, so that the drop pulls out of the floating plate.
#[derive(Debug, Clone, Copy)]
pub struct Drop {
    pub orifice: f64,
    pub land: f64,
    pub taper_deg: f64,
    /// The least steel between the drop and the cavity beside it.
    pub margin: f64,
}

impl Drop {
    /// The sizes for a wall (MOLD-GATE-PIN); the drop has the sprue's taper (our own pick).
    pub fn new(rules: &Rules, wall: f64, taper_deg: f64) -> Result<Drop, String> {
        let u = |k: &str| rules.limit("MOLD-GATE-PIN", k);
        Ok(Drop {
            orifice: (wall * u("orifice_wall_ratio")?)
                .clamp(u("orifice_min_mm")?, u("orifice_max_mm")?),
            land: u("land_mm")?,
            taper_deg,
            margin: u("margin_mm")?,
        })
    }

    /// The drop's radius `depth` mm below the gate's face.
    pub fn radius(&self, depth: f64) -> f64 {
        self.orifice / 2.0 + (depth - self.land).max(0.0) * self.taper_deg.to_radians().tan()
    }
}

/// Where the pin gate is and why, in the part's frame (before the shrinkage).
#[derive(Debug, Clone, Serialize)]
pub struct PinPlace {
    pub at: V,
    pub face: usize,
    pub by_user: bool,
    /// The part's height over the gate, mm.
    pub thickness_mm: f64,
    /// Straight from the gate to the farthest point of the part, mm (as MOLD-FLOW).
    pub flow_mm: f64,
    pub reason: String,
}

/// What the choice reads. `sc` takes the part's frame to the mold's (the shrinkage); `in_part`
/// tests a point of the mold's frame.
pub struct Input<'a> {
    pub brep: &'a Brep,
    pub tris: &'a [Tri],
    pub parting: f64,
    pub wall: f64,
    /// The lowest point of the cavity, mold frame: below it the plate is whole.
    pub low: f64,
    pub cosmetic: &'a [usize],
    pub choice: Option<&'a GateChoice>,
    pub drop: Drop,
    pub sc: &'a dyn Fn(V) -> V,
    pub in_part: &'a dyn Fn(V) -> bool,
}

/// Grid steps over a face: an even number, so that the face's middle is a candidate.
const GRID: usize = 40;
/// Directions round the gate in which the part and the steel are tested.
const AROUND: usize = 16;
/// Part kept round the orifice on its face, mm (our own pick, as an ejector pin's).
const EDGE_MM: f64 = 0.5;
/// A section this share of the wall or thicker takes the gate.
const WALL_SHARE: f64 = 0.95;
/// The script starts the drop's cone from a 1 mm cylinder, whose end reaches into the cavity.
pub const START_MM: f64 = 1.0;

/// The flat faces that look at the floating plate (-Z, at or below the parting plane): id and Z.
fn faces(i: &Input) -> Vec<(usize, f64)> {
    let mut out: Vec<(usize, f64)> = i
        .brep
        .faces
        .iter()
        .filter(|f| f.kind == "plane" && f.normal[2] < -0.999 && !i.cosmetic.contains(&f.id))
        .filter_map(|f| Some((f.id, f.vertices.first()?[2])))
        .filter(|(_, z)| *z <= i.parting + 1e-6)
        .collect();
    out.sort_by(|a, b| a.1.total_cmp(&b.1));
    out
}

/// The face's triangles seen along the pull.
fn flat(brep: &Brep, id: usize) -> Vec<[[f64; 2]; 3]> {
    let Some(f) = brep.faces.iter().find(|f| f.id == id) else {
        return Vec::new();
    };
    let at = |k: usize| f.vertices.get(k).map(|v| [v[0], v[1]]);
    f.triangles
        .iter()
        .filter_map(|t| Some([at(t[0])?, at(t[1])?, at(t[2])?]))
        .collect()
}

/// True when the points round `c` (and `c` itself) at radius `r` are all in (`want`) or all out
/// of the part.
fn ring(i: &Input, c: V, r: f64, want: bool) -> bool {
    (i.in_part)(c) == want
        && (0..AROUND).all(|n| {
            let (s, k) = (n as f64 / AROUND as f64 * std::f64::consts::TAU).sin_cos();
            (i.in_part)([c[0] + r * k, c[1] + r * s, c[2]]) == want
        })
}

/// Why the gate cannot sit at `at` (part's frame), or None: the orifice on the face with part
/// round it, the part thick enough to hold the start cylinder, and steel round the drop.
fn blocked(i: &Input, at: V) -> Option<String> {
    let g = (i.sc)(at);
    let r = i.drop.orifice / 2.0;
    if !ring(i, [g[0], g[1], g[2] + 0.02], r + EDGE_MM, true) {
        return Some(format!(
            "the face has no room for a {:.2} mm orifice",
            2.0 * r
        ));
    }
    let top = START_MM - i.drop.land + 0.05;
    if !ring(i, [g[0], g[1], g[2] + top], r, true) {
        return Some(format!("the part is thinner than {top:.2} mm there"));
    }
    let mut depth = 0.05;
    while g[2] - depth > i.low {
        let c = [g[0], g[1], g[2] - depth];
        let r = i.drop.radius(depth);
        if ![0.0, 0.5, 1.0]
            .iter()
            .all(|m| ring(i, c, r + m * i.drop.margin, false))
        {
            return Some(format!(
                "the drop would come within {:.1} mm of the cavity beside it",
                i.drop.margin
            ));
        }
        depth += 0.5;
    }
    None
}

/// The place at `at`, or None when nothing of the part is over it.
fn place(i: &Input, at: V, face: usize) -> Option<PinPlace> {
    let up = first_hit(i.brep, [at[0], at[1], at[2] + 1e-3], [0.0, 0.0, 1.0])?.0;
    let flow_mm = i
        .tris
        .iter()
        .flatten()
        .map(|q| len(sub(*q, at)))
        .fold(0.0, f64::max);
    Some(PinPlace {
        at,
        face,
        by_user: false,
        thickness_mm: up + 1e-3,
        flow_mm,
        reason: String::new(),
    })
}

/// The user's point: on the lowest flat face under it that takes the gate.
fn named(i: &Input, xy: [f64; 2]) -> Result<PinPlace, String> {
    let mut why = "no flat face that faces the floating plate is there".to_string();
    for (id, z) in faces(i) {
        if !flat(i.brep, id)
            .iter()
            .any(|t| crate::make_feed::in_tri(xy, t))
        {
            continue;
        }
        let at = [xy[0], xy[1], z];
        match (blocked(i, at), place(i, at, id)) {
            (None, Some(mut g)) => {
                g.by_user = true;
                g.reason = "the place given by --gate-at".into();
                return Ok(g);
            }
            (Some(w), _) => why = w,
            (None, None) => {}
        }
    }
    Err(format!(
        "--gate-at {:.3},{:.3}: a pin gate cannot go there: {why}",
        xy[0], xy[1]
    ))
}

/// The pin gate's place (MOLD-GATE-PIN).
pub fn choose(i: &Input) -> Result<PinPlace, String> {
    match i.choice {
        Some(GateChoice::Near(xy)) => return named(i, *xy),
        Some(GateChoice::Side(s)) => {
            return Err(format!(
                "--gate-at {}: a pin gate goes on a flat face under the part, not on a side; give a point X,Y",
                s.label()
            ));
        }
        None => {}
    }
    let mut all = Vec::new();
    for (id, z) in faces(i) {
        let tris = flat(i.brep, id);
        let pts = tris.iter().flatten();
        let lo = pts
            .clone()
            .fold([f64::MAX; 2], |m, p| [m[0].min(p[0]), m[1].min(p[1])]);
        let hi = pts.fold([f64::MIN; 2], |m, p| [m[0].max(p[0]), m[1].max(p[1])]);
        for a in 0..=GRID {
            for b in 0..=GRID {
                let f = |n: usize, k: usize| lo[k] + (hi[k] - lo[k]) * n as f64 / GRID as f64;
                let xy = [f(a, 0), f(b, 1)];
                if tris.iter().any(|t| crate::make_feed::in_tri(xy, t)) {
                    all.extend(place(i, [xy[0], xy[1], z], id));
                }
            }
        }
    }
    // The shortest longest flow path first; equal paths (to 1 um) by X, then Y.
    let key = |g: &PinPlace| (g.flow_mm * 1e3).round();
    all.sort_by(|a, b| {
        key(a)
            .total_cmp(&key(b))
            .then(a.at[0].total_cmp(&b.at[0]))
            .then(a.at[1].total_cmp(&b.at[1]))
    });
    let thick = |g: &&PinPlace| g.thickness_mm >= WALL_SHARE * i.wall;
    let free = |g: &&PinPlace| blocked(i, g.at).is_none();
    let (g, thin) = match all.iter().filter(thick).find(free) {
        Some(g) => (g, ""),
        None => (
            all.iter().find(free).ok_or(
                "mold make: a pin gate needs a flat face of the part that faces the floating plate (-Z, at or below the parting plane), not cosmetic, with room for the orifice and steel round the drop (MOLD-GATE-PIN); the part has none, so use --gate edge, fan, tab or tunnel",
            )?,
            "; the section over it is thinner than the part's wall, so the rest of the part packs badly",
        ),
    };
    let mut g = g.clone();
    g.reason = format!(
        "the shortest longest flow path ({:.1} mm) on a flat face that faces the floating plate{thin}",
        g.flow_mm
    );
    Ok(g)
}
