//! Whether the walls beside a small inside radius have room for the larger one (CamCraftLabs#1386):
//! the tab Fix offers no radius that does not fit in its slot. A round of radius r between two
//! walls that turn by the angle a takes r x tan(a / 2) of each wall, measured from the corner that
//! the walls would make; room.rs has the same rule for a corner that is still sharp.
//! Provenance: our own code; plane geometry (the tangent length of a circle between two lines).

use crate::room::{down, short};
use crate::text::tf;
use machinability::brep::{Brep, Face, edge_dir};
use machinability::cyl::{self, CylGroup};
use machinability::geom::{V, cross, dot, sub, unit};
use machinability::holefix::Round;
use std::f64::consts::{PI, TAU};

/// How far from a half turn an arc still counts as one, about 1 degree (radians).
const HALF_TURN_SLACK: f64 = 0.02;

/// A length along an axis that is only rounding, mm; cyl.rs leaves out a face no longer than this.
const THINNEST: f64 = 1e-6;

/// Temporary, for the comparison of the stored parts: the angle from the area, as before.
pub static BY_AREA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// A part of the circle round an axis: where it starts and ends (radians, from 0 to 2 pi).
type Span = (f64, f64);

/// Two directions square to the axis of `g` and to each other. All its faces share them, so that
/// their angles start at the same place.
fn across(brep: &Brep, g: &CylGroup) -> Option<(V, V)> {
    let first = brep.faces.get(*g.faces.first()?)?.vertices.first()?;
    let y = unit(cross(g.axis, sub(*first, g.centre)));
    Some((cross(y, g.axis), y))
}

/// The parts of the circle round the axis of `g` that the triangles of `face` cover, by the angle
/// from `x` to `y` ([`across`]); none when the face has no triangles. A sloped floor or top does
/// not change them (CamCraftLabs#1402).
fn spans(face: &Face, g: &CylGroup, (x, y): (V, V)) -> Vec<Span> {
    let angle = |i: usize| {
        let v = sub(*face.vertices.get(i)?, g.centre);
        Some(dot(v, y).atan2(dot(v, x)))
    };
    let mut out = Vec::new();
    for t in &face.triangles {
        let (Some(a), Some(b), Some(c)) = (angle(t[0]), angle(t[1]), angle(t[2])) else {
            continue;
        };
        // A triangle is far smaller than half a turn: the short way round from its first corner.
        let from_a = |k: f64| (k - a + PI).rem_euclid(TAU) - PI;
        let (b, c) = (from_a(b), from_a(c));
        let low = b.min(c).min(0.0);
        let start = (a + low).rem_euclid(TAU);
        let end = start + b.max(c).max(0.0) - low;
        out.push((start, end.min(TAU)));
        if end > TAU {
            out.push((0.0, end - TAU));
        }
    }
    out
}

/// How much of the circle `spans` cover together (radians).
fn covered(mut spans: Vec<Span>) -> f64 {
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut sum, mut reach) = (0.0, 0.0_f64);
    for (start, end) in spans {
        sum += (end - start.max(reach)).max(0.0);
        reach = reach.max(end);
    }
    sum
}

/// The angle that the arc `g` turns by at one place along its axis (radians). `g.angle` adds all its
/// faces, so the same corner in two legs of a bracket would count as half a turn
/// (CamCraftLabs#1397): only faces beside each other along the axis add up here, and a part of the
/// circle counts once. The area of a face gives its angle only when its floor and top are square to
/// the axis, so it is used only for a face without triangles.
fn turn(brep: &Brep, g: &CylGroup) -> f64 {
    let Some(frame) = across(brep, g) else {
        return 0.0;
    };
    let arcs: Vec<(f64, f64, Vec<Span>, f64)> = g
        .faces
        .iter()
        .filter_map(|&f| {
            let face = brep.faces.get(f)?;
            let along = face.vertices.iter().map(|v| dot(*v, g.axis));
            let (lo, hi) = along.fold((f64::MAX, f64::MIN), |(a, b), t| (a.min(t), b.max(t)));
            if hi - lo <= THINNEST {
                return None;
            }
            let spans = if BY_AREA.load(std::sync::atomic::Ordering::Relaxed) {
                vec![]
            } else {
                spans(face, g, frame)
            };
            let by_area = if spans.is_empty() {
                face.area / (g.radius * (hi - lo))
            } else {
                0.0
            };
            Some((lo, hi, spans, by_area))
        })
        .collect();
    let at = |z: f64| -> f64 {
        let here = || arcs.iter().filter(|a| a.0 <= z && a.1 > z);
        let meshed = here().flat_map(|a| a.2.iter().copied()).collect();
        covered(meshed) + here().map(|a| a.3).sum::<f64>()
    };
    // Between two ends that follow each other the same faces are there, so its middle stands for all.
    let mut ends: Vec<f64> = arcs.iter().flat_map(|a| [a.0, a.1]).collect();
    ends.sort_by(f64::total_cmp);
    ends.windows(2)
        .filter(|w| w[1] - w[0] > THINNEST)
        .map(|w| at((w[0] + w[1]) / 2.0))
        .fold(0.0, f64::max)
}

