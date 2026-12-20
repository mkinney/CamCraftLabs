//! The weld-line hint (MOLD-WELD, CamCraftLabs#571) of one group of meeting fronts of the fill
//! estimate: what it trails (a hole, a boss's core hole, two gates), its faces, how far it is
//! from the gate, the angle at which the fronts meet, and its grade (a meld line above the
//! rule's angle, will fail on a load face, costly on a show face). Provenance: our own code; the
//! rule and its sources are in data/mold/rules.json.

use crate::catalog::{f0, f1, f2, faces_near, sentences, t, tr};
use crate::flow::{self, Fill, Meet};
use crate::hints::{Part, hint, nearest_sample};
use crate::hit::{Hit, face_list};
use crate::rules::Rules;
use crate::settings::Settings;
use findings::Severity;
use machinability::cyl::CylGroup;
use machinability::geom::{V, cross, dot, len, sub};

/// The hint of one weld line.
#[allow(clippy::too_many_arguments)]
pub(crate) fn weld(
    rules: &Rules,
    p: &Part,
    s: &Settings,
    f: &Fill,
    line: &[Meet],
    holes: &[CylGroup],
    longest: f64,
    (meld, pp_share): (f64, f64),
) -> Option<Hit> {
    let worst = *line.iter().min_by(|a, b| a.angle.total_cmp(&b.angle))?;
    let at = flow::mid(f, &worst);
    let reach = 1.8 * f.grid.h;
    let mut faces: Vec<usize> = Vec::new();
    for m in line {
        for v in [m.a, m.b] {
            let c = f.grid.centre(v);
            for sm in &p.field.samples {
                if len(sub(sm.p, c)) <= reach && !faces.contains(&sm.face) {
                    faces.push(sm.face);
                }
            }
        }
    }
    faces.sort_unstable();
    let point = nearest_sample(p.field, at).map_or(at, |(i, _)| p.field.samples[i].p);
    let by_hole =
        |c: &CylGroup, m: &Meet| axis_gap(c, f.grid.centre(m.a)) <= c.radius + 2.0 * f.grid.h;
    // Where two gates' fronts meet, the line is named after the hole only when its worst
    // meeting is itself by the hole: a group of meetings can run from the gates' meeting up
    // to a hole far from it (CamCraftLabs#592 review).
    let near_hole = if worst.gates {
        holes.iter().find(|c| by_hole(c, &worst))
    } else {
        holes.iter().find(|c| line.iter().any(|m| by_hole(c, m)))
    };
    let cause = match near_hole {
        Some(c) => {
            let in_boss = p
                .bosses
                .iter()
                .any(|b| c.faces.iter().any(|x| b.hole_faces.contains(x)));
            let id = if in_boss {
                "hint.weld.by_boss"
            } else {
                "hint.weld.by_hole"
            };
            tr!(id, d = f2(2.0 * c.radius), faces = face_list(&c.faces))
        }
        None if line.iter().any(|m| m.gates) => {
            // The line is not by a hole, so a hole's wall reached by the group's far meetings
            // is not one of its faces: a click must not select it, and a load or show face
            // on it must not grade this line (CamCraftLabs#592 review).
            faces.retain(|x| !holes.iter().any(|c| c.faces.contains(x)));
            t("hint.weld.by_gates").into()
        }
        // A meeting with no hole and no second gate is left out: on the test parts such
        // meetings came from the steps of the voxel grid at the corners of a box, not from the
        // part (docs/decisions/571-mold-gate-weld-hints.md).
        None => return None,
    };
    let from_gate = f.length[worst.a];
    let share = 100.0 * from_gate / longest;
    let on_load: Vec<usize> = faces
        .iter()
        .copied()
        .filter(|x| s.load_faces.contains(x))
        .collect();
    let on_show: Vec<usize> = faces
        .iter()
        .copied()
        .filter(|x| s.cosmetic_faces.contains(x) || s.textured(*x))
        .collect();
    let is_meld = worst.angle > meld;
    let severity = if !on_load.is_empty() {
        Severity::WillFail
    } else if !is_meld || !on_show.is_empty() {
        Severity::Costly
    } else {
        Severity::Note
    };
    let id = if is_meld {
        "hint.weld.meld.what"
    } else {
        "hint.weld.what"
    };
    let angle = f0(worst.angle);
    let mut what = tr!(
        id,
        cause = cause,
        flow = f1(from_gate),
        percent = f0(share),
        angle = angle
    );
    if !on_load.is_empty() {
        what = tr!(
            "hint.weld.on_load",
            line = what,
            faces = face_list(&on_load)
        );
    } else if !on_show.is_empty() {
        what = tr!(
            "hint.weld.on_show",
            line = what,
            faces = face_list(&on_show)
        );
    }
    let mut extra = vec![tr!("hint.weld.why", percent = f0(share))];
    if p.material == "pp" {
        extra.push(tr!("hint.weld.pp", percent = f0(100.0 * pp_share)));
    }
    Some(hint(
        rules,
        "MOLD-WELD",
        severity,
        what,
        faces_near(&faces, point),
        Some((
            tr!("hint.weld.measure", angle = angle),
            tr!("hint.weld.limit", angle = f0(meld)),
        )),
        sentences(&extra),
        faces,
        point,
    ))
}

/// Distance of `q` from the axis line of a hole.
fn axis_gap(c: &CylGroup, q: V) -> f64 {
    let d = sub(q, c.centre);
    let along = dot(d, c.axis);
    let off = len(cross(d, c.axis));
    if along.abs() > c.depth / 2.0 + c.radius {
        return f64::MAX;
    }
    off
}
