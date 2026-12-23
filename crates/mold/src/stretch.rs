//! How far a one-piece silicone mold must stretch to let the part out (CamCraftLabs#961, the
//! parts of CamCraftLabs#970). The part leaves along one direction. A loop of silicone that lies
//! round the part at some height must let every section behind it pass. A closed curve round a
//! section is never shorter than the section's convex hull, and the shortest loop of silicone at
//! that height is the hull there. So the loop grows by at least the ratio of the two hull
//! lengths. For round sections on one axis this is the stretch itself, (D - d) / d.
//! Provenance: our own geometry; the elongation at break is the maker's (data/mold/materials.json).

use crate::catalog::{f1, f2, faces_near, t, tr};
use crate::hit::{Hit, HitSpec, hit};
use crate::mesh::frame;
use crate::rules::Rules;
use crate::settings::label;
use findings::{Report, Severity};
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, add, dot, sample_surface, scale, unit};
use serde::Serialize;
use std::collections::BTreeMap;
use std::f64::consts::TAU;

pub const RULE: &str = "RESIN-STRETCH";

/// An undercut no deeper than this is not told from the mesh, mm: the reader's mesh lies up to
/// 0.1 mm off a round surface (tools/mold-examples/make.sh), and a little is left for rounding.
pub const LEAST_DEPTH_MM: f64 = 0.12;
/// Directions round the part in which the depth is measured.
const WAYS: usize = 180;
/// Just above and below a height where faces meet, mm.
const BESIDE_MM: f64 = 1e-3;
/// Heights closer together than this share of the part's length are cut once.
const FINEST: f64 = 1.0 / 2000.0;
/// The part is cut at least this many times along its length.
const CUTS: f64 = 200.0;
/// The points on the faces lie this share of the part's size apart (0.3 mm at least).
const POINTS: f64 = 100.0;
/// A face holds the silicone when more than this area of it does, mm2.
const LEAST_AREA_MM2: f64 = 0.1;

/// The silicone of the mold and its elongation at break in per cent, when known.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Silicone {
    pub name: String,
    pub elongation_pct: Option<f64>,
    /// Where the elongation comes from: the source and its page, or the user.
    pub source: String,
}

#[derive(Debug, Clone)]
pub struct StretchSettings {
    /// The way the part leaves the mold, out through the opening.
    pub out: V,
    pub silicone: Option<Silicone>,
}

impl Default for StretchSettings {
    /// The master stands on the board, so the opening of the mold is at the part's lowest side.
    fn default() -> Self {
        StretchSettings {
            out: [0.0, 0.0, -1.0],
            silicone: None,
        }
    }
}

/// One place where the silicone lies tighter round the part than a section that must pass it.
#[derive(Debug, Clone, Serialize)]
pub struct Neck {
    /// The least stretch of a loop of silicone there, per cent of its length.
    pub stretch_pct: f64,
    /// How far a passing section stands out over the neck, on the side where it is most.
    pub depth_mm: f64,
    /// The length of the loop at the neck, and of the hull of the widest section that passes it.
    pub loop_mm: f64,
    pub passes_mm: f64,
    /// The heights along the way out between which the neck lies.
    pub from_mm: f64,
    pub to_mm: f64,
    pub faces: Vec<usize>,
    pub at: V,
}

#[derive(Debug, Clone, Serialize)]
pub struct Stretch {
    pub out: V,
    pub silicone: Option<Silicone>,
    pub necks: Vec<Neck>,
    /// Faces that hold the silicone where a loop round the outside does not tell the stretch: in a
    /// hole, a pocket or a hollow.
    pub not_measured: Vec<usize>,
    pub report: Report,
}

/// The outline of one cut: the length of its hull and how far it reaches each way.
struct Cut {
    h: f64,
    hull: f64,
    reach: Vec<f64>,
}

type P = [f64; 2];

/// One side of the convex hull of sorted points, without its last point.
fn half(points: impl Iterator<Item = P>) -> Vec<P> {
    let mut out: Vec<P> = Vec::new();
    for q in points {
        while let [.., o, a] = out.as_slice() {
            if (a[0] - o[0]) * (q[1] - o[1]) - (a[1] - o[1]) * (q[0] - o[0]) > 0.0 {
                break;
            }
            out.pop();
        }
        out.push(q);
    }
    out.pop();
    out
}

/// The convex hull (Andrew's monotone chain).
fn hull(mut p: Vec<P>) -> Vec<P> {
    p.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    p.dedup();
    let mut out = half(p.iter().copied());
    out.extend(half(p.iter().rev().copied()));
    out
}

fn around(p: &[P]) -> f64 {
    let next = p.iter().cycle().skip(1);
    p.iter()
        .zip(next)
        .map(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1]))
        .sum()
}

