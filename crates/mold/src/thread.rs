//! MOLD-THREAD (CamCraftLabs#644): the mold actions of a molded thread that the user marks by
//! the face of its cylinder and its pitch. An external thread whose axis lies in the parting
//! plane is formed by the two halves; any other external thread needs slides, an internal one an
//! unscrewing or collapsible core; a fine pitch is hard to mold; a thread that runs into a flat
//! face has no plain stop. A marked thread is not reported again as an undercut or as a face
//! without draft. Helices are not detected.
//! Sources (in data/mold/rules.json): LANXESS, Part and Mold Design Guide, p. 35; Malloy,
//! Plastic Part Design for Injection Molding, pp. 102 and 105. Our own geometry.

use crate::catalog::{f2, faces_near, sure, t as text, tr};
use crate::hit::{Hit, HitSpec, face_list, hit};
use crate::rules::Rules;
use crate::settings::label;
use crate::topo::adjacency;
use findings::Severity;
use machinability::brep::{Brep, Face};
use machinability::geom::{V, add, dot, len, scale, sub, unit};
use serde::{Deserialize, Serialize};

const RULE: &str = "MOLD-THREAD";
/// An axis within this cosine of the parting plane lies in it (about 1 degree).
const IN_PLANE: f64 = 0.02;
/// A flat face within this cosine of the axis is square to it.
const SQUARE: f64 = 0.999;
/// Two cylinders whose axes and radii agree within this (mm) are one surface.
const SAME_MM: f64 = 0.01;

/// A thread the user marks: faces of its cylinder, and its pitch in mm.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Thread {
    pub faces: Vec<usize>,
    pub pitch: f64,
}

/// Reads threads as `F3:3` or `F3,F4:1.5;F9:0.5` (faces, then the pitch in mm). An empty text
/// is no thread.
pub fn parse_threads(text: &str) -> Result<Vec<Thread>, String> {
    text.split(';')
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(|t| {
            let bad = || tr!("thread.bad_mark", mark = t);
            let (faces, pitch) = t.split_once(':').ok_or_else(bad)?;
            let faces = crate::settings::parse_faces(faces)?;
            let pitch: f64 = pitch.trim().parse().map_err(|_| bad())?;
            if !(pitch.is_finite() && pitch > 0.0) {
                return Err(bad());
            }
            Ok(Thread { faces, pitch })
        })
        .collect()
}

/// A marked thread found on the part.
#[derive(Debug, Clone)]
pub struct Found {
    /// The marked faces, with the other pieces of the cylinder around the same length.
    pub faces: Vec<usize>,
    pitch: f64,
    /// A unit vector along the axis, and the points of the axis at the two ends of the faces.
    axis: V,
    ends: [V; 2],
    internal: bool,
}

struct Cylinder {
    axis: V,
    origin: V,
    radius: f64,
    concave: bool,
}

fn cylinder(f: &Face) -> Option<Cylinder> {
    if f.kind != "cylinder" {
        return None;
    }
    let axis = f.axis.filter(|a| len(*a) > 1e-9)?;
    Some(Cylinder {
        axis: unit(axis),
        origin: f.origin?,
        radius: f.radius?,
        concave: f.concave?,
    })
}

/// True when the two faces are pieces of one cylindrical surface.
fn same_surface(a: &Cylinder, b: &Cylinder) -> bool {
    let d = sub(b.origin, a.origin);
    let off = sub(d, scale(a.axis, dot(d, a.axis)));
    dot(a.axis, b.axis).abs() > SQUARE
        && len(off) < SAME_MM
        && (a.radius - b.radius).abs() < SAME_MM
        && a.concave == b.concave
}

/// Where a face begins and ends along the axis, measured from `from`.
fn span(f: &Face, from: V, axis: V) -> (f64, f64) {
    f.vertices
        .iter()
        .map(|v| dot(sub(*v, from), axis))
        .fold((f64::MAX, f64::MIN), |(lo, hi), t| (lo.min(t), hi.max(t)))
}