/// Whether the arc `g` turns by half a circle or more. The walls beside it make no corner, so the
/// tangent rule has no answer there.
fn half_turn(brep: &Brep, g: &CylGroup) -> bool {
    turn(brep, g) >= PI - HALF_TURN_SLACK
}

/// What a round of 1 mm takes of a wall beside the arc `g`, which is no [`half_turn`].
fn per_mm(brep: &Brep, g: &CylGroup) -> f64 {
    (turn(brep, g) / 2.0).tan()
}

/// Whether the half turn `g` is the full round end of a slot: two flat walls beside it face each
/// other, each one radius from its axis. A relief in a corner or a hole at a step is not.
fn slot_end(brep: &Brep, g: &CylGroup) -> bool {
    let sides: Vec<V> = (0..brep.faces.len())
        .filter(|&f| beside(brep, g, f))
        .filter_map(|f| brep.faces.get(f).filter(|x| x.kind == "plane"))
        .filter(|x| {
            let to_axis = x.vertices.first().map(|p| dot(sub(g.centre, *p), x.normal));
            to_axis.is_some_and(|d| (d - g.radius).abs() < 1e-2)
        })
        .map(|x| x.normal)
        .collect();
    sides
        .iter()
        .any(|a| sides.iter().any(|b| dot(*a, *b) < -0.999))
}

/// Why the half turn `g` cannot grow: a cut with such an arc is twice its radius wide, so the cut
/// itself must be wider.
fn half_round(brep: &Brep, r: &Round, g: &CylGroup) -> String {
    let radius = short(r.new_radius);
    let need = format!("{:.2}", 2.0 * r.new_radius);
    if slot_end(brep, g) {
        let width = format!("{:.2}", 2.0 * g.radius);
        let args: [(&str, &dyn std::fmt::Display); 3] =
            [("width", &width), ("radius", &radius), ("need", &need)];
        tf("corner.round_end", &args)
    } else {
        tf("corner.half_round", &[("radius", &radius), ("need", &need)])
    }
}

/// Whether the arc `g` ends at the flat wall `f`, along a line of its axis.
fn beside(brep: &Brep, g: &CylGroup, f: usize) -> bool {
    brep.edges.iter().any(|e| {
        e.line
            && e.faces.contains(&f)
            && e.faces.iter().any(|x| g.faces.contains(x))
            && dot(edge_dir(e), g.axis).abs() > 0.999
    })
}

/// The width of the flat wall `f` across the axis.
fn width(brep: &Brep, f: usize, axis: V) -> Option<f64> {
    let face = brep.faces.get(f).filter(|x| x.kind == "plane")?;
    let side = unit(cross(face.normal, axis));
    let w = brep.extent(face, side);
    (side.iter().all(|c| c.is_finite()) && w.is_finite()).then_some(w)
}

/// Why the round `r` cannot grow to its new radius: the tightest wall beside it; `None` when it
/// fits. The fix grows every arc that has the finding's radius (one Fillet feature may round
/// them all), so a wall with such an arc at each end needs the room of both. An arc of half a
/// turn, as the full round end of a slot, never has room: the cut must be wider.
pub fn blocked(brep: &Brep, r: &Round) -> Option<String> {
    let arcs: Vec<CylGroup> = cyl::groups(brep)
        .into_iter()
        .filter(|g| !g.is_hole() && (g.radius - r.radius).abs() < 1e-3)
        .collect();
    let mut tightest: Option<(f64, String)> = None;
    for g in arcs
        .iter()
        .filter(|g| g.faces.iter().any(|f| r.faces.contains(f)))
    {
        for f in (0..brep.faces.len()).filter(|&f| beside(brep, g, f)) {
            let Some(flat) = width(brep, f, g.axis) else {
                continue;
            };
            let ends: Vec<&CylGroup> = arcs.iter().filter(|x| beside(brep, x, f)).collect();
            // No other wall is tighter: this one has no room for any larger radius.
            if let Some(x) = ends.iter().find(|x| half_turn(brep, x)) {
                return Some(half_round(brep, r, x));
            }
            let takes: f64 = ends.iter().map(|x| per_mm(brep, x)).sum();
            // The wall between the corners that its neighbours would make.
            let wall = flat + r.radius * takes;
            let need = r.new_radius * takes;
            let max = wall / takes;
            if wall >= need - 1e-3 || tightest.as_ref().is_some_and(|(m, _)| *m <= max) {
                continue;
            }
            let id = if ends.len() > 1 {
                "corner.wall_two"
            } else {
                "corner.wall"
            };
            let why = tf(
                id,
                &[
                    ("width", &format!("{wall:.2}")),
                    ("radius", &short(r.new_radius)),
                    ("need", &format!("{need:.2}")),
                    ("max", &down(max)),
                ],
            );
            tightest = Some((max, why));
        }
    }
    tightest.map(|(_, why)| why)
}
