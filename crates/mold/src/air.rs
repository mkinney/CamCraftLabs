//! Air that a silicone mold traps (CamCraftLabs#961), from the shape alone: the pockets that air
//! cannot rise out of while the silicone is poured round the master, and while the resin (or
//! metal) is poured into the finished mold. Each pocket has its height and volume. Not a flow
//! simulation: viscosity, small bubbles and gaps that fill slowly are not judged.
//! Provenance: our own geometry (`air_columns`). The size of the trapped air under pressure is
//! Boyle's law, with the standard atmosphere of 101325 Pa (ISO 2533).

use crate::air_columns::{Columns, Side, open_share};
use crate::air_crowns::{Crown, Near, covered, crowns, join_corners, narrow_width};
use crate::air_mesh::join;
use crate::catalog::{f1, f2, faces_near, t, tr};
use crate::hit::{HitSpec, hit};
use crate::mesh::frame;
use crate::rules::Rules;
use crate::settings::label;
use crate::silicone_vents::facing_plateaus;
use findings::{Finding, Report};
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, add, dot, scale};
use serde::Serialize;
use std::collections::BTreeSet;

pub const RULE: &str = "RESIN-AIR";
/// A pocket lower than this is within the reader's mesh (0.1 mm deflection), mm.
const LEAST_HEIGHT_MM: f64 = 0.1;
/// Air lower than this is round-off, mm.
const ROUND_MM: f64 = 1e-6;
/// High points this close to the highest one are at the mold's opening, mm: two crests of one
/// height differ by as much in the reader's mesh (0.1 mm deflection).
const OPEN_MM: f64 = 0.1;
/// A mesh with more than this share of its edge length open is not closed.
const OPEN_SHARE: f64 = 0.001;
/// A pocket narrower than this many grid steps is no wider than the grid can tell, and its volume
/// is not reliable (CamCraftLabs#1218).
const NARROW_STEPS: f64 = 2.0;
/// Standard atmosphere, bar.
const ATMOSPHERE_BAR: f64 = 1.01325;
const MM3_PER_CM3: f64 = 1000.0;

#[derive(Debug, Clone)]
pub struct AirSettings {
    /// Up while the silicone is poured over the master.
    pub silicone_up: V,
    /// Up while the mold is filled. None: the mold is turned over after the silicone pour.
    pub fill_up: Option<V>,
    /// Pressure above the atmosphere while the material sets, bar.
    pub pressure_bar: Option<f64>,
}

impl Default for AirSettings {
    fn default() -> Self {
        AirSettings {
            silicone_up: [0.0, 0.0, 1.0],
            fill_up: None,
            pressure_bar: None,
        }
    }
}

/// A room whose air cannot rise out.
#[derive(Debug, Clone, Serialize)]
pub struct Pocket {
    /// Its highest point, in the part's own coordinates.
    pub at: V,
    /// The faces that are its roof.
    pub faces: Vec<usize>,
    /// From the level at which the liquid closes the way out up to the highest point.
    pub height_mm: f64,
    pub volume_cm3: f64,
    /// The narrow width the check can tell, in mm: the least of what the roof faces of the
    /// pocket and its volume on the grid read. None when neither says (CamCraftLabs#1218).
    pub width_mm: Option<f64>,
    /// True when the pocket is no wider than the grid can tell, so its volume is not reliable:
    /// the grid can miss a thin rib, or read it a whole step wide (CamCraftLabs#1218).
    pub grid_limited: bool,
}

