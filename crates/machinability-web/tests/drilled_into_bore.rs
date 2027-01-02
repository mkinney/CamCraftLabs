//! The wall of a drill from the top into a cross bore is not an undercut, whatever angle the bore's
//! seam is at (CamCraftLabs#1650): a block 40 x 40 x 30, a D12 bore along Y through (20, 20, 20)
//! with its seam at each 45 degrees away from the drill, and an upright D5 hole from the top into
//! the bore. The part is written as STEP text and goes through the plugin's own reader and the
//! machinability check. At 90 degrees the seam runs through the opening itself; a file then writes
//! the bore as one loop (tests/opening_seams.rs covers that at the mesh level), not as a face with
//! a hole, so this test leaves it out. Provenance: our own tests on our own part.

#[allow(dead_code)]
mod stepgen;

use machinability::brep::Brep;
use machinability::{Settings, analyze};
use machinability_web::step;
use stepgen::{P, Step, X, Y, Z};

/// The bore: D12 along Y through the block.
const R: f64 = 6.0;
/// The drill: D5 about Z from the top into the bore.
const DR: f64 = 2.5;
/// The curves of the mouth, as in `holepart`.
const PIECES: usize = 24;

/// One side of the block: its plane, its outer loop, and the ring of the bore in it, if any.
type Side = (P, P, Vec<(usize, bool)>, Option<(usize, bool)>);

fn turned(l: &[(usize, bool)]) -> Vec<(usize, bool)> {
    l.iter().rev().map(|e| (e.0, !e.1)).collect()
}

/// The part with the seam of the bore at `seam` degrees from +x in the x-z plane.
fn part(seam: f64) -> String {
    let mut s = Step::new();
    let t = seam.to_radians();
    let dir = [t.cos(), 0.0, t.sin()];
    // The block, its corners counter-clockwise from below.
    let mut corner = |z: f64| {
        [
            [0.0, 0.0, z],
            [40.0, 0.0, z],
            [40.0, 40.0, z],
            [0.0, 40.0, z],
        ]
        .map(|p| s.vertex(p))
    };
    let (lo, hi) = (corner(0.0), corner(30.0));
    let eb: Vec<usize> = (0..4).map(|i| s.line(lo[i], lo[(i + 1) % 4])).collect();
    let et: Vec<usize> = (0..4).map(|i| s.line(hi[i], hi[(i + 1) % 4])).collect();
    let ev: Vec<usize> = (0..4).map(|i| s.line(lo[i], hi[i])).collect();
    // The bore: a ring at each end on the seam, and the seam between them.
    let seam_at = |y: f64| [20.0 + R * t.cos(), y, 20.0 + R * t.sin()];
    let (v0, v1) = (s.vertex(seam_at(0.0)), s.vertex(seam_at(40.0)));
    let (c0, c1) = (
        s.arc(v0, v0, [20.0, 0.0, 20.0], Y, dir, R),
        s.arc(v1, v1, [20.0, 40.0, 20.0], Y, dir, R),
    );
    let bseam = s.line(v0, v1);
    // The mouth: where the drill comes out in the bore, the upper intersection of the two
    // cylinders, as a chain of cubic curves with the exact points and tangents.
    let at = |a: f64| {
        let x = DR * a.cos();
        [20.0 + x, 20.0 + DR * a.sin(), 20.0 + (R * R - x * x).sqrt()]
    };
    let along = |a: f64| {
        let (sin, cos) = a.sin_cos();
        [
            -DR * sin,
            DR * cos,
            DR * DR * sin * cos / (R * R - DR * DR * cos * cos).sqrt(),
        ]
    };
    let step = std::f64::consts::TAU / PIECES as f64;
    let mv: Vec<(usize, P)> = (0..PIECES).map(|i| s.vertex(at(i as f64 * step))).collect();
    let mouth: Vec<(usize, bool)> = (0..PIECES)
        .map(|i| {
            let (a, b) = (mv[i], mv[(i + 1) % PIECES]);
            let (da, db) = (along(i as f64 * step), along((i + 1) as f64 * step));
            let p = [0, 1, 2].map(|k| a.1[k] + da[k] * step / 3.0);
            let q = [0, 1, 2].map(|k| b.1[k] - db[k] * step / 3.0);
            (s.bspline_edge(a, b, 3, &[a.1, p, q, b.1]), true)
        })
        .collect();
    // The drill: its ring at the top, and its seam down to the mouth.
    let dv = s.vertex([20.0 + DR, 20.0, 30.0]);
    let c2 = s.arc(dv, dv, [20.0, 20.0, 30.0], Z, X, DR);
    let dseam = s.line(mv[0], dv);
    let mut faces = Vec::new();
    // The bore wall, with the mouth as its hole.
    let round = [(bseam, true), (c1, true), (bseam, false), (c0, false)];
    let bore_wall = s.cylinder([20.0, 0.0, 20.0], Y, dir, R);
    faces.push(s.face_with_holes(bore_wall, false, &[&round, &mouth]));
    // The drill wall, from the mouth up to its ring at the top.
    let mut round = [(dseam, true), (c2, true), (dseam, false)].to_vec();
    round.extend(turned(&mouth));
    let drill_wall = s.cylinder([20.0, 20.0, 0.0], Z, X, DR);
    faces.push(s.face(drill_wall, false, &round));
    // The top, with the drill's ring as its hole; the bottom.
    let top = [(et[0], true), (et[1], true), (et[2], true), (et[3], true)];
    let top_face = s.plane([0.0, 0.0, 30.0], Z, X);
    faces.push(s.face_with_holes(top_face, true, &[&top, &[(c2, false)]]));
    let bottom: Vec<(usize, bool)> = eb.iter().rev().map(|e| (*e, false)).collect();
    let bottom_face = s.plane([0.0; 3], [0.0, 0.0, -1.0], X);
    faces.push(s.face(bottom_face, true, &bottom));
    // The four sides: y = 0 and y = 40 carry the bore's rings; x = 0 and x = 40 are plain.
    let sides: [Side; 4] = [
        (
            [0.0, 0.0, 0.0],
            [0.0, -1.0, 0.0],
            vec![(eb[0], true), (ev[1], true), (et[0], false), (ev[0], false)],
            Some((c0, true)),
        ),
        (
            [40.0, 0.0, 0.0],
            X,
            vec![(eb[1], true), (ev[2], true), (et[1], false), (ev[1], false)],
            None,
        ),
        (
            [40.0, 40.0, 0.0],
            Y,
            vec![(eb[2], true), (ev[3], true), (et[2], false), (ev[2], false)],
            Some((c1, false)),
        ),
        (
            [0.0, 40.0, 0.0],
            [-1.0, 0.0, 0.0],
            vec![(eb[3], true), (ev[0], true), (et[3], false), (ev[3], false)],
            None,
        ),
    ];
    for (o, normal, round, hole) in sides {
        let surface = s.plane(
            o,
            normal,
            if normal[1] != 0.0 { X } else { [0.0, 0.0, 1.0] },
        );
        match hole {
            Some(h) => faces.push(s.face_with_holes(surface, true, &[&round, &[h]])),
            None => faces.push(s.face(surface, true, &round)),
        }
    }
    s.text(&faces)
}

