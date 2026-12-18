//! MOLD-THREAD (CamCraftLabs#644): the mold actions of a molded thread that the user marks by
//! the face of its cylinder and its pitch. An external thread whose axis lies in the parting
//! plane is formed by the two halves; any other external thread needs slides, an internal one an
//! unscrewing or collapsible core; a fine pitch is hard to mold; a thread that runs into a flat
//! face has no plain stop. A marked thread is not reported again as an undercut or as a face
//! without draft. Helices are not detected.
//! Sources (in data/mold/rules.json): LANXESS, Part and Mold Design Guide, p. 35; Malloy,
//! Plastic Part Design for Injection Molding, pp. 102 and 105. Our own geometry.

use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::rules::Rules;
use crate::settings::label;
use crate::topo::adjacency;
use findings::{Confidence, Severity, Suggestion};
use machinability::brep::{Brep, Face};
use machinability::geom::{V, dot, len, scale, sub, unit};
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
            let bad = || format!("thread '{t}': give the faces and the pitch in mm, as F3:1.5");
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
    /// Every face of the thread's cylinder, with the marked ones.
    pub faces: Vec<usize>,
    pitch: f64,
    /// A unit vector along the axis, and a point on it.
    axis: V,
    origin: V,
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

fn coaxial(a: &Cylinder, b: &Cylinder) -> bool {
    let d = sub(b.origin, a.origin);
    let off = sub(d, scale(a.axis, dot(d, a.axis)));
    dot(a.axis, b.axis).abs() > SQUARE && len(off) < SAME_MM
}

/// The threads of `marks` on the part. A marked cylinder face brings the rest of its cylinder
/// with it (a reader may cut one cylinder into halves).
pub fn find(brep: &Brep, marks: &[Thread]) -> Result<Vec<Found>, String> {
    let adj = adjacency(brep);
    let mut taken: Vec<usize> = Vec::new();
    let mut out = Vec::new();
    for t in marks {
        let name = face_list(&t.faces);
        if !(t.pitch.is_finite() && t.pitch > 0.0) {
            return Err(format!("thread {name}: the pitch must be above 0 mm"));
        }
        if let Some(f) = t.faces.iter().find(|f| **f >= brep.faces.len()) {
            return Err(format!("thread {name}: the part has no face F{f}"));
        }
        let first = t
            .faces
            .iter()
            .filter_map(|f| cylinder(&brep.faces[*f]))
            .next()
            .ok_or(format!(
                "thread {name}: mark the face of the thread's cylinder (no marked face is one)"
            ))?;
        let mut faces = t.faces.clone();
        let mut i = 0;
        while i < faces.len() {
            let here = faces[i];
            if let Some(c) = cylinder(&brep.faces[here]) {
                if !coaxial(&first, &c) {
                    return Err(format!(
                        "thread {name}: the faces have different axes; give each thread its own mark"
                    ));
                }
                for n in adj.get(here).into_iter().flatten() {
                    let same = cylinder(&brep.faces[*n]).is_some_and(|d| {
                        coaxial(&c, &d)
                            && (c.radius - d.radius).abs() < SAME_MM
                            && c.concave == d.concave
                    });
                    if same && !faces.contains(n) {
                        faces.push(*n);
                    }
                }
            }
            i += 1;
        }
        faces.sort_unstable();
        faces.dedup();
        if faces.iter().any(|f| taken.contains(f)) {
            return Err(format!("thread {name}: a face is in two threads"));
        }
        taken.extend(&faces);
        out.push(Found {
            faces,
            pitch: t.pitch,
            axis: first.axis,
            origin: first.origin,
            internal: first.concave,
        });
    }
    Ok(out)
}

impl Found {
    fn in_parting_plane(&self, pull: V, parting: f64, tol: f64) -> bool {
        dot(self.axis, pull).abs() < IN_PLANE && (dot(self.origin, pull) - parting).abs() <= tol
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
            return Err("mold make draws no slide or unscrewing core: a mold for a thread that needs one (MOLD-THREAD) is not planned".into());
        }
    }
    Ok(())
}

fn fix(text: &str, trade_off: &str) -> Option<Suggestion> {
    Some(Suggestion {
        fix: text.into(),
        trade_off: trade_off.into(),
        confidence: Confidence::Sure,
    })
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
        let detail = format!("faces {faces} near {}", p3(t.origin));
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
                    at: t.origin,
                },
            ));
        };
        if t.internal {
            add(
                Severity::Costly,
                format!("internal thread at faces {faces} needs an unscrewing or collapsible core"),
                None,
                String::new(),
                fix(
                    "Consider a thread-forming screw into a plain boss instead of a molded thread.",
                    "The mating part must be that screw.",
                ),
            );
        } else if !t.formed_by_halves(rules, pull, parting)? {
            let height = dot(t.origin, pull);
            let how = if dot(t.axis, pull).abs() < IN_PLANE {
                format!(
                    "its axis is at height {height:.2} mm, the parting plane at {parting:.2} mm"
                )
            } else {
                format!("its axis does not lie across the pull {}", label(pull))
            };
            add(
                Severity::Costly,
                format!(
                    "external thread at faces {faces} is off the parting line and needs slides"
                ),
                None,
                format!("Here {how}."),
                fix(
                    "Move the thread to the parting line: put its axis in the parting plane.",
                    "The parting line mark runs along the thread.",
                ),
            );
        }
        if t.pitch < least - 1e-9 {
            add(
                Severity::Costly,
                format!("thread at faces {faces} has a pitch of {} mm", t.pitch),
                Some((
                    format!("pitch {} mm", t.pitch),
                    format!("at least {least} mm (32 threads per inch)"),
                )),
                String::new(),
                fix(
                    "Use a coarser thread with rounded crests and roots, or an Acme or buttress form.",
                    "The mating thread changes too.",
                ),
            );
        }
        let ends = t.runs_into(brep);
        if !ends.is_empty() {
            add(
                Severity::Note,
                format!(
                    "thread at faces {faces} runs into flat faces {} with no plain stop",
                    face_list(&ends)
                ),
                None,
                "A marked cylinder is taken as threaded over its whole length.".into(),
                fix(
                    "Stop the thread short of the end: leave a plain length of cylinder, and mark the threaded length only.",
                    "The thread engages over a shorter length.",
                ),
            );
        }
    }
    Ok(out)
}