/// `faces` and the faces next to them that `join` accepts, and so on from those.
fn grow(
    adj: &[Vec<usize>],
    mut faces: Vec<usize>,
    join: impl Fn(&[usize], usize) -> bool,
) -> Vec<usize> {
    let mut i = 0;
    while i < faces.len() {
        for n in adj.get(faces[i]).into_iter().flatten() {
            if !faces.contains(n) && join(&faces, *n) {
                faces.push(*n);
            }
        }
        i += 1;
    }
    faces
}

/// The threads of `marks` on the part. Every marked face must be a piece of one cylinder, joined
/// to the others: a mark hides other findings, so a mixed one is refused, not guessed at. A
/// marked face brings the pieces around the same length of its cylinder with it (a reader may cut
/// one into halves), not a plain length before or after it.
pub fn find(brep: &Brep, marks: &[Thread]) -> Result<Vec<Found>, String> {
    let adj = adjacency(brep);
    let mut taken: Vec<usize> = Vec::new();
    let mut out = Vec::new();
    for t in marks {
        let name = face_list(&t.faces);
        if !(t.pitch.is_finite() && t.pitch > 0.0) {
            return Err(tr!("thread.no_pitch", faces = name));
        }
        if let Some(f) = t.faces.iter().find(|f| **f >= brep.faces.len()) {
            return Err(tr!("thread.no_face", faces = name, face = f));
        }
        let not_one = || tr!("thread.not_one", faces = name);
        let start = *t.faces.first().ok_or_else(not_one)?;
        let first = cylinder(&brep.faces[start]).ok_or_else(not_one)?;
        let same = |n: usize| cylinder(&brep.faces[n]).is_some_and(|c| same_surface(&first, &c));
        let joined = grow(&adj, vec![start], |_, n| same(n));
        if t.faces.iter().any(|f| !joined.contains(f)) {
            return Err(not_one());
        }
        let of = |f: usize| span(&brep.faces[f], first.origin, first.axis);
        let mut faces = grow(&adj, t.faces.clone(), |have, n| {
            let (lo, hi) = of(n);
            same(n)
                && have.iter().any(|f| {
                    let (a, b) = of(*f);
                    hi.min(b) - lo.max(a) > SAME_MM
                })
        });
        faces.sort_unstable();
        faces.dedup();
        let (lo, hi) = faces
            .iter()
            .map(|f| of(*f))
            .fold((f64::MAX, f64::MIN), |(lo, hi), (a, b)| {
                (lo.min(a), hi.max(b))
            });
        if lo > hi {
            return Err(tr!("thread.no_mesh", faces = name));
        }
        if faces.iter().any(|f| taken.contains(f)) {
            return Err(tr!("thread.twice", faces = name));
        }
        taken.extend(&faces);
        out.push(Found {
            faces,
            pitch: t.pitch,
            axis: first.axis,
            ends: [lo, hi].map(|s| add(first.origin, scale(first.axis, s))),
            internal: first.concave,
        });
    }
    Ok(out)
}

impl Found {
    /// The middle of the threaded length, on the axis.
    fn middle(&self) -> V {
        scale(add(self.ends[0], self.ends[1]), 0.5)
    }

    /// The height along the pull of the end of the axis farthest from the parting plane.
    fn farthest(&self, pull: V, parting: f64) -> f64 {
        let [a, b] = self.ends.map(|p| dot(p, pull));
        if (a - parting).abs() > (b - parting).abs() {
            a
        } else {
            b
        }
    }

    fn in_parting_plane(&self, pull: V, parting: f64, tol: f64) -> bool {
        dot(self.axis, pull).abs() < IN_PLANE
            && (self.farthest(pull, parting) - parting).abs() <= tol
    }

