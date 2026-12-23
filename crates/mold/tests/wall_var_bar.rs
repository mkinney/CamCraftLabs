//! Provenance: our own regression for CamCraftLabs#1099, item 2: the width of a bar a little wider
//! than it is thick is a length through the bar, not a main wall of it.
#[path = "support/plate.rs"]
mod support;
use machinability::brep::{Brep, Face};
use machinability::geom::{V, cross, len, sub};
use support::{measured, plate};

/// A small fixed random sequence (xorshift), so that each run has the same bars.
struct Seq(u64);

impl Seq {
    fn next(&mut self, lo: f64, hi: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        lo + (hi - lo) * (self.0 % 1_000_000) as f64 / 1e6
    }
}

/// `count` stepped bars, each 1.0 to 1.2 times as wide as its end is thick, with the thickness of
/// their two halves; the step is `lo` to `hi` of the thinner half.
fn bars(count: usize, lo: f64, hi: f64) -> Vec<(Brep, f64, f64)> {
    let mut q = Seq(0x9E37_79B9_7F4A_7C15);
    (0..count)
        .map(|_| {
            let thin = q.next(1.5, 4.0);
            let thick = thin * (1.0 + q.next(lo, hi));
            let (long, end) = (q.next(2.0, 6.0) * thin, q.next(1.0, 4.0) * thin);
            let width = thick * q.next(1.0, 1.2);
            let top = [
                [0.0, thin],
                [long, thin],
                [long, thick],
                [long + end, thick],
            ];
            (plate(&top, (0.0, width)), thin, thick)
        })
        .collect()
}

/// `part` turned about Z.
fn turned(mut part: Brep, degrees: f64) -> Brep {
    let (s, c) = f64::to_radians(degrees).sin_cos();
    for f in &mut part.faces {
        for v in &mut f.vertices {
            *v = [c * v[0] - s * v[1], s * v[0] + c * v[1], v[2]];
        }
    }
    part
}

/// A post through rectangles (z, half of the width along X, half of the width along Y): upright,
/// so that its sides have draft for the pull Z, or lying along X.
fn post(rings: &[(f64, f64, f64)], lying: bool) -> Brep {
    let at = |v: V| if lying { [v[2], v[1], -v[0]] } else { v };
    let ring =
        |&(z, x, y): &(f64, f64, f64)| [[-x, -y, z], [x, -y, z], [x, y, z], [-x, y, z]].map(at);
    let (foot, top) = (ring(&rings[0]), ring(&rings[rings.len() - 1]));
    let mut quads = vec![[foot[3], foot[2], foot[1], foot[0]], top];
    for w in rings.windows(2) {
        let (p, q) = (ring(&w[0]), ring(&w[1]));
        quads.extend((0..4).map(|k| [p[k], p[(k + 1) % 4], q[(k + 1) % 4], q[k]]));
    }
    let face = |(id, q): (usize, &[V; 4])| Face {
        id,
        kind: "plane".into(),
        area: len(cross(sub(q[2], q[0]), sub(q[3], q[1]))) / 2.0,
        normal: [0.0, 0.0, 1.0],
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        tolerance: 0.0,
        vertices: q.to_vec(),
        triangles: vec![[0, 1, 2], [0, 2, 3]],
    };
    Brep {
        volume: 1.0,
        faces: quads.iter().enumerate().map(face).collect(),
        edges: Vec::new(),
    }
}

/// The part of the issue: 2.5 and 2.7 mm thick, 2.88 mm wide.
#[test]
fn the_width_of_an_even_bar_is_no_wall() {
    let top = [[0.0, 2.5], [7.0, 2.5], [7.0, 2.7], [9.7, 2.7]];
    for spacing in [2.0, 1.0, 0.5, 0.25] {
        for degrees in [0.0, 30.0] {
            let found = measured(&turned(plate(&top, (0.0, 2.88)), degrees), "pp", spacing);
            assert!(found.is_empty(), "{spacing} mm, {degrees}: {found:?}");
        }
    }
}

/// The thick end of a tapered bar is 4.3 mm thick and 4.5 mm wide: the finding stays, with the
/// thickness of the end and not its width.
#[test]
fn a_bar_that_varies_keeps_its_finding_with_the_right_range() {
    let top = [[0.0, 3.5], [6.0, 3.5], [8.16, 4.3], [10.21, 4.3]];
    for spacing in [2.0, 1.0, 0.5, 0.25] {
        for degrees in [0.0, 30.0] {
            let found = measured(&turned(plate(&top, (0.0, 4.5)), degrees), "pp", spacing);
            assert!(
                found.len() == 1 && found[0].contains("(3.50 to 4.30 mm"),
                "{spacing} mm, {degrees}: {found:?}"
            );
        }
    }
}

