//! How far a one-piece silicone mold must stretch to let the part out (CamCraftLabs#961, the
//! parts of CamCraftLabs#970). The part leaves along one direction, and the mold comes straight
//! off: each loop of silicone stays level. One that is peeled off over one side first leans, and
//! can be shorter than what is said here. A loop of silicone that lies
//! round the part at some height must let every section behind it pass. A closed curve round a
//! section is never shorter than the section's convex hull, and the shortest loop of silicone at
//! that height is the hull there. So the loop grows by at least the ratio of the two hull
//! lengths. For round sections on one axis this is the stretch itself, (D - d) / d. Where the part
//! stands in separate legs, each leg has loops of its own (stretch_loops.rs). What the stretch is
//! compared with, for one silicone or for a face coat and its backing, is in stretch_layers.rs.
//! Provenance: our own geometry; the elongation at break is the maker's (data/mold/materials.json).

use crate::catalog::{f1, f2, faces_near, t, tr};
use crate::hit::{Hit, HitSpec, hit};
use crate::mesh::frame;
use crate::rules::Rules;
use crate::settings::label;
use crate::stretch_layers as layers;
use crate::stretch_loops::Loops;
use crate::stretch_opening::{level_opening, square_to};
use crate::stretch_section::{inside, way_out};
use crate::stretch_space::{Comes, Spaces, leaves};
use findings::{Report, Severity};
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, add, cross, dot, len, sample_surface, scale, unit};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

pub const RULE: &str = "RESIN-STRETCH";

/// An undercut no deeper than this is not told from the mesh, mm: the reader's mesh lies up to
/// 0.1 mm off a round surface (tools/mold-examples/make.sh), and a little is left for rounding.
pub const LEAST_DEPTH_MM: f64 = 0.12;
/// A face that leans no more than this (the sine of its angle, 0.57 degrees) counts as level: a
/// direction typed with two decimals is up to 0.005 off on each axis, so up to 0.0087 in all.
pub const OFF_SQUARE: f64 = 0.01;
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
    /// The maker's stress at 100 % stretch (the "100 % modulus"), psi. It is one point of the
    /// curve, not a stiffness: it is never scaled to another stretch.
    pub modulus_100_psi: Option<f64>,
    pub modulus_source: String,
    /// The maker's tear strength (die B), pli: shown as it is, and compared with nothing.
    pub tear_die_b_pli: Option<f64>,
    pub tear_source: String,
}

#[derive(Debug, Clone)]
pub struct StretchSettings {
    /// The way the part leaves the mold, out through the opening: square to the face there.
    pub out: V,
    /// The silicone of the mold. With a `backing` it is the face coat, the layer on the part.
    pub silicone: Option<Silicone>,
    /// The silicone behind a face coat. Both layers stretch by the same share, and each is
    /// compared with its own values. Given alone, it is taken as the one silicone of the mold.
    pub backing: Option<Silicone>,
    /// True with the master on a board at the opening. Else silicone comes from below the part too.
    pub board: bool,
}

impl Default for StretchSettings {
    /// The master stands on the board, so the opening of the mold is at the part's lowest side.
    fn default() -> Self {
        StretchSettings {
            out: [0.0, 0.0, -1.0],
            silicone: None,
            backing: None,
            board: true,
        }
    }
}

/// One place where the silicone lies tighter round the part than a section that must pass it.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Neck {
    /// The least stretch of a loop of silicone that stays level there, per cent of its length.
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
    /// The maker's stress at 100 % stretch of the silicone (the face coat), psi, when the stretch
    /// here is at most 100 %: the stress is then at or under it, as long as it rises with the
    /// stretch. None above 100 %, where the data sheet has no value, and with no such value.
    pub stress_under_psi: Option<f64>,
    /// The same for the backing.
    pub backing_stress_under_psi: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Stretch {
    pub out: V,
    pub silicone: Option<Silicone>,
    pub backing: Option<Silicone>,
    /// False when the stretch of an undercut round the outside is not measured, because the part
    /// has no face at the opening to stand on: `necks` is then empty, and that does not say that
    /// there is no undercut (CamCraftLabs#1219).
    pub measured: bool,
    pub necks: Vec<Neck>,
    /// Faces that hold the silicone where a loop round the outside does not tell the stretch: in a
    /// hole, a pocket or a hollow.
    pub not_measured: Vec<usize>,
    pub report: Report,
}