/// The cut of the triangles (in the frame of the way out) at height `h`; None where it is empty.
fn cut(tris: &[[V; 3]], h: f64) -> Option<Cut> {
    let mut points = Vec::new();
    for tri in tris {
        for (a, b) in [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])] {
            if (a[2] < h) != (b[2] < h) {
                let k = (h - a[2]) / (b[2] - a[2]);
                points.push([a[0] + k * (b[0] - a[0]), a[1] + k * (b[1] - a[1])]);
            }
        }
    }
    let ring = hull(points);
    if ring.len() < 3 {
        return None;
    }
    let reach = (0..WAYS)
        .map(|i| {
            let (s, c) = (TAU * i as f64 / WAYS as f64).sin_cos();
            let along = ring.iter().map(|p| p[0] * c + p[1] * s);
            along.fold(f64::MIN, f64::max)
        })
        .collect();
    Some(Cut {
        h,
        hull: around(&ring),
        reach,
    })
}

/// The heights to cut at: beside every height of a vertex, and between them.
fn heights(tris: &[[V; 3]]) -> Vec<f64> {
    let mut z: Vec<f64> = tris.iter().flatten().map(|p| p[2]).collect();
    z.sort_by(f64::total_cmp);
    let (Some(&lo), Some(&hi)) = (z.first(), z.last()) else {
        return Vec::new();
    };
    let finest = ((hi - lo) * FINEST).max(4.0 * BESIDE_MM);
    let mut level = vec![lo];
    let mut last = lo;
    for h in z {
        if h - last >= finest {
            level.push(h);
            last = h;
        }
    }
    // The last height is the lip of the opening: it is always cut.
    if hi - last > 4.0 * BESIDE_MM {
        level.push(hi);
    } else if let Some(end) = level.last_mut().filter(|_| hi > last && last > lo) {
        *end = hi;
    }
    let mut out = Vec::new();
    for w in level.windows(2) {
        let (a, b) = (w[0] + BESIDE_MM, w[1] - BESIDE_MM);
        let n = ((b - a) * CUTS / (hi - lo)).ceil().max(2.0) as usize;
        out.extend((0..=n).map(|i| a + (b - a) * i as f64 / n as f64));
    }
    out
}

/// The necks of the part: runs of cuts that a section behind them stands out over. The part
/// leaves towards greater heights, so the sections behind a cut are the ones below it.
fn necks(cuts: &[Cut]) -> Vec<Neck> {
    let mut out: Vec<Neck> = Vec::new();
    let mut open = false;
    let (mut widest, mut reach) = (0.0f64, vec![f64::MIN; WAYS]);
    for c in cuts {
        let over = reach.iter().zip(&c.reach).map(|(r, own)| r - own);
        let depth = over.fold(0.0, f64::max);
        // A section that only stands to one side can pass a loop that shifts: 0 at least.
        let pct = ((widest / c.hull - 1.0) * 100.0).max(0.0);
        let deep = depth > LEAST_DEPTH_MM;
        if deep && !open {
            out.push(Neck {
                stretch_pct: pct,
                depth_mm: depth,
                loop_mm: c.hull,
                passes_mm: widest,
                from_mm: c.h,
                to_mm: c.h,
                faces: Vec::new(),
                at: [0.0; 3],
            });
        }
        if let Some(n) = out.last_mut().filter(|_| deep) {
            n.to_mm = c.h;
            n.depth_mm = n.depth_mm.max(depth);
            if pct > n.stretch_pct {
                (n.stretch_pct, n.loop_mm, n.passes_mm) = (pct, c.hull, widest);
            }
        }
        open = deep;
        widest = widest.max(c.hull);
        for (r, own) in reach.iter_mut().zip(&c.reach) {
            *r = r.max(*own);
        }
    }
    out
}

