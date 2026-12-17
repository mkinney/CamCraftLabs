//! The weld-line hint (MOLD-WELD, CamCraftLabs#571) of one group of meeting fronts of the fill
//! estimate: what it trails (a hole, a boss's core hole, two gates), its faces, how far it is
//! from the gate, the angle at which the fronts meet, and its grade (a meld line above the
//! rule's angle, will fail on a load face, costly on a show face). Provenance: our own code; the
//! rule and its sources are in data/mold/rules.json.

use crate::flow::{self, Fill, Meet};
use crate::hints::{Part, hint, nearest_sample};
use crate::hit::{Hit, face_list, p3};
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
            if in_boss {
                format!(
                    "in the boss round its D{:.2} core hole ({}): a screw can split it here",
                    2.0 * c.radius,
                    face_list(&c.faces)
                )
            } else {
                format!(
                    "behind the D{:.2} hole ({})",
                    2.0 * c.radius,
                    face_list(&c.faces)
                )
            }
        }
        None if line.iter().any(|m| m.gates) => {
            // The line is not by a hole, so a hole's wall reached by the group's far meetings
            // is not one of its faces: a click must not select it, and a load or show face
            // on it must not grade this line (CamCraftLabs#592 review).
            faces.retain(|x| !holes.iter().any(|c| c.faces.contains(x)));
            "where the fronts of two gates meet".into()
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
    let kind = if is_meld { "meld line" } else { "weld line" };
    let mut what = format!(
        "{kind} (estimate) {cause}, {from_gate:.1} mm of flow from the gate ({share:.0} % of the longest path), fronts meet at {:.0} deg",
        worst.angle
    );
    if !on_load.is_empty() {
        what.push_str(&format!(", on the load face {}", face_list(&on_load)));
    } else if !on_show.is_empty() {
        what.push_str(&format!(", on the show face {}", face_list(&on_show)));
    }
    let mut extra = format!(
        "This line is {share:.0} % of the longest flow path from the gate: the farther, the colder the melt and the weaker the line."
    );
    if p.material == "pp" {
        extra.push_str(&format!(
            " Unfilled PP keeps about {:.0} % of its strength at a weld line (typical, one table, not a design value).",
            100.0 * pp_share
        ));
    }
    Some(hint(
        rules,
        "MOLD-WELD",
        severity,
        what,
        format!("faces {} near {}", face_list(&faces), p3(point)),
        Some((
            format!("meeting angle {:.0} deg", worst.angle),
            format!("above {meld:.0} deg the fronts join as a meld line"),
        )),
        extra,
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