fn no_finding(spacing: f64) {
    for (k, (part, thin, thick)) in bars(60, 0.0, 0.1).iter().enumerate() {
        let found = measured(part, "pp", spacing);
        assert!(
            found.is_empty(),
            "bar {k}, {thin:.2} to {thick:.2} mm at {spacing} mm: {found:?}"
        );
    }
}

#[test]
fn random_even_bars_give_no_finding_at_2_mm() {
    no_finding(2.0);
}

#[test]
fn random_even_bars_give_no_finding_at_1_mm() {
    no_finding(1.0);
}

#[test]
fn random_even_bars_give_no_finding_at_half_a_mm() {
    no_finding(0.5);
}

/// A real step keeps its finding, from the one thickness of the bar to the other, also where the
/// bar is wider than its end is thick.
#[test]
fn random_stepped_bars_keep_their_finding() {
    let parts = bars(40, 0.2, 0.5);
    let right = parts.iter().filter(|(part, thin, thick)| {
        let found = measured(part, "pp", 0.5);
        found.len() == 1 && found[0].contains(&format!("({thin:.2} to {thick:.2} mm"))
    });
    // An end shorter than it is thick gives its length: a few of these bars have one.
    let right = right.count();
    assert!(right >= 36, "{right} of {} bars", parts.len());
}

/// A square post has no width: with draft (6 degrees below the step, 2.3 above) each pair of its
/// sides measured a little thinner than the other, and the thick end was gone (review of
/// CamCraftLabs#1115).
#[test]
fn a_square_post_with_draft_keeps_its_finding() {
    let half = [
        (0.0, 1.8239),
        (3.8433, 1.4200),
        (3.8433, 1.2912),
        (14.4381, 0.8608),
    ];
    let part = post(&half.map(|(z, h)| (z, h, h)), false);
    let found = measured(&part, "pp", 1.0);
    assert!(
        found.len() == 1 && found[0].contains("(1.98 to 3.49 mm"),
        "{found:?}"
    );
}

/// Square posts from 2 to 3.9 mm with a step of a third and 3 degrees of draft.
#[test]
fn square_posts_with_draft_keep_their_finding() {
    let lean = f64::to_radians(3.0).tan();
    for k in 0..20 {
        let thin = 1.0 + 0.05 * f64::from(k);
        let thick = 4.0 / 3.0 * thin;
        let (end, long) = (4.0 * thin, 7.0 * thin);
        let half = [
            (0.0, thick + lean * end),
            (end, thick),
            (end, thin),
            (end + long, thin - lean * long),
        ];
        let part = post(&half.map(|(z, h)| (z, h, h)), false);
        for spacing in [1.0, 0.5] {
            let found = measured(&part, "pp", spacing);
            assert!(found.len() == 1, "{thin:.2} at {spacing} mm: {found:?}");
        }
    }
}

/// The thin half of the first bar (3.47 to 3.61 mm) is lower than the nominal wall, so its height is
/// that of a rim and only its width spoke for it: without a word for the bar there, the real step
/// lost its finding. In the second the width is in one region with the wall of the other half.
#[test]
fn a_bar_known_only_by_its_width_counts_with_its_thickness() {
    let first = [
        (0.0, 2.4902, 2.5560),
        (6.3511, 2.4348, 2.5006),
        (6.3511, 1.8037, 1.8695),
        (14.2398, 1.7349, 1.8006),
    ];
    let second = [
        (0.0, 2.1484, 2.4957),
        (8.6041, 1.9982, 2.3455),
        (8.6041, 1.5818, 1.9291),
        (21.6985, 1.3532, 1.7005),
    ];
    for (rings, spacing, range) in [
        (first, 0.5, "(3.49 to 4.96 mm"),
        (second, 2.0, "(2.83 to 4.25 mm"),
    ] {
        let found = measured(&post(&rings, true), "pp", spacing);
        assert!(found.len() == 1 && found[0].contains(range), "{found:?}");
    }
}

/// At 2 mm no region speaks for the thin half of this bar, and only the width of the thick half
/// told of the step: the finding stays, with the thickness of both halves (review of
/// CamCraftLabs#1115).
#[test]
fn a_real_step_keeps_its_finding_at_2_mm() {
    let rings = [
        (0.0, 2.3867, 2.6780),
        (11.5013, 2.1905, 2.4818),
        (11.5013, 1.6695, 1.9608),
        (18.5622, 1.5491, 1.8404),
    ];
    for spacing in [2.0, 1.0, 0.5] {
        let found = measured(&post(&rings, true), "pp", spacing);
        assert!(found.len() == 1, "{spacing} mm: {found:?}");
        assert!(
            spacing < 2.0 || found[0].contains("(3.11 to 4.74 mm"),
            "{found:?}"
        );
    }
}