/// Gives each neck its faces, and returns the faces that hold silicone outside every neck.
fn held(mesh: &Mesh, out: V, necks: &mut [Neck]) -> Vec<usize> {
    let span = (0..3).map(|k| mesh.hi[k] - mesh.lo[k]).fold(0.0, f64::max);
    let back = scale(out, -1.0);
    let mut of_neck: Vec<BTreeMap<usize, f64>> = vec![BTreeMap::new(); necks.len()];
    let mut other: BTreeMap<usize, f64> = BTreeMap::new();
    let mut nearest = vec![f64::MAX; necks.len()];
    let corners = mesh.tris.iter().flat_map(|t| [t.a, t.b, t.c]);
    let opening = corners.map(|p| dot(p, out)).fold(f64::MIN, f64::max);
    for s in sample_surface(mesh, (span / POINTS).max(0.3)) {
        // As the part goes out, the silicone on its face goes the other way and meets the part.
        let start = add(s.p, scale(s.n, LEAST_DEPTH_MM));
        let h = dot(s.p, out);
        // The mold is open at the part's last height: no silicone lies on the face there.
        let at_opening = h > opening - LEAST_DEPTH_MM && dot(s.n, out) > 0.0;
        if at_opening || !mesh.blocked(start, back) {
            continue;
        }
        let side = add(s.n, scale(out, -dot(s.n, out)));
        // Silicone round the outside comes free when it widens by the depth of its neck. Silicone
        // in a hole or a pocket does not: it is not part of a loop round the outside.
        let level = dot(side, side) < 1e-6;
        let widens = |by: f64| {
            let way = unit(side);
            let clear = mesh.hit(start, way).is_none_or(|(far, _)| far > by);
            clear && !mesh.blocked(add(start, scale(way, by)), back)
        };
        let near = 2.0 * BESIDE_MM;
        let neck = necks.iter().position(|n| {
            let there = h >= n.from_mm - near && h <= n.to_mm + near;
            there && (level || widens(n.depth_mm + LEAST_DEPTH_MM))
        });
        // Just past the end of a neck the undercut is as deep as the mesh is off the surface, on
        // the face itself and on the edge that holds it.
        if neck.is_none() && !level && widens(2.0 * LEAST_DEPTH_MM) {
            continue;
        }
        let Some(i) = neck else {
            *other.entry(s.face).or_insert(0.0) += s.w;
            continue;
        };
        *of_neck[i].entry(s.face).or_insert(0.0) += s.w;
        let off = (h - (necks[i].from_mm + necks[i].to_mm) / 2.0).abs();
        if off < nearest[i] {
            (nearest[i], necks[i].at) = (off, s.p);
        }
    }
    let ids = |m: &BTreeMap<usize, f64>| -> Vec<usize> {
        let large = m.iter().filter(|(_, area)| **area > LEAST_AREA_MM2);
        large.map(|(f, _)| *f).collect()
    };
    for (n, m) in necks.iter_mut().zip(&of_neck) {
        n.faces = ids(m);
    }
    ids(&other)
}

fn neck_hit(rules: &Rules, n: &Neck, s: &StretchSettings) -> Hit {
    let breaks = s.silicone.as_ref().and_then(|k| k.elongation_pct);
    let limit = match (&s.silicone, breaks) {
        (Some(k), Some(e)) => tr!(
            "stretch.limit",
            pct = f1(e),
            silicone = k.name,
            source = k.source
        ),
        (Some(k), None) => tr!("stretch.limit.missing", silicone = k.name),
        (None, _) => t("stretch.limit.none").into(),
    };
    let severity = match breaks {
        Some(e) if n.stretch_pct >= e => Severity::WillFail,
        _ => Severity::Note,
    };
    let measured = tr!(
        "stretch.measure",
        pct = f1(n.stretch_pct),
        from = f1(n.loop_mm),
        to = f1(n.passes_mm)
    );
    hit(
        rules,
        HitSpec {
            rule: RULE,
            severity: Some(severity),
            what: tr!(
                "stretch.what",
                pct = f1(n.stretch_pct),
                out = label(s.out),
                depth = f2(n.depth_mm)
            ),
            detail: faces_near(&n.faces, n.at),
            measure: Some((measured, limit)),
            extra: String::new(),
            first_fix: None,
            faces: n.faces.clone(),
            at: n.at,
        },
    )
}

/// The faces that hold the silicone in a place that no loop round the outside measures.
fn inside_hit(rules: &Rules, brep: &Brep, faces: &[usize], out: V) -> Hit {
    let first = brep.faces.iter().find(|f| faces.first() == Some(&f.id));
    let at = first.map_or([0.0; 3], |f| brep.centre(f));
    hit(
        rules,
        HitSpec {
            rule: RULE,
            severity: Some(Severity::Costly),
            what: tr!("stretch.inside.what", out = label(out)),
            detail: faces_near(faces, at),
            measure: None,
            extra: t("stretch.inside.why").into(),
            first_fix: None,
            faces: faces.to_vec(),
            at,
        },
    )
}

/// The stretch that a one-piece silicone mold of the part needs to let it out.
pub fn stretch(rules: &Rules, brep: &Brep, s: &StretchSettings) -> Result<Stretch, String> {
    let mesh = Mesh::from_brep(brep);
    if mesh.tris.is_empty() {
        return Err(t("stretch.no_mesh").into());
    }
    let (u, v, w) = frame(s.out)?;
    let turned = |p: V| [dot(p, u), dot(p, v), dot(p, w)];
    let corners = mesh.tris.iter().map(|t| [t.a, t.b, t.c].map(turned));
    let tris: Vec<[V; 3]> = corners.collect();
    let cuts: Vec<Cut> = heights(&tris)
        .into_iter()
        .filter_map(|h| cut(&tris, h))
        .collect();
    let mut necks = necks(&cuts);
    let not_measured = held(&mesh, w, &mut necks);
    let mut hits: Vec<Hit> = necks.iter().map(|n| neck_hit(rules, n, s)).collect();
    if !not_measured.is_empty() {
        hits.push(inside_hit(rules, brep, &not_measured, s.out));
    }
    Ok(Stretch {
        out: s.out,
        silicone: s.silicone.clone(),
        necks,
        not_measured,
        report: Report::new(hits.into_iter().map(|h| h.finding).collect()),
    })
}