/// The least and the greatest height of each level face along `out`, by its id.
fn level_faces(mesh: &Mesh, out: V) -> BTreeMap<usize, (f64, f64)> {
    let mut leans = BTreeSet::new();
    let mut ends: BTreeMap<usize, (f64, f64)> = BTreeMap::new();
    for t in &mesh.tris {
        if len(cross(t.n, out)) > OFF_SQUARE {
            leans.insert(t.face);
        }
        let e = ends.entry(t.face).or_insert((f64::MAX, f64::MIN));
        for h in [t.a, t.b, t.c].map(|p| dot(p, out)) {
            *e = (e.0.min(h), e.1.max(h));
        }
    }
    ends.retain(|f, _| !leans.contains(f));
    ends
}

/// True when silicone at `p`, just off a face with normal `n`, stands between two walls of the part:
/// that face and one across from it, or one on either side of it. The lines run along the face, not
/// level, so a way out that leans makes no wall of the ledge below.
fn between(mesh: &Mesh, p: V, n: V, (u, v, out): (V, V, V)) -> bool {
    let both = |w: V| mesh.blocked(p, w) && mesh.blocked(p, scale(w, -1.0));
    let across = cross(n, out);
    mesh.blocked(p, n)
        || if len(across) > OFF_SQUARE {
            both(unit(across))
        } else {
            both(u) || both(v)
        }
}

