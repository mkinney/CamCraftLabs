//! A sharp corner that a thin ledge closes (CamCraftLabs#1644, review of PR #1688): however thin the ledge is,
//! no wire goes through the corner, and nothing is promised for one that is closed at both ends. Each answer
//! was worked out by hand from how the part is built. Provenance: our own geometry.

#[path = "common/cells.rs"]
mod cells;
#[path = "common/shapes.rs"]
mod shapes;

use cells::{Box3, without};
use machinability::Settings;
use machinability::brep::Brep;
use machinability::outlook::{Kind, Outlook, Way};
use machinability::rotate::rate;
use machinability::settings::parse_directions;

/// The widths of the ledge, in mm: on both sides of the 0.05 mm at which the check once looked.
const LEDGES: [f64; 9] = [0.001, 0.005, 0.01, 0.03, 0.049, 0.05, 0.051, 0.1, 0.2];

/// A block of 90 x 70 x 40 mm without the boxes `cut`.
fn block(cut: &[Box3]) -> Brep {
    without([90.0, 70.0, 40.0], cut)
}

/// The box of 50 x 30 mm in the middle of the block, smaller by `less` on each side, from `z0` to `z1`.
fn opening(less: f64, z0: f64, z1: f64) -> Box3 {
    [
        [20.0 + less, 20.0 + less, z0],
        [70.0 - less, 50.0 - less, z1],
    ]
}

fn outlook(b: &Brep, directions: &str) -> Outlook {
    let s = Settings {
        directions: parse_directions(directions).expect("directions"),
        ..Settings::default()
    };
    let a = rate("part", b, &s).expect("rate");
    a.outlook.expect("a corner stops the part")
}

/// The block of the review: a pocket of 50 x 30 mm, 20 deep, and a smaller opening through its floor. The
/// pocket's own corners end on the ledge, so an electrode sinks into them; those of the opening go through.
#[test]
fn a_ledge_of_any_width_closes_the_corner_for_a_wire() {
    for ledge in LEDGES {
        let b = block(&[opening(0.0, 20.0, 40.0), opening(ledge, 0.0, 20.0)]);
        let o = outlook(&b, "top");
        let want = (Kind::Possible, &[Way::WireEdm, Way::SinkerEdm][..]);
        assert_eq!((o.kind, &o.ways[..]), want, "{ledge}");
    }
}

/// The same opening with no ledge: a wire cuts each corner.
#[test]
fn without_a_ledge_the_wire_goes_through() {
    let o = outlook(&block(&[opening(0.0, 0.0, 40.0)]), "top");
    assert_eq!((o.kind, &o.ways[..]), (Kind::Possible, &[Way::WireEdm][..]));
}

/// A wide room between two smaller openings: a ledge over its corners and one under them, so nothing gets in
/// along them, and the answer is "not known".
#[test]
fn a_corner_with_a_ledge_at_both_ends_is_not_known() {
    for ledge in LEDGES {
        let b = block(&[
            opening(ledge, 0.0, 10.0),
            opening(0.0, 10.0, 30.0),
            opening(ledge, 30.0, 40.0),
        ]);
        let o = outlook(&b, "top");
        assert_eq!(o.kind, Kind::NotKnown, "{ledge}: {o:?}");
    }
}

/// A rib that stands on the ledge in one corner only, far under the corner: it closes that corner too.
#[test]
fn a_bar_across_the_line_far_from_the_corner_closes_it() {
    for thin in LEDGES {
        // The opening goes through, but for a small post of `thin` x `thin` in one corner, 1 mm high, at the foot.
        let b = block(&[
            opening(0.0, 1.0, 40.0),
            [[20.0 + thin, 20.0, 0.0], [70.0, 50.0, 1.0]],
            [[20.0, 20.0 + thin, 0.0], [70.0, 50.0, 1.0]],
        ]);
        let o = outlook(&b, "top");
        assert!(o.ways.contains(&Way::SinkerEdm), "{thin}: {o:?}");
        assert!(o.ways.contains(&Way::WireEdm), "{thin}: {o:?}");
    }
}

/// A bar at the foot that leaves a slit of `gap` mm between it and one wall of the corner: it does not touch the
/// corner, but no wire has room beside it. The pocket's other corners go through.
#[test]
fn a_bar_just_beside_the_corner_closes_it_too() {
    for gap in [0.001, 0.01, 0.03] {
        // The bar is 1 mm wide, stands out of the left wall and is 5 mm long and 1 mm high.
        let b = block(&[
            opening(0.0, 1.0, 40.0),
            [[20.0, 20.0, 0.0], [70.0, 20.0 + gap, 1.0]],
            [[25.0, 20.0, 0.0], [70.0, 50.0, 1.0]],
            [[20.0, 21.0 + gap, 0.0], [70.0, 50.0, 1.0]],
        ]);
        let o = outlook(&b, "top");
        assert!(o.ways.contains(&Way::SinkerEdm), "{gap}: {o:?}");
    }
}
