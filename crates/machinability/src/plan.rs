//! The setup plan (CamCraftLabs#336): the faces each setup cuts, and how the part is held in it
//! (a vise pair, a flat face to sit on, or none).
//! Provenance: our own geometry on the B-rep faces and the reach of `access`; the holding methods
//! named are those of Fitzpatrick, Machining and CNC Technology (3rd ed.), pp. 659-662 (see
//! MACH-HOLD in data/machinability/rules.json).

use crate::access::Access;
use crate::brep::{Brep, Face};
use crate::foot::Foot;
use crate::geom::{V, cross, dot, unit};
use crate::roundstock;
use crate::settings::{Settings, label};
use crate::sizes::{extent, square_to};
use crate::text::{f1, faces, t, tr};
use serde::Serialize;

/// Normals within about 1 degree count as the same direction.
const ALIGN: f64 = 0.9998;
/// Positions within this (mm) count as the same.
const TOL: f64 = 1e-3;
/// A setup cuts a share of a face when it is more than this part of its area: less is the noise of
/// the samples, as in `access::undercuts`.
const SHARE: f64 = 0.02;
/// The most face numbers that a line of the plan lists; the rest are counted.
const LIST: usize = 12;

/// How the part is held in one setup.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum Hold {
    /// Vise jaws on two opposite plane faces, neither cut in this setup: of all such pairs the one
    /// with the smallest opening.
    Vise { faces: [usize; 2] },
    /// The same, but the two faces are `gap` mm apart, farther than the vise of the settings opens.
    WideVise { faces: [usize; 2], gap: f64 },
    /// No such pair is finished: the jaws hold the stock on sides that a later setup cuts, or the
    /// round stock that this setup cuts flats on.
    Stock,
    /// No vise pair: the part sits on this plane face (a fixture plate, tape or glue, vacuum).
    Seat { face: usize },
    /// No clamp pair and no flat face to sit on.
    None,
}

/// One setup of the plan.
#[derive(Debug, Clone, Serialize)]
pub struct Setup {
    /// The side the tool comes from (`top`, `right` ...).
    pub side: String,
    /// The tool direction of the setup (from the part towards the tool).
    pub direction: V,
    /// The faces this setup cuts: each face that needs a tool goes to the setup that reaches
    /// most of it (the first one on a tie), and to each other setup that cuts what that one leaves.
    pub faces: Vec<usize>,
    pub hold: Hold,
}

/// The plan of the chosen setups `set` (direction indices).
pub fn plan(brep: &Brep, acc: &Access, set: &[usize], s: &Settings) -> Vec<Setup> {
    let (cut, flats) = assign(brep, acc, set, s);
    set.iter()
        .enumerate()
        .map(|(j, &k)| {
            let d = s.directions[k];
            let later = cut[j + 1..].concat();
            let hold = match hold_before(brep, d, (&cut[j], &later), s.min_grip, s.vise_width) {
                // The flats of a bar are cut out of round stock, which is there to hold it by.
                Hold::None if !flats.is_empty() => {
                    let mut rest = cut[j].clone();
                    rest.retain(|f| !flats.contains(f));
                    match hold(brep, d, &rest, s.min_grip, s.vise_width) {
                        Hold::None => Hold::None,
                        _ => Hold::Stock,
                    }
                }
                hold => hold,
            };
            Setup {
                side: label(d),
                direction: d,
                faces: cut[j].clone(),
                hold,
            }
        })
        .collect()
}

/// The faces each setup cuts, in the order of `set`. A face goes to the setup that reaches most of
/// it; when that one cannot finish it, each other setup that reaches some of the rest cuts it too
/// (CamCraftLabs#1084), so that no setup grips a face that it still has to cut. The surface of the
/// stock is not cut, unless `machine_stock_faces` is set: flat, or the round face of a bar that a
/// setup looks along (from the sides only, the score counts that face as cut, and so does this).
/// The stock is one or the other: a flat along a round bar is cut, although it lies on the box
/// round the part. These flats are the second list.
fn assign(brep: &Brep, acc: &Access, set: &[usize], s: &Settings) -> (Vec<Vec<usize>>, Vec<usize>) {
    let nf = brep.faces.len();
    let mut reach = vec![vec![0.0; set.len()]; nf];
    let mut total = vec![0.0; nf];
    for (sm, m) in acc.samples.iter().zip(&acc.mask) {
        let Some(r) = reach.get_mut(sm.face) else {
            continue;
        };
        total[sm.face] += sm.w;
        for (j, &k) in set.iter().enumerate() {
            if m >> k & 1 == 1 {
                r[j] += sm.w;
            }
        }
    }
    let round = roundstock::find(brep, s.min_grip).filter(|r| {
        let along = |&k: &usize| dot(r.axis, s.directions[k]).abs() > ALIGN;
        !s.machine_stock_faces && set.iter().any(along)
    });
    let flats: Vec<usize> = round.as_ref().map_or(Vec::new(), |r| {
        let flat = |f: &&Face| brep.is_stock_face(f) && dot(f.normal, r.axis).abs() < ALIGN;
        brep.faces.iter().filter(flat).map(|f| f.id).collect()
    });
    let round = round.map_or(Vec::new(), |r| r.faces);
    let most: Vec<Option<usize>> = brep
        .faces
        .iter()
        .map(|f| {
            let surface = brep.is_stock_face(f) && !flats.contains(&f.id);
            if !s.machine_stock_faces && (surface || round.contains(&f.id)) {
                return None;
            }
            let best = reach[f.id].iter().enumerate();
            best.fold(None, |b: Option<(usize, f64)>, (j, &w)| match b {
                Some((_, bw)) if bw >= w => b,
                _ if w > 0.0 => Some((j, w)),
                _ => b,
            })
            .map(|(j, _)| j)
        })
        .collect();
    // What each setup reaches of the area that the first setup of a face leaves.
    let mut rest = vec![vec![0.0; set.len()]; nf];
    for (sm, m) in acc.samples.iter().zip(&acc.mask) {
        let Some(&Some(first)) = most.get(sm.face) else {
            continue;
        };
        if m >> set[first] & 1 == 0 {
            for (j, &k) in set.iter().enumerate() {
                if m >> k & 1 == 1 {
                    rest[sm.face][j] += sm.w;
                }
            }
        }
    }
    let cut = (0..set.len())
        .map(|j| {
            let cuts = |f: &usize| {
                most[*f] == Some(j) || (most[*f].is_some() && rest[*f][j] > SHARE * total[*f])
            };
            (0..nf).filter(cuts).collect()
        })
        .collect();
    (cut, flats)
}