    /// True when the two mold halves alone form the thread: external, axis in the parting plane.
    pub fn formed_by_halves(&self, rules: &Rules, pull: V, parting: f64) -> Result<bool, String> {
        let tol = rules.limit(RULE, "parting_tol_mm")?;
        Ok(!self.internal && self.in_parting_plane(pull, parting, tol))
    }

    /// The flat faces square to the axis that the thread's faces run into.
    fn runs_into(&self, brep: &Brep) -> Vec<usize> {
        let mut out: Vec<usize> = brep
            .edges
            .iter()
            .filter_map(|e| match e.faces.as_slice() {
                [a, b] => match (self.faces.contains(a), self.faces.contains(b)) {
                    (true, false) => Some(*b),
                    (false, true) => Some(*a),
                    _ => None,
                },
                _ => None,
            })
            .filter(|f| {
                brep.faces
                    .get(*f)
                    .is_some_and(|f| f.kind == "plane" && dot(f.normal, self.axis).abs() > SQUARE)
            })
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }
}

/// Refuses a mold of `mold make` for a thread that the two halves alone cannot form.
pub fn refuse_make(brep: &Brep, marks: &[Thread], pull: V, parting: f64) -> Result<(), String> {
    let rules = crate::rules::rules()?;
    for t in find(brep, marks)? {
        if !t.formed_by_halves(&rules, pull, parting)? {
            return Err(text("thread.no_make").into());
        }
    }
    Ok(())
}

/// MOLD-THREAD for each fault of each thread.
pub fn check(
    rules: &Rules,
    brep: &Brep,
    threads: &[Found],
    pull: V,
    parting: f64,
) -> Result<Vec<Hit>, String> {
    let least = rules.limit(RULE, "min_pitch_mm")?;
    let mut out = Vec::new();
    for t in threads {
        let faces = face_list(&t.faces);
        let detail = faces_near(&t.faces, t.middle());
        let mut add = |severity, what: String, measure, extra: String, first_fix| {
            out.push(hit(
                rules,
                HitSpec {
                    rule: RULE,
                    severity: Some(severity),
                    what,
                    detail: detail.clone(),
                    measure,
                    extra,
                    first_fix,
                    faces: t.faces.clone(),
                    at: t.middle(),
                },
            ));
        };
        if t.internal {
            add(
                Severity::Costly,
                tr!("thread.internal.what", faces = faces),
                None,
                String::new(),
                Some(sure(
                    tr!("thread.internal.fix"),
                    tr!("thread.internal.cost"),
                )),
            );
        } else if !t.formed_by_halves(rules, pull, parting)? {
            let height = t.farthest(pull, parting);
            let how = if dot(t.axis, pull).abs() < IN_PLANE {
                tr!(
                    "thread.slides.height.why",
                    height = f2(height),
                    parting = f2(parting)
                )
            } else {
                tr!("thread.slides.across.why", pull = label(pull))
            };
            add(
                Severity::Costly,
                tr!("thread.slides.what", faces = faces),
                None,
                how,
                Some(sure(tr!("thread.slides.fix"), tr!("thread.slides.cost"))),
            );
        }
        if t.pitch < least - 1e-9 {
            add(
                Severity::Costly,
                tr!("thread.pitch.what", faces = faces, pitch = t.pitch),
                Some((
                    tr!("thread.pitch.measure", pitch = t.pitch),
                    tr!("thread.pitch.limit", min = least),
                )),
                String::new(),
                Some(sure(tr!("thread.pitch.fix"), tr!("thread.pitch.cost"))),
            );
        }
        let ends = t.runs_into(brep);
        if !ends.is_empty() {
            add(
                Severity::Note,
                tr!("thread.stop.what", faces = faces, ends = face_list(&ends)),
                None,
                tr!("thread.stop.why"),
                Some(sure(tr!("thread.stop.fix"), tr!("thread.stop.cost"))),
            );
        }
    }
    Ok(out)
}
