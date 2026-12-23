//! Provenance: our own regression for CamCraftLabs#1099, item 2: the width of a bar a little wider
//! than it is thick is a length through the bar, not a main wall of it.
#[path = "support/plate.rs"]
mod support;
use machinability::brep::Brep;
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