fn planes(brep: &Brep) -> impl Iterator<Item = &Face> {
    brep.faces
        .iter()
        .filter(|f| f.kind == "plane" && !f.vertices.is_empty())
}

fn range(f: &Face, a: V) -> (f64, f64) {
    f.vertices
        .iter()
        .map(|p| dot(*p, a))
        .fold((f64::MAX, f64::MIN), |(lo, hi), t| (lo.min(t), hi.max(t)))
}

fn all_vertices(brep: &Brep) -> impl Iterator<Item = &V> {
    brep.faces.iter().flat_map(|f| f.vertices.iter())
}

/// How the part can be held with the tool along `d` (the part's side `d` up), when the faces
/// `cut` are machined in this setup: a vise pair first, else a face to sit on. `vise` is how far
/// the vise opens; a pair farther apart still counts as a way to hold (a larger vise).
pub fn hold(brep: &Brep, d: V, cut: &[usize], grip: f64, vise: f64) -> Hold {
    hold_before(brep, d, (cut, &[]), grip, vise)
}

/// The same, when setups after this one cut the faces `later`: until then the stock is still on
/// them, so the jaws do not close on them. Whether the part can be held does not depend on `later`.
/// A face to sit on may be cut later: the stock under it is as flat.
pub fn hold_before(
    brep: &Brep,
    d: V,
    (cut, later): (&[usize], &[usize]),
    grip: f64,
    vise: f64,
) -> Hold {
    if let Some(Pair { faces, gap, .. }) = narrowest_pair(brep, d, (cut, later), grip) {
        return if gap <= vise + 1e-6 {
            Hold::Vise { faces }
        } else {
            Hold::WideVise { faces, gap }
        };
    }
    if narrowest_pair(brep, d, (cut, &[]), grip).is_some() {
        return Hold::Stock;
    }
    match seat(brep, d, cut, grip) {
        Some(face) => Hold::Seat { face },
        None => Hold::None,
    }
}

/// Two faces that vise jaws could close on.
#[derive(Debug, Clone)]
pub struct Pair {
    pub faces: [usize; 2],
    /// The distance between the two faces: how far the vise must open.
    pub gap: f64,
    /// The outward normal of the first face: the jaws' closing direction.
    pub normal: V,
    /// The length that the two faces share along the jaws.
    long: f64,
    /// The two faces along `normal` (second, first), and the top of the band they share.
    ends: [f64; 2],
    top: f64,
}

/// Two plane faces square to the jaws' closing direction (both parallel to `d`), facing apart,
/// not cut in this setup, that share a band at least `grip` high (along `d`) and `grip` long,
/// with no part of the part beside the jaws in that band (the part does not overhang them). Of
/// all such pairs the one that needs the smallest opening, and of equal ones the longest: the one
/// a machinist closes the vise on (CamCraftLabs#1084). None of the faces `later` either, which later
/// setups cut. A part that is lower than `grip` by the tolerance of MACH-THIN-PART sits on its flat
/// face; one with no such face keeps its pair, because the mesh of a round part is that much low.
pub fn narrowest_pair(
    brep: &Brep,
    d: V,
    (cut, later): (&[usize], &[usize]),
    grip: f64,
) -> Option<Pair> {
    if extent(brep, d) < grip - 1e-6 && seat(brep, d, cut, grip).is_some() {
        return None;
    }
    let sides = jaw_faces(brep, d, &[cut, later].concat());
    let mut all: Vec<Pair> = pairs(&sides, d, grip).collect();
    // Sizes that differ only by rounding are equal: then the first pair in the file.
    let round = |x: f64| (x / TOL).round();
    all.sort_by(|a, b| {
        let gap = round(a.gap).total_cmp(&round(b.gap));
        gap.then(round(b.long).total_cmp(&round(a.long)))
    });
    all.into_iter().find(|p| clear(brep, d, p))
}

