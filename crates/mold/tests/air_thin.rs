//! The trapped air of thin ribs and slots, turned against the check's grid and poured on a slant
//! (CamCraftLabs#961), against the volume by hand.
//! Provenance: our own parts. The first case is the one of the review of the pull request #1109.

#[path = "support/cut_box.rs"]
mod cut_box;

use cut_box::{P, UP, cut_box};
use machinability::brep::Brep;
use mold::air::{Air, AirSettings, Pour, air};

/// A plate 200 x 80 x 3 mm with an end wall 20 mm high, the opening, and a rib across it.
fn ribbed(x: f64, thick: f64, high: f64) -> Brep {
    cut_box(
        [200.0, 80.0, 20.0],
        &[
            ([3.0, 0.0, 3.0], [x, 80.0, 20.0]),
            ([x, 0.0, 3.0 + high], [x + thick, 80.0, 20.0]),
            ([x + thick, 0.0, 3.0], [200.0, 80.0, 20.0]),
        ],
    )
}

fn spun(p: P, degrees: f64) -> P {
    let (s, c) = degrees.to_radians().sin_cos();
    [c * p[0] - s * p[1], s * p[0] + c * p[1], p[2]]
}

/// Turns the part and the direction of the filling together about Z, so that the air stays the
/// same.
fn check(mut b: Brep, fill_up: P, degrees: f64) -> Air {
    for p in b.faces.iter_mut().flat_map(|f| f.vertices.iter_mut()) {
        *p = spun(*p, degrees);
    }
    let s = AirSettings {
        silicone_up: UP,
        fill_up: Some(spun(fill_up, degrees)),
        ..AirSettings::default()
    };
    air(&mold::rules::rules().expect("rules"), &b, &s).expect("a closed part")
}

/// One pocket, as wide as `thick` to within one step of the grid. `area` is its size seen along
/// its width, in mm2.
fn one_pocket(p: &Pour, thick: f64, area: f64, name: &str) {
    assert_eq!(p.pockets.len(), 1, "{name}: {p:?}");
    let wide = p.pockets[0].volume_cm3 * 1000.0 / area;
    assert!((wide - thick).abs() < p.step_mm, "{name}: {wide} mm wide");
}

#[test]
fn a_rib_keeps_its_air_when_the_part_is_turned() {
    // The rib's top also joins a small step of the slanting plate at its foot.
    for degrees in [0.0, 45.0] {
        let a = check(ribbed(127.2, 2.5, 12.85), [-0.001, 0.028, 1.0], degrees);
        let area = 80.0 * (12.85 - 0.028 * 40.0);
        one_pocket(&a.fill, 2.5, area, &format!("{degrees}"));
    }
}

#[test]
fn a_rib_little_wider_than_the_grid_is_one_room_at_every_angle() {
    // Between 1 and 1.4 steps of the grid (1 mm here), the columns in the rib are neighbours only
    // across the corners of the grid.
    for thick in [1.15, 1.4, 1.9] {
        for degrees in [0.0, 10.0, 20.0, 30.0, 45.0, 70.0] {
            for (fill_up, high) in [(UP, 12.0), ([-0.01, 0.02, 1.0], 11.2)] {
                let a = check(ribbed(60.3, thick, 12.0), fill_up, degrees);
                let name = format!("{thick} mm, {degrees} degrees, {fill_up:?}");
                one_pocket(&a.fill, thick, 80.0 * high, &name);
            }
        }
    }
}

#[test]
fn a_rib_on_a_slope_that_is_drawn_into_the_part_keeps_its_air() {
    // Place, thickness and height of the rib, the angle, and the slope along X and Y. In the first
    // the column at the highest corner stands on the diagonal of the face below, and with these
    // digits round-off put it outside both triangles there. In the others the corner also joins a
    // small step of the plate.
    let ribs = [
        (
            51.4519900130108,
            1.6595257055480035,
            9.545679750386626,
            45.73944349307567,
            [-0.0480645100492984, 0.011539686117321257],
        ),
        (
            50.28103,
            2.15386,
            8.03515,
            64.62574,
            [-0.0165455, -0.0572115],
        ),
        (
            62.05812,
            2.76359,
            12.20686,
            65.34420,
            [-0.0055436, -0.0318991],
        ),
        (
            118.90636,
            1.79252,
            6.01301,
            26.45075,
            [-0.0094026, 0.0523544],
        ),
    ];
    for (x, thick, high, degrees, slope) in ribs {
        let mut b = ribbed(x, thick, high);
        for p in b.faces.iter_mut().flat_map(|f| f.vertices.iter_mut()) {
            p[2] += slope[0] * p[0] + slope[1] * p[1];
        }
        let a = check(b, UP, degrees);
        let area = 80.0 * (high - slope[1].abs() * 40.0 - slope[0].abs() * thick / 2.0);
        one_pocket(&a.fill, thick, area, &format!("rib at {x}"));
    }
}

