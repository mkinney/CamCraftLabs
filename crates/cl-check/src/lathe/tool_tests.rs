use super::*;

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn a_round_nose_is_a_disc_about_its_centre() {
    let t = Insert::Round {
        nose_radius: 0.8,
        centre: [1.0, 1.0],
    };
    // The centre is at (0.8, 0.8) from the posted point.
    assert!(near(t.sdf([0.8, 0.8]), -0.8));
    assert!(near(t.sdf([0.0, 0.8]), 0.0), "the left edge of the disc");
    assert!(near(t.sdf([0.8, 2.4]), 0.8));
}

#[test]
fn a_form_tool_is_a_disc_cut_to_its_width() {
    let t = Insert::Form {
        nose_radius: 6.0,
        width: 4.0,
        centre: [1.0, 0.0],
    };
    // Centre (6, 0). The tip of the crown is the origin: on the surface.
    assert!(near(t.sdf([0.0, 0.0]), 0.0));
    // Inside the disc but beyond the slab edge: outside, by the slab distance.
    assert!(near(t.sdf([5.0, 3.0]), 1.0));
    // Between the two: the slab edge is nearer than the arc.
    assert!(
        near(t.sdf([5.0, 0.0]), -2.0),
        "inside: depth to the slab edge"
    );
    // Past the corner of the cut disc, the distance is to the corner.
    let k = (36.0f64 - 4.0).sqrt();
    let corner = [6.0 - k, 2.0];
    let d = t.sdf([corner[0] - 0.3, 2.0 + 0.4]);
    assert!(near(d, 0.5), "3-4-5 from the corner, got {d}");
}

#[test]
fn a_slab_wider_than_the_disc_changes_nothing() {
    let wide = Insert::Form {
        nose_radius: 1.0,
        width: 5.0,
        centre: [0.0, 0.0],
    };
    let round = Insert::Round {
        nose_radius: 1.0,
        centre: [0.0, 0.0],
    };
    for q in [[0.2, 0.1], [3.0, 2.0], [-1.0, 0.0]] {
        assert!(near(wide.sdf(q), round.sdf(q)));
    }
}

#[test]
fn a_blade_is_a_rectangle_open_to_larger_radius() {
    let t = Insert::Blade {
        width: 3.0,
        z_side: 1.0,
    };
    assert!(near(t.sdf([5.0, 1.5]), -1.5), "inside, nearest the Z edges");
    assert!(near(t.sdf([-2.0, 1.5]), 2.0), "short of the tip");
    assert!(near(t.sdf([-3.0, -4.0]), 5.0), "diagonal from the corner");
    assert!(near(t.sdf([0.0, 0.0]), 0.0));
    let m = Insert::Blade {
        width: 3.0,
        z_side: -1.0,
    };
    assert!(near(m.sdf([5.0, -1.0]), -1.0), "mirrored toward -Z");
}

#[test]
fn bad_sizes_are_refused() {
    let bad = [
        Insert::Round {
            nose_radius: 0.0,
            centre: [1.0, 1.0],
        },
        Insert::Round {
            nose_radius: 0.4,
            centre: [0.5, 1.0],
        },
        Insert::Form {
            nose_radius: f64::NAN,
            width: 1.0,
            centre: [0.0, 0.0],
        },
        Insert::Blade {
            width: 3.0,
            z_side: 0.0,
        },
        Insert::Blade {
            width: -1.0,
            z_side: 1.0,
        },
    ];
    for t in bad {
        assert!(t.validate().is_err(), "{t:?}");
    }
}