/// One of the two pours.
#[derive(Debug, Clone, Serialize)]
pub struct Pour {
    pub up: V,
    /// Largest first.
    pub pockets: Vec<Pocket>,
    /// High points with a pocket too low, or too narrow for the grid, to measure.
    pub small: Vec<V>,
    /// Space that the liquid cannot reach at all: a closed void, or a second body, in cm3.
    pub closed_cm3: f64,
    /// The step of the grid that the volumes are measured on, mm.
    pub step_mm: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Air {
    pub silicone: Pour,
    pub fill: Pour,
    pub report: Report,
}

/// The part turned so that `up` is +Z, its shared vertices joined, and the axes that turn a point
/// back.
fn turned(brep: &Brep, up: V) -> Result<(Brep, [V; 3]), String> {
    let (u, v, w) = frame(up)?;
    let mut b = brep.clone();
    for p in b.faces.iter_mut().flat_map(|f| f.vertices.iter_mut()) {
        *p = [dot(*p, u), dot(*p, v), dot(*p, w)];
    }
    join(&mut b);
    Ok((b, [u, v, w]))
}

/// The pockets of one pour that rises along `up`.
fn pour(brep: &Brep, up: V, side: Side) -> Result<Pour, String> {
    let (b, axes) = turned(brep, up)?;
    let back = |p: V| (0..3).fold([0.0; 3], |s, k| add(s, scale(axes[k], p[k])));
    let mesh = Mesh::from_brep(&b);
    if mesh.tris.is_empty() {
        return Err(t("air.no_mesh").into());
    }
    let mut c = Columns::new(&mesh, side).ok_or_else(|| t("air.not_closed"))?;
    let near = Near::new(&mesh, c.step);
    join_corners(&mut c, &near);
    let tops = facing_plateaus(&b, side == Side::Inside);
    let is_open = |p: &V| side == Side::Inside && p[2] >= mesh.hi[2] - OPEN_MM;
    let mut open: Vec<(usize, f64)> = match side {
        Side::Outside => (0..c.spans.len())
            .filter(|s| c.spans[*s].hi == f64::INFINITY)
            .map(|s| (s, f64::INFINITY))
            .collect(),
        Side::Inside => (0..c.spans.len())
            .filter(|s| c.spans[*s].hi >= mesh.hi[2] - OPEN_MM)
            .map(|s| (s, c.spans[s].hi))
            .collect(),
    };
    // A crown, a tip or a thin rib at the very top can lie between the columns.
    let covered = covered(&tops, c.step);
    let crowns = crowns(&c, (&mesh, &near), side, &tops, &covered);
    for (top, crowns) in tops.iter().zip(&crowns) {
        if top.iter().any(is_open) {
            open.extend(crowns.iter().flat_map(|k| k.joins.iter().copied()));
        }
    }
    c.open_from(&open);

    // The rooms: spans with air left, joined where their air meets.
    let cell = c.step * c.step / MM3_PER_CM3;
    let shut = |s: usize| c.spans[s].out == f64::NEG_INFINITY;
    let holds = |s: usize| !shut(s) && c.spans[s].hi > c.spans[s].out + ROUND_MM;
    let mut room = vec![usize::MAX; c.spans.len()];
    let mut rooms: Vec<Vec<usize>> = Vec::new();
    for start in 0..room.len() {
        if room[start] != usize::MAX || !holds(start) {
            continue;
        }
        room[start] = rooms.len();
        let mut members = vec![start];
        let mut k = 0;
        while let Some(&s) = members.get(k) {
            for (o, level) in c.next(s) {
                let out = c.spans[s].out.max(c.spans[o].out);
                if room[o] == usize::MAX && holds(o) && level > out + ROUND_MM {
                    room[o] = rooms.len();
                    members.push(o);
                }
            }
            k += 1;
        }
        rooms.push(members);
    }

    // A room counts when the mesh has a high point in it, or when it is a block of columns: a
    // slanting ridge that rises to the open leaves small steps between the columns, but neither.
    // The mesh alone is not enough: where two bodies touch along an edge, it hides a high point.
    let mut peaks: Vec<Option<V>> = vec![None; rooms.len()];
    let mut small = Vec::new();
    for ((top, is_covered), crowns) in tops.iter().zip(&covered).zip(&crowns) {
        if top.iter().any(is_open) {
            continue;
        }
        // A plateau the grid covers: its own columns carry its high point, as exactly as a crown
        // would (CamCraftLabs#1218).
        if *is_covered {
            continue;
        }
        let mid = middle(top);
        // The room whose air reaches up to this high point: the one that it joins highest up. A
        // rib's top also joins the slanting plate at its foot, and a small step of that plate is
        // no room of the rib.
        let joins = crowns
            .iter()
            .flat_map(|k| k.joins.iter().map(move |j| (k.top, j)));
        let deep = joins.filter(|(top, (s, level))| {
            let out = c.spans[*s].out;
            room[*s] != usize::MAX && *level > out + ROUND_MM && top - out >= LEAST_HEIGHT_MM
        });
        if let Some((_, (s, _))) = deep.max_by(|a, b| a.1.1.total_cmp(&b.1.1)) {
            let peak = &mut peaks[room[*s]];
            if peak.is_none_or(|p| mid[2] > p[2]) {
                *peak = Some(mid);
            }
            continue;
        }
        // Down to where its own air gets out. At the rim of an overhang the air slips past.
        let out = |k: &Crown| {
            let ways = k.joins.iter().map(|(s, level)| level.min(c.spans[*s].out));
            ways.fold(f64::NEG_INFINITY, f64::max)
        };
        let closed = |k: &Crown| !k.joins.is_empty() && out(k) == f64::NEG_INFINITY;
        if !crowns
            .iter()
            .any(|k| closed(k) || k.top - out(k) <= ROUND_MM)
        {
            small.push(back(mid));
        }
    }
    let mut pockets = Vec::new();
    for (id, (members, peak)) in rooms.iter().zip(&peaks).enumerate() {
        let deep = |s: &&usize| c.spans[**s].hi - c.spans[**s].out >= LEAST_HEIGHT_MM;
        let block = || {
            let mut middles = members.iter().filter(deep);
            middles.any(|s| c.amid(*s, |o| room[o] == id))
        };
        let highest = || {
            let tops = members.iter().map(|s| c.top(*s));
            tops.max_by(|a, b| a[2].total_cmp(&b[2]))
        };
        let peak = peak.or_else(|| block().then(highest).flatten());
        let Some(peak) = peak else { continue };
        let out = members.iter().map(|s| c.spans[*s].out);
        let air = |s: &usize| c.spans[*s].hi - c.spans[*s].out.max(c.spans[*s].lo);
        let faces: BTreeSet<usize> = members.iter().filter_map(|s| c.spans[*s].roof).collect();
        let height = peak[2] - out.fold(f64::MAX, f64::min);
        let volume = members.iter().map(air).sum::<f64>() * cell;
        // The narrow width the check can tell (CamCraftLabs#1218): what the volume reads on the
        // grid, and what the roof faces of the pocket are, take the least of the two.
        let mut reach = [f64::MAX, f64::MIN, f64::MAX, f64::MIN];
        for s in members {
            let top = c.top(*s);
            reach[0] = reach[0].min(top[0]);
            reach[1] = reach[1].max(top[0]);
            reach[2] = reach[2].min(top[1]);
            reach[3] = reach[3].max(top[1]);
        }
        let long = (reach[1] - reach[0]).hypot(reach[3] - reach[2]);
        let by_volume = if height > ROUND_MM && long > ROUND_MM {
            volume * MM3_PER_CM3 / (height * long)
        } else {
            f64::INFINITY
        };
        let by_faces = faces
            .iter()
            .filter_map(|fi| b.faces.get(*fi))
            .map(|f| narrow_width(&f.vertices))
            .fold(f64::MAX, f64::min);
        let width = by_volume.min(by_faces);
        let width = width.is_finite().then_some(width);
        let grid_limited = width.is_none_or(|w| w < NARROW_STEPS * c.step);
        pockets.push(Pocket {
            at: back(peak),
            faces: faces.into_iter().collect(),
            height_mm: height,
            volume_cm3: volume,
            width_mm: width,
            grid_limited,
        });
    }
    pockets.sort_by(|a, b| b.volume_cm3.total_cmp(&a.volume_cm3));
    let closed = (0..c.spans.len()).filter(|s| shut(*s));
    Ok(Pour {
        up,
        pockets,
        small,
        closed_cm3: closed.fold(0.0, |sum, s| sum + (c.spans[s].hi - c.spans[s].lo) * cell),
        step_mm: c.step,
    })
}

/// The point of a plateau nearest to its middle; of the points of a round one, the first.
fn middle(points: &[V]) -> V {
    let sum = points.iter().fold([0.0; 3], |s, p| add(s, *p));
    let mid = scale(sum, 1.0 / points.len().max(1) as f64);
    let off = |p: &V| (p[0] - mid[0]).hypot(p[1] - mid[1]);
    let least = points.iter().map(off).fold(f64::MAX, f64::min);
    let near = points.iter().find(|p| off(p) <= least + ROUND_MM);
    near.copied().unwrap_or(mid)
}

/// The volume of trapped air at `bar` above the atmosphere: pressure times volume stays.
pub fn pressed(volume: f64, bar: f64) -> f64 {
    volume * ATMOSPHERE_BAR / (ATMOSPHERE_BAR + bar)
}

/// `3.60 cm3`; a very small volume is not shown as 0.00.
pub(crate) fn volume_text(cm3: f64) -> String {
    if cm3 > 0.0 && cm3 < 0.005 {
        t("air.volume.small").to_string()
    } else {
        tr!("air.volume", v = f2(cm3))
    }
}

/// The air that both pours trap.
pub fn air(rules: &Rules, brep: &Brep, s: &AirSettings) -> Result<Air, String> {
    if open_share(brep) > OPEN_SHARE {
        return Err(t("air.not_closed").into());
    }
    let fill_up = s.fill_up.unwrap_or(scale(s.silicone_up, -1.0));
    let silicone = pour(brep, s.silicone_up, Side::Outside)?;
    let fill = pour(brep, fill_up, Side::Inside)?;
    let mut out: Vec<Finding> = Vec::new();
    for (one, name) in [(&silicone, "air.silicone.what"), (&fill, "air.fill.what")] {
        for p in &one.pockets {
            let volume = volume_text(p.volume_cm3);
            let mut extra = t("air.why").to_string();
            if p.grid_limited {
                extra = format!(
                    "{extra} {}",
                    match p.width_mm {
                        Some(w) => tr!("air.thin", width = f2(w), step = f2(one.step_mm)),
                        None => tr!("air.thin.unknown", step = f2(one.step_mm)),
                    }
                );
            }
            if let Some(bar) = s.pressure_bar {
                let left = volume_text(pressed(p.volume_cm3, bar));
                extra = format!("{extra} {}", tr!("air.pressed", bar = bar, left = left));
            }
            out.push(
                hit(
                    rules,
                    HitSpec {
                        rule: RULE,
                        severity: None,
                        what: tr!(name, up = label(one.up), volume = volume),
                        detail: faces_near(&p.faces, p.at),
                        measure: Some((
                            tr!("air.measure", height = f1(p.height_mm), volume = volume),
                            t("air.limit").to_string(),
                        )),
                        extra,
                        first_fix: None,
                        faces: p.faces.clone(),
                        at: p.at,
                    },
                )
                .finding,
            );
        }
    }
    Ok(Air {
        silicone,
        fill,
        report: Report::new(out),
    })
}