#[test]
fn a_turned_slot_in_the_master_keeps_its_air() {
    // It opens downward: 60 x 12 mm, and as wide as the rib above.
    for thick in [1.15, 1.9] {
        for degrees in [0.0, 20.0, 45.0] {
            let slot = ([70.0, 40.0, 0.0], [130.0, 40.0 + thick, 12.0]);
            let a = check(cut_box([200.0, 80.0, 20.0], &[slot]), UP, degrees);
            let name = format!("{thick} mm, {degrees} degrees");
            one_pocket(&a.silicone, thick, 60.0 * 12.0, &name);
            assert!(a.fill.pockets.is_empty(), "{name}: {:?}", a.fill);
        }
    }
}

#[test]
fn a_thin_wall_across_the_corners_of_the_grid_still_parts_two_rooms() {
    // Two pockets that open downward, 0.2 mm apart, turned so that the wall runs from corner to
    // corner. One has a hole up through the part, so only the other keeps its air.
    let cuts = [
        ([60.0, 20.0, 0.0], [90.0, 60.0, 12.0]),
        ([90.2, 20.0, 0.0], [120.0, 60.0, 12.0]),
        ([70.0, 30.0, 0.0], [80.0, 40.0, 20.0]),
    ];
    for degrees in [0.0, 20.0, 45.0] {
        let a = check(cut_box([200.0, 80.0, 20.0], &cuts), UP, degrees);
        one_pocket(&a.silicone, 29.8, 40.0 * 12.0, &format!("{degrees}"));
    }
}

/// The finding of a pocket the grid cannot measure its width of says the volume is not reliable
/// (CamCraftLabs#1218).
#[test]
fn a_rib_thinner_than_two_steps_says_its_volume_is_not_reliable() {
    for thick in [0.5, 0.8, 1.0, 1.5] {
        for degrees in [0.0, 20.0, 45.0] {
            let a = check(ribbed(60.3, thick, 11.0), UP, degrees);
            let name = format!("{thick} mm, {degrees} degrees");
            let marked = a
                .report
                .findings
                .iter()
                .any(|f| f.why.text.contains("not reliable"));
            match (a.fill.pockets.is_empty(), marked) {
                // The rib stands between the lines: the note says the air is there, unmeasured.
                (true, _) => assert!(!a.fill.small.is_empty(), "{name}: no pocket and no note"),
                // A pocket of the rib: its own finding says the volume is not reliable.
                (false, true) => {
                    for p in &a.fill.pockets {
                        assert!(p.grid_limited, "{name}: {:?} is not marked", p);
                        assert!(
                            p.width_mm.is_none_or(|w| w < 2.0 * a.fill.step_mm),
                            "{name}: {:?} reads {:?} mm wide",
                            p,
                            p.width_mm
                        );
                    }
                }
                (false, false) => panic!("{name}: a pocket but no finding says so: {a:?}"),
            }
        }
    }
}

/// A rib wider than the grid measures within its stated error, and its finding stays quiet.
#[test]
fn a_rib_of_two_and_a_half_steps_is_not_marked() {
    for degrees in [0.0, 45.0] {
        let a = check(ribbed(127.2, 2.5, 12.85), UP, degrees);
        let name = format!("{degrees} degrees");
        assert_eq!(a.fill.pockets.len(), 1, "{name}: {:?}", a.fill);
        let p = &a.fill.pockets[0];
        assert!(!p.grid_limited, "{name}: {p:?} is marked");
        assert!(
            p.width_mm.is_none_or(|w| w >= 2.0 * a.fill.step_mm),
            "{name}: {:?} reads {:?} mm wide",
            p,
            p.width_mm
        );
        assert!(
            !a.report
                .findings
                .iter()
                .any(|f| f.why.text.contains("not reliable")),
            "{name}: a finding says the volume is not reliable"
        );
    }
}

/// A pocket of ordinary width is not marked.
#[test]
fn a_pocket_of_ordinary_width_is_not_marked() {
    // The pocket opens downward: 30 x 30 x 20 mm.
    let pocket = ([10.0, 10.0, 0.0], [40.0, 40.0, 20.0]);
    let a = check(cut_box([100.0, 50.0, 30.0], &[pocket]), UP, 0.0);
    assert_eq!(a.silicone.pockets.len(), 1, "{:?}", a.silicone);
    let p = &a.silicone.pockets[0];
    assert!(!p.grid_limited, "{p:?} is marked");
    assert!(
        p.width_mm.is_none_or(|w| w >= 2.0 * a.silicone.step_mm),
        "{p:?} reads {:?} mm wide",
        p.width_mm
    );
}

/// The plate of `ribbed` with one block on it between `from` and `to` (X and Y), `high` mm high,
/// less the hole `hole` down to the plate.
fn ribs(from: [f64; 2], to: [f64; 2], high: f64, hole: ([f64; 2], [f64; 2])) -> Brep {
    let top = 3.0 + high;
    let (a, b) = hole;
    cut_box(
        [200.0, 80.0, 23.0],
        &[
            ([3.0, 0.0, top], [200.0, 80.0, 23.0]),
            ([3.0, 0.0, 3.0], [from[0], 80.0, top]),
            ([to[0], 0.0, 3.0], [200.0, 80.0, top]),
            ([from[0], 0.0, 3.0], [to[0], from[1], top]),
            ([from[0], to[1], 3.0], [to[0], 80.0, top]),
            ([a[0], a[1], 3.0], [b[0], b[1], top]),
        ],
    )
}

