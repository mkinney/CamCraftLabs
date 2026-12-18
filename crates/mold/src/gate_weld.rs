//! The words of the gate choice of `mold make` (CamCraftLabs#578) and its weld-line risk: holes
//! in the part's section at mid-wall, and where the melt that splits round each meets again
//! behind it (straight flow paths from the gate; an estimate, not a fill simulation). Both go
//! into the plan and, as MOLD-GATE notes, into the findings that the panel lists.
//! Provenance: our own code; weld lines behind holes after Jones (The Mould Design Guide,
//! pp. 355-364) and Menges (How to Make Injection Molds, 3rd ed., 5.9 pp. 164-167), in our words.

use crate::gate_place::{Candidate, GatePlace, Input, WeldLine};
use crate::mesh::Tri;
use crate::rules::Rules;
use findings::{Confidence, Finding, Severity, Suggestion};
use machinability::geom::V;

type P = [f64; 2];

/// The part's section at height `h`: one segment for each triangle that crosses it.
fn slice(tris: &[Tri], h: f64) -> Vec<[P; 2]> {
    // Off any vertex height, so that a triangle gives two crossings or none.
    let h = h + 1.3e-7;
    tris.iter()
        .filter_map(|t| {
            let mut pts = Vec::new();
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                if (a[2] - h) * (b[2] - h) < 0.0 {
                    let s = (h - a[2]) / (b[2] - a[2]);
                    pts.push([a[0] + s * (b[0] - a[0]), a[1] + s * (b[1] - a[1])]);
                }
            }
            match pts.as_slice() {
                [a, b] => Some([*a, *b]),
                _ => None,
            }
        })
        .collect()
}

/// How many segments the ray from `q` along axis `k` (sign `s`) crosses.
fn crosses(segs: &[[P; 2]], q: P, k: usize, s: f64) -> usize {
    let j = 1 - k;
    segs.iter()
        .filter(|[a, b]| (a[j] > q[j]) != (b[j] > q[j]))
        .filter(|[a, b]| {
            let x = a[k] + (q[j] - a[j]) * (b[k] - a[k]) / (b[j] - a[j]);
            s * (x - q[k]) > 0.0
        })
        .count()
}

fn inside(segs: &[[P; 2]], q: P) -> bool {
    crosses(segs, q, 0, 1.0) % 2 == 1
}

/// The weld lines of a gate at `gate`: each hole of the section at height `h` (a run of grid
/// points off the part with part on all four sides), and the line from the hole's far edge, away
/// from the gate, to where it leaves the part.
pub fn weld_lines(tris: &[Tri], h: f64, gate: V, wall: f64) -> Vec<WeldLine> {
    let segs = slice(tris, h);
    if segs.is_empty() || !(wall.is_finite() && wall > 0.0) {
        return Vec::new();
    }
    let pts = segs.iter().flatten();
    let lo = pts
        .clone()
        .fold([f64::MAX; 2], |m, p| [m[0].min(p[0]), m[1].min(p[1])]);
    let hi = pts.fold([f64::MIN; 2], |m, p| [m[0].max(p[0]), m[1].max(p[1])]);
    let step = ((hi[0] - lo[0]).min(hi[1] - lo[1]) / 40.0).clamp(0.25, 2.0);
    let n = [0, 1].map(|k| ((hi[k] - lo[k]) / step).clamp(0.0, 2000.0) as usize + 1);
    let at = |i: usize, j: usize| {
        [
            lo[0] + (i as f64 + 0.371) * step,
            lo[1] + (j as f64 + 0.613) * step,
        ]
    };
    let mut hole = vec![false; n[0] * n[1]];
    for i in 0..n[0] {
        for j in 0..n[1] {
            let q = at(i, j);
            hole[i * n[1] + j] = !inside(&segs, q)
                && [(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0)]
                    .iter()
                    .all(|(k, s)| crosses(&segs, q, *k, *s) > 0);
        }
    }
    let mut out = Vec::new();
    let mut seen = vec![false; hole.len()];
    for start in 0..hole.len() {
        if !hole[start] || seen[start] {
            continue;
        }
        // One hole: the grid points joined to `start`.
        let (mut stack, mut cells) = (vec![start], Vec::new());
        seen[start] = true;
        while let Some(c) = stack.pop() {
            cells.push(at(c / n[1], c % n[1]));
            let (i, j) = (c / n[1], c % n[1]);
            let near = [
                (i > 0).then(|| c - n[1]),
                (i + 1 < n[0]).then(|| c + n[1]),
                (j > 0).then(|| c - 1),
                (j + 1 < n[1]).then(|| c + 1),
            ];
            for x in near.into_iter().flatten() {
                if hole[x] && !seen[x] {
                    seen[x] = true;
                    stack.push(x);
                }
            }
        }
        let m = cells.len() as f64;
        let c = cells
            .iter()
            .fold([0.0; 2], |s, p| [s[0] + p[0] / m, s[1] + p[1] / m]);
        let r = cells
            .iter()
            .map(|p| (p[0] - c[0]).hypot(p[1] - c[1]))
            .fold(0.0, f64::max)
            + step / 2.0;
        let d = [c[0] - gate[0], c[1] - gate[1]];
        let dl = d[0].hypot(d[1]);
        if dl < 1e-9 {
            continue;
        }
        let u = [d[0] / dl, d[1] / dl];
        let along = |t: f64| [c[0] + u[0] * t, c[1] + u[1] * t];
        let reach = (hi[0] - lo[0]).hypot(hi[1] - lo[1]);
        let mut t = r;
        while t < reach && !inside(&segs, along(t)) {
            t += step / 2.0;
        }
        if t >= reach {
            continue;
        }
        let from = along(t);
        while t + step / 2.0 < reach && inside(&segs, along(t + step / 2.0)) {
            t += step / 2.0;
        }
        out.push(WeldLine {
            hole: c,
            hole_mm: 2.0 * r,
            from,
            to: along(t),
        });
    }
    out
}