/// Gives each neck its faces, and returns the faces that hold silicone outside every neck. Where
/// the necks are not `measured`, they do not tell what is outside, and only a face where silicone
/// stands between two walls of the part is returned: in a bore or a groove.
fn held(
    mesh: &Mesh,
    (u, v, out): (V, V, V),
    (measured, board): (bool, bool),
    loops: &mut Loops,
) -> Vec<usize> {
    let span = (0..3).map(|k| mesh.hi[k] - mesh.lo[k]).fold(0.0, f64::max);
    let back = scale(out, -1.0);
    let flat = |p: V| [dot(p, u), dot(p, v)];
    let count = loops.necks.len();
    let mut of_neck: Vec<BTreeMap<usize, f64>> = vec![BTreeMap::new(); count];
    let mut other: BTreeMap<usize, f64> = BTreeMap::new();
    let mut nearest = vec![f64::MAX; count];
    let corners = mesh.tris.iter().flat_map(|t| [t.a, t.b, t.c]);
    let levels = level_faces(mesh, out);
    let opening = corners.map(|p| dot(p, out)).fold(f64::MIN, f64::max);
    // Where silicone runs to: asked only when a face would hold it (CamCraftLabs#1219).
    let spaces = Spaces::new(mesh, opening, (u, v, out));
    for s in sample_surface(mesh, (span / POINTS).max(0.3)) {
        // As the part goes out, the silicone on its face goes the other way and meets the part.
        let start = add(s.p, scale(s.n, LEAST_DEPTH_MM));
        let h = dot(s.p, out);
        // The mold is open at the part's last height: no silicone lies on the face there.
        let at_opening = h > opening - LEAST_DEPTH_MM && dot(s.n, out) > 0.0;
        let side = add(s.n, scale(out, -dot(s.n, out)));
        // A level face may lean a little: just past the whole of it is the silicone, and just
        // behind the whole of it the material.
        let ends = levels.get(&s.face).copied();
        let ends = ends.or((dot(side, side) < 1e-6).then_some((h, h)));
        let level = ends.is_some();
        // From a level face the way back is square to it: the straight wall beside the floor of a
        // pocket does not hold the silicone because the way out leans a little.
        let behind = scale(s.n, -dot(s.n, out).signum());
        let way_back = if level { behind } else { back };
        if at_opening || !mesh.blocked(start, way_back) {
            continue;
        }
        // Silicone round the outside comes free when it widens by the depth of its neck. Silicone
        // in a hole or a pocket does not: it is not part of a loop round the outside.
        let widens = |by: f64, clear: f64| {
            let way = unit(side);
            let free = mesh.hit(start, way).is_none_or(|(far, _)| far > clear);
            free && !mesh.blocked(add(start, scale(way, by)), back)
        };
        // The loop lies on the hull of its section. A level face is on it when it lies outside
        // that hull, on the side of the silicone; any other face when its way out of the hull is
        // free.
        let (silicone, material) = match ends {
            Some((lo, hi)) if dot(s.n, out) > 0.0 => (loops.past(hi), loops.before(lo)),
            Some((lo, hi)) => (loops.before(lo), loops.past(hi)),
            None => (h, h),
        };
        let p = flat(s.p);
        let outside = |n: usize, branch: usize| {
            let ring = loops.ring_at(n, branch, p, silicone);
            ring.is_some_and(|ring| {
                if level {
                    return way_out(ring, p, [1.0, 0.0]) == 0.0;
                }
                let by = loops.necks[n].neck.depth_mm + LEAST_DEPTH_MM;
                widens(by, by.max(way_out(ring, flat(start), flat(unit(side)))))
            })
        };
        let mut own = loops.necks_at(silicone);
        let branch = if level || !own.is_empty() {
            loops.branch_at(p, material)
        } else {
            None
        };
        if !own.is_empty() {
            own.retain(|n| branch.is_some_and(|b| outside(*n, b)));
        }
        // Just past the end of a neck the undercut is as deep as the mesh is off the surface, on
        // the face itself and on the edge that holds it.
        let slight = 2.0 * LEAST_DEPTH_MM;
        // A level step on the outside is as slight when it stands out no further than that.
        let step = |b: usize| {
            let (past, behind) = (loops.ring_of(b, silicone), loops.ring_of(b, material));
            past.is_some_and(|r| inside(r, p) <= 0.0)
                && behind.is_some_and(|r| inside(r, p) <= slight)
        };
        let shallow = || match level {
            true => branch.is_some_and(step),
            false => widens(slight, slight),
        };
        if own.is_empty() && shallow() {
            continue;
        }
        if own.is_empty() {
            if !measured && !between(mesh, start, s.n, (u, v, out)) {
                continue;
            }
            let holds = match spaces.comes(s.p, s.n) {
                Comes::Beside => true,
                // Open below, silicone leaves a straight pocket, and is held behind a mouth.
                Comes::Below => !board && !leaves(mesh, s.p, s.n, scale(way_back, -1.0)),
                Comes::Never => false,
            };
            if !holds {
                continue;
            }
            *other.entry(s.face).or_insert(0.0) += s.w;
        }
        for i in own {
            *of_neck[i].entry(s.face).or_insert(0.0) += s.w;
            let n = &mut loops.necks[i].neck;
            let off = (h - (n.from_mm + n.to_mm) / 2.0).abs();
            if off < nearest[i] {
                (nearest[i], n.at) = (off, s.p);
            }
        }
    }
    let ids = |m: &BTreeMap<usize, f64>| -> Vec<usize> {
        let large = m.iter().filter(|(_, area)| **area > LEAST_AREA_MM2);
        large.map(|(f, _)| *f).collect()
    };
    for (n, m) in loops.necks.iter_mut().zip(&of_neck) {
        n.neck.faces = ids(m);
    }
    ids(&other)
}