/// A pocket, or a note: never silence. A pocket says that its volume is not reliable, and that it
/// is about `thick` wide.
fn never_silent(p: &Pour, thick: f64, name: &str) {
    assert!(
        !p.pockets.is_empty() || !p.small.is_empty(),
        "{name}: no pocket and no note"
    );
    for k in &p.pockets {
        assert!(k.grid_limited, "{name}: {k:?} is not marked");
        let wide = k.width_mm.expect("a marked pocket has a width");
        // A room that is only the corner of two arms is wider than an arm, up to its diagonal.
        let most = thick * std::f64::consts::SQRT_2;
        assert!(
            wide > 0.99 * thick && wide < 1.01 * most,
            "{name}: {wide} mm"
        );
    }
}

/// The hull of a frame and of an L is wide, though every arm can stand between the grid lines
/// (the review of the pull request #1259).
#[test]
fn a_thin_frame_and_a_thin_l_keep_a_pocket_or_a_note() {
    let mut pockets = 0;
    for thick in [0.4, 0.6, 0.8, 1.0, 1.5, 1.9] {
        for d in [0.05, 0.3, 0.55] {
            for degrees in [0.0, 20.0, 45.0] {
                let (x, y) = (60.0 + d, 20.0 + d);
                let (a, b) = ([x, y], [x + 50.0, y + 40.0]);
                let inner = [x + thick, y + thick];
                let frame = (inner, [b[0] - thick, b[1] - thick]);
                for (shape, hole) in [("frame", frame), ("L", (inner, b))] {
                    let fill = check(ribs(a, b, 11.0, hole), UP, degrees).fill;
                    let name = format!("{shape}, {thick} mm at {d}, {degrees} degrees");
                    never_silent(&fill, thick, &name);
                    pockets += usize::from(!fill.pockets.is_empty());
                }
            }
        }
    }
    // Only the thinnest ones can fall between the lines all round.
    assert!(pockets >= 100, "{pockets} of 108 have a pocket");
}

#[test]
fn a_thin_slot_in_the_shape_of_a_frame_keeps_a_pocket_or_a_note() {
    for thick in [0.8, 1.5] {
        for degrees in [0.0, 20.0, 45.0] {
            // Four slots that open downward, 12 mm deep, round a block of 50 x 40 mm.
            let (x, y, t) = (70.3, 20.3, thick);
            let slot = |a: [f64; 2], b: [f64; 2]| ([a[0], a[1], 0.0], [b[0], b[1], 12.0]);
            let cuts = [
                slot([x, y], [x + 50.0, y + t]),
                slot([x, y + 40.0 - t], [x + 50.0, y + 40.0]),
                slot([x, y], [x + t, y + 40.0]),
                slot([x + 50.0 - t, y], [x + 50.0, y + 40.0]),
            ];
            let a = check(cut_box([200.0, 80.0, 20.0], &cuts), UP, degrees);
            never_silent(
                &a.silicone,
                thick,
                &format!("{thick} mm, {degrees} degrees"),
            );
        }
    }
}

/// A boss 50 x 40 x 20 mm is wide, whatever narrow faces its top has.
#[test]
fn a_wide_pocket_with_a_narrow_roof_face_is_not_marked() {
    let (a, b) = ([60.3, 20.3], [110.3, 60.3]);
    // Along one edge of the top: nothing, a line that only divides it, and a ledge 5 mm lower.
    for (name, from, volume) in [
        ("plain", None, 40.0),
        ("divided", Some(23.0), 40.0),
        ("ledge", Some(18.0), 39.8),
    ] {
        for degrees in [0.0, 20.0] {
            let mut cuts = vec![
                ([3.0, 0.0, 23.0], [200.0, 80.0, 26.0]),
                ([3.0, 0.0, 3.0], [a[0], 80.0, 23.0]),
                ([b[0], 0.0, 3.0], [200.0, 80.0, 23.0]),
                ([a[0], 0.0, 3.0], [b[0], a[1], 23.0]),
                ([a[0], b[1], 3.0], [b[0], 80.0, 23.0]),
            ];
            cuts.extend(from.map(|z| ([a[0], a[1], z], [a[0] + 1.0, b[1], 23.0])));
            let p = check(cut_box([200.0, 80.0, 26.0], &cuts), UP, degrees).fill;
            assert_eq!(p.pockets.len(), 1, "{name}, {degrees}: {p:?}");
            let k = &p.pockets[0];
            assert!((k.volume_cm3 - volume).abs() < 0.8, "{name}: {k:?}");
            assert!(!k.grid_limited, "{name}: {k:?} is marked");
            let least = 2.0 * p.step_mm;
            assert!(k.width_mm.is_none_or(|w| w >= least), "{name}: {k:?}");
        }
    }
}