/// Why the gate is where it is, in one line.
pub fn reason(
    i: &Input,
    c: &Candidate,
    all: &[Candidate],
    by_user: bool,
    long: Option<bool>,
) -> String {
    let face = c.face.map_or(String::new(), |f| format!(" (F{f})"));
    let head = format!(
        "edge gate at the {} side{face}, at ({:.2}, {:.2}) on the parting line",
        c.side.label(),
        c.at[0],
        c.at[1]
    );
    let open: Vec<&Candidate> = all.iter().filter(|x| !x.cosmetic).collect();
    let tmax = open.iter().map(|x| x.thickness_mm).fold(0.0, f64::max);
    let tmin = open.iter().map(|x| x.thickness_mm).fold(f64::MAX, f64::min);
    let mut why = Vec::new();
    if by_user {
        why.push(format!(
            "placed where the user asked (--gate-at); wall {:.2} mm there, the thickest candidate has {tmax:.2} mm",
            c.thickness_mm
        ));
    } else if c.thickness_mm < tmax - (0.05 * tmax).max(0.01) {
        why.push(format!(
            "wall {:.2} mm: the thicker candidates (up to {tmax:.2} mm) have a flow path above the material's ratio",
            c.thickness_mm
        ));
    } else if tmax - tmin > (0.05 * tmax).max(0.01) {
        why.push(format!(
            "into the thickest wall at the parting line, {:.2} mm (the thinnest candidate has {tmin:.2} mm)",
            c.thickness_mm
        ));
    } else {
        why.push(format!(
            "every candidate has about the same wall at the parting line, {:.2} mm",
            c.thickness_mm
        ));
    }
    if !by_user && long.is_some_and(|x| x == c.side.along_x()) {
        why.push("at an end of the part's long axis, so the melt fills one way along it".into());
    }
    let flow = format!(
        "longest flow path {:.1} mm, {:.0}:1 on the {:.2} mm wall",
        c.flow_mm, c.flow_ratio, i.wall
    );
    why.push(match i.flow_limit {
        Some(l) if c.flow_ratio > l => {
            format!("{flow}, above the material's {l}:1 (see MOLD-FLOW)")
        }
        Some(l) => format!("{flow}, within the material's {l}:1"),
        None => format!("{flow}; no source gives the material's flow ratio"),
    });
    let skipped = all.iter().filter(|x| x.cosmetic).count();
    if c.cosmetic {
        why.push("its face is marked cosmetic, so the gate mark stays on it".into());
    } else if skipped > 0 {
        why.push(format!(
            "{skipped} candidate(s) on faces marked cosmetic left out"
        ));
    }
    format!("{head}: {}", why.join("; "))
}

/// The plan's gate as findings: the choice (a note) and one note for each weld-line risk.
pub fn findings(rules: &Rules, g: &GatePlace) -> Result<Vec<Finding>, String> {
    let rule = rules
        .rules
        .get("MOLD-GATE")
        .ok_or("mold make: rules.json has no MOLD-GATE")?;
    let c = &g.chosen;
    let mut f = crate::fit::sourced(
        rules,
        "MOLD-GATE",
        rule,
        Severity::Note,
        format!("Gate: {}", g.reason),
        &[],
        false,
    );
    f.location.detail = Some(format!(
        "{} side, ({:.2}, {:.2}, {:.2}) mm",
        c.side.label(),
        c.at[0],
        c.at[1],
        c.at[2]
    ));
    f.why.measured = Some(format!(
        "wall {:.2} mm; flow {:.0}:1",
        c.thickness_mm, c.flow_ratio
    ));
    f.why.limit = g.flow_limit.map(|l| format!("{l}:1"));
    let mut out = vec![f];
    for w in &g.weld_lines {
        let mut f = crate::fit::sourced(
            rules,
            "MOLD-GATE",
            rule,
            Severity::Note,
            format!(
                "Weld-line risk: the melt splits round the hole at ({:.1}, {:.1}), about {:.1} mm across, and meets again behind it from ({:.1}, {:.1}) to ({:.1}, {:.1}); an estimate from straight flow paths, not a fill simulation",
                w.hole[0], w.hole[1], w.hole_mm, w.from[0], w.from[1], w.to[0], w.to[1]
            ),
            &[],
            false,
        );
        f.why.text = "Where two flow fronts meet they bond less well than the melt elsewhere and can leave a visible line; each split of the flow adds one (Jones, The Mould Design Guide, pp. 355-364).".into();
        f.location.detail = Some(format!(
            "behind the hole at ({:.1}, {:.1}) mm",
            w.hole[0], w.hole[1]
        ));
        f.suggestions = vec![Suggestion {
            fix: "Move the gate (mold make --gate-at) so that the line falls away from a load-bearing, hinge or cosmetic area.".into(),
            trade_off: "The gate mark and the flow path move.".into(),
            confidence: Confidence::Unsure,
        }];
        out.push(f);
    }
    Ok(out)
}