/// The uncut plane faces that stand along the tool.
fn jaw_faces<'a>(brep: &'a Brep, d: V, cut: &[usize]) -> Vec<&'a Face> {
    planes(brep)
        .filter(|f| dot(f.normal, d).abs() < 1.0 - ALIGN && !cut.contains(&f.id))
        .collect()
}

fn pairs<'a>(sides: &'a [&'a Face], d: V, grip: f64) -> impl Iterator<Item = Pair> + 'a {
    sides
        .iter()
        .enumerate()
        .flat_map(|(i, a)| sides[i + 1..].iter().map(move |b| (*a, *b)))
        .filter_map(move |(a, b)| pair(a, b, d, grip))
}

fn pair(a: &Face, b: &Face, d: V, grip: f64) -> Option<Pair> {
    if dot(a.normal, b.normal) > -ALIGN {
        return None;
    }
    let (ta, tb) = (dot(a.vertices[0], a.normal), dot(b.vertices[0], a.normal));
    if tb > ta - TOL {
        return None; // b must lie behind a: the two sides of a block
    }
    let along = unit(cross(a.normal, d));
    let (ha, hb) = (range(a, d), range(b, d));
    let (la, lb) = (range(a, along), range(b, along));
    let (h0, h1) = (ha.0.max(hb.0), ha.1.min(hb.1));
    let long = la.1.min(lb.1) - la.0.max(lb.0);
    (h1 - h0 >= grip - TOL && long >= grip - TOL).then_some(Pair {
        faces: [a.id, b.id],
        gap: ta - tb,
        normal: a.normal,
        long,
        ends: [tb, ta],
        top: h1,
    })
}

/// Below the top of the gripped band, nothing sticks out past the jaws.
fn clear(brep: &Brep, d: V, p: &Pair) -> bool {
    all_vertices(brep)
        .filter(|v| dot(**v, d) <= p.top + TOL)
        .all(|v| {
            let t = dot(*v, p.normal);
            t <= p.ends[1] + TOL && t >= p.ends[0] - TOL
        })
}

/// A plane face at the bottom (normal `-d`, on the lowest level of the part along `d`), not cut
/// in this setup, at least `grip` wide at its narrowest, under the whole part (the part does not
/// overhang a box round the face). The box lies along the edges of the face or the sides of the
/// part, so the answer does not depend on how the part is turned in the file (CamCraftLabs#1084).
pub fn seat(brep: &Brep, d: V, cut: &[usize], grip: f64) -> Option<usize> {
    let low = all_vertices(brep)
        .map(|p| dot(*p, d))
        .fold(f64::MAX, f64::min);
    let (u, v) = square_to(d);
    planes(brep)
        .filter(|f| dot(f.normal, d) <= -ALIGN && !cut.contains(&f.id))
        .filter(|f| (range(f, d).0 - low).abs() < TOL)
        .find(|f| {
            let foot = Foot::of(brep, f, u, v);
            foot.width() >= grip - TOL && foot.boxes(brep, u, v)
        })
        .map(|f| f.id)
}

/// `face 3`, `faces 0, 3 and 9`, `faces 0, 1, ... and 4 more`.
pub fn faces_text(cut: &[usize]) -> String {
    let ids: Vec<String> = cut.iter().take(LIST).map(|f| f.to_string()).collect();
    let more = cut.len().saturating_sub(LIST);
    match ids.as_slice() {
        [] => t("plan.faces.none").into(),
        [_] => faces(&ids),
        all if more > 0 => tr!("plan.faces.more", list = all.join(", "), n = more),
        [list @ .., last] => {
            let list = tr!("list.and", list = list.join(", "), last = last);
            tr!("faces.other", faces = list)
        }
    }
}

/// How a setup is held, in words.
pub fn hold_text(h: &Hold) -> String {
    match h {
        Hold::Vise { faces: [a, b] } => tr!("plan.hold.vise", a = a, b = b),
        Hold::WideVise { faces: [a, b], gap } => {
            tr!("plan.hold.wide", a = a, b = b, gap = f1(*gap))
        }
        Hold::Stock => t("plan.hold.stock").into(),
        Hold::Seat { face } => tr!("plan.hold.seat", face = face),
        Hold::None => t("plan.hold.none").into(),
    }
}

/// One line of the plan: `top: cuts faces 0 and 3; held in a vise on faces 1 and 2`.
pub fn setup_text(p: &Setup) -> String {
    tr!(
        "plan.setup",
        side = p.side,
        faces = faces_text(&p.faces),
        hold = hold_text(&p.hold)
    )
}

/// The whole plan, the setups separated by ` | `.
pub fn text(plan: &[Setup]) -> String {
    plan.iter().map(setup_text).collect::<Vec<_>>().join(" | ")
}