/// The id of the face whose axis is along `axis` (a cylinder of the part).
fn cylinder_face(b: &Brep, axis: P) -> usize {
    b.faces
        .iter()
        .find(|f| {
            f.axis.is_some_and(|a| {
                let d = (a[0] * axis[0] + a[1] * axis[1] + a[2] * axis[2]).abs();
                d > 0.99
            })
        })
        .map(|f| f.id)
        .unwrap_or_else(|| panic!("no cylinder about {axis:?}"))
}

#[test]
fn the_drilled_wall_is_free_at_every_seam() {
    for seam in [0.0, 45.0, 135.0, 180.0, 225.0, 270.0, 315.0] {
        let brep = step::read(&part(seam)).expect("the part reads");
        assert!(
            brep.volume > 0.0,
            "seam {seam} degrees: the volume is {}",
            brep.volume
        );
        let (drill, bore) = (cylinder_face(&brep, Z), cylinder_face(&brep, Y));
        let a = analyze("part", &brep, &Settings::default()).expect("the part is analysed");
        let said: Vec<String> = a
            .marks
            .iter()
            .filter(|m| m.rule_id == "MACH-UNDERCUT" && m.faces.contains(&drill))
            .map(|m| format!("face {} of the drill", m.faces[0]))
            .collect();
        assert!(
            said.is_empty(),
            "seam {seam} degrees: the drilled wall is called unreachable: {said:?}"
        );
        // The bore itself is out of reach from the top, and that is right: the check must still
        // say so, or the part above is not the one of the issue.
        assert!(
            a.marks
                .iter()
                .any(|m| m.rule_id == "MACH-UNDERCUT" && m.faces.contains(&bore)),
            "seam {seam} degrees: the bore is not called unreachable, the part is wrong"
        );
    }
}