fn neck_hit(rules: &Rules, n: &Neck, s: &StretchSettings) -> Hit {
    let measured = tr!(
        "stretch.measure",
        pct = f1(n.stretch_pct),
        from = f1(n.loop_mm),
        to = f1(n.passes_mm)
    );
    let (out, depth) = (label(s.out), f2(n.depth_mm));
    // A neck that asks for no stretch has a sentence of its own, with no "0.0 %" in it.
    let what = if layers::no_stretch(n) {
        tr!("stretch.what.none", out = out, depth = depth)
    } else {
        tr!(
            "stretch.what",
            pct = f1(n.stretch_pct),
            out = out,
            depth = depth
        )
    };
    hit(
        rules,
        HitSpec {
            rule: RULE,
            severity: Some(layers::severity(n, s)),
            what,
            detail: faces_near(&n.faces, n.at),
            measure: Some((measured, layers::limit(n, s))),
            extra: layers::stress_notes(n, s),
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

/// The finding that stands in place of every number when no face lies at the opening for the part
/// to stand on (CamCraftLabs#1219). The faces inside are then not all named, and the text says so,
/// also when none is named (CamCraftLabs#1275).
fn unmeasured_hit(rules: &Rules, out: V) -> Hit {
    hit(
        rules,
        HitSpec {
            rule: RULE,
            severity: Some(Severity::Costly),
            what: tr!("stretch.unsquare.what", out = label(out)),
            detail: String::new(),
            measure: None,
            extra: t("stretch.unsquare.why").into(),
            first_fix: None,
            faces: Vec::new(),
            at: [0.0; 3],
        },
    )
}

/// The stretch that a one-piece silicone mold of the part needs to let it out.
pub fn stretch(rules: &Rules, brep: &Brep, s: &StretchSettings) -> Result<Stretch, String> {
    let (_, _, w) = frame(s.out)?;
    // A lean of up to about half a degree is taken as square: the way out is snapped to a flat
    // face at the opening when one stands square to it, so the cuts do not lean across a ledge
    // (CamCraftLabs#1219). An axis is typed exactly: it is not turned to a side with draft.
    let axis = s.out.iter().filter(|x| **x != 0.0).count() == 1;
    let snapped = square_to(brep, w).filter(|_| !axis);
    let (u, v, w) = frame(snapped.unwrap_or(w))?;
    let (level, stands) = level_opening(brep, w);
    let mesh = Mesh::from_brep(&level);
    if mesh.tris.is_empty() {
        return Err(t("stretch.no_mesh").into());
    }
    let turned = |p: V| [dot(p, u), dot(p, v), dot(p, w)];
    let corners = mesh.tris.iter().map(|t| [t.a, t.b, t.c].map(turned));
    let mut loops = Loops::new(&corners.collect::<Vec<_>>());
    // On a round end or an edge no face lies at the opening, and no number is to be used
    // (CamCraftLabs#1219).
    let measured = stands || loops.necks.is_empty();
    let not_measured = held(&mesh, (u, v, w), (measured, s.board), &mut loops);
    let mut necks: Vec<Neck> = loops.necks.into_iter().map(|l| l.neck).collect();
    let mut hits: Vec<Hit> = Vec::new();
    if !measured {
        necks.clear();
        hits.push(unmeasured_hit(rules, s.out));
    }
    necks.iter_mut().for_each(|n| layers::stress(n, s));
    hits.extend(necks.iter().map(|n| neck_hit(rules, n, s)));
    // The faces inside are held whatever the part stands on.
    if !not_measured.is_empty() {
        hits.push(inside_hit(rules, brep, &not_measured, s.out));
    }
    let report = Report::new(hits.into_iter().map(|h| h.finding).collect());
    Ok(Stretch {
        out: s.out,
        silicone: s.silicone.clone(),
        backing: s.backing.clone(),
        measured,
        necks,
        not_measured,
        report,
    })
}
