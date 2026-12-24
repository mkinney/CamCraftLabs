//! What the jaw script draws (CamCraftLabs#1085), run in a stand-in for SolidCraft: both jaws touch
//! the part, neither enters it, and they stand no higher than what they hold. In every direction of
//! the part, because the jaws are built in their own axes and turned into place.
//! Provenance: our own tests.

mod common;
#[path = "common/replay.rs"]
mod replay;
#[path = "common/shapes.rs"]
mod shapes;

use common::{data, transform};
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, add, dot, sample_surface, scale};
use machinability::jaws::{self, JawType, Refusal, Sizes, fixed_jaw, movable_jaw, v_jaw};
use machinability::plan::{Hold, Setup};
use machinability::settings::six_axes;
use machinability::{Settings, jaws_script, reader};
use replay::Drawn;

const UP: V = [0.0, 0.0, 1.0];

fn part(name: &str) -> Brep {
    reader::load(&data(&format!("parts/{name}.brep.json"))).expect("load")
}

/// The part with its axes in another order (a rotation): z along x (`turns` 1) or along y (2).
fn lying(b: &Brep, turns: usize) -> Brep {
    let turn = |p: V| match turns {
        0 => p,
        1 => [p[2], p[0], p[1]],
        _ => [p[1], p[2], p[0]],
    };
    transform(b, turn, false)
}

/// The jaws of the kind on a setup from `d` that cuts nothing, drawn; or why not.
fn drawn(b: &Brep, d: V, kind: JawType) -> Result<(jaws::Jaws, Drawn), Refusal> {
    let s = Settings::default();
    let setup = Setup {
        side: "here".into(),
        direction: d,
        faces: vec![],
        hold: Hold::None,
    };
    let sizes = Sizes::load().expect("sizes");
    let jaws = jaws::place(b, (&setup, &[]), kind, &s, &sizes)?;
    assert_eq!(jaws::overlap(b, &jaws), None, "from {d:?}");
    let drawn = Drawn::run(&jaws_script::commands(&jaws, &sizes, &[]));
    Ok((jaws, drawn))
}

/// Both jaws touch the part and neither enters it.
fn holds_and_clears(b: &Brep, jaws: &jaws::Jaws, drawn: &Drawn, what: &str) {
    let names = jaws_script::bodies(jaws);
    assert_eq!(drawn.names().len(), 2, "{what}: {:?}", drawn.names());
    // Points on the surface; the chords of a round face lie up to 0.1 mm inside it.
    let points = sample_surface(&Mesh::from_brep(b), 0.5);
    for name in names {
        let inside = |by: f64| {
            let off =
                |p: &&machinability::geom::Sample| drawn.holds(name, add(p.p, scale(p.n, by)));
            points.iter().filter(off).count()
        };
        assert_eq!(inside(-0.01), 0, "{what}: {name} is in the part");
        assert!(inside(0.2) > 0, "{what}: {name} does not touch the part");
    }
}

/// The highest point of the drawn jaws over the bottom of the part, along `d`, to 0.05 mm, looked for
/// along lines beside the held faces.
fn top(b: &Brep, drawn: &Drawn, d: V) -> f64 {
    let points = sample_surface(&Mesh::from_brep(b), 1.0);
    let low = points.iter().map(|q| dot(q.p, d)).fold(f64::MAX, f64::min);
    let beside: Vec<V> = points
        .iter()
        .filter(|q| dot(q.n, d).abs() < 0.01)
        .map(|q| add(q.p, scale(q.n, 0.3)))
        .map(|p| add(p, scale(d, low - dot(p, d))))
        .step_by(97)
        .collect();
    let at = |i: i32| f64::from(i) * 0.05 + 0.025;
    let held = |i: &i32| {
        beside.iter().any(|p| {
            let q = add(*p, scale(d, at(*i)));
            drawn.names().iter().any(|n| drawn.holds(n, q))
        })
    };
    (0..2000).rev().find(held).map_or(0.0, |i| at(i) + 0.025)
}

#[test]
fn plain_jaws_stand_no_higher_than_the_part() {
    for (name, high) in [("plain_block", 20.0), ("low_plate", 12.0)] {
        let b = part(name);
        let (jaws, drawn) = drawn(&b, UP, JawType::Plain).expect("place");
        holds_and_clears(&b, &jaws, &drawn, name);
        assert!((jaws.grip_height - high).abs() < 1e-6, "{name}: {jaws:?}");
        assert!((top(&b, &drawn, UP) - high).abs() < 0.06, "{name}");
        assert_eq!(drawn.names(), [fixed_jaw(), movable_jaw()]);
    }
}

#[test]
fn a_high_part_stands_on_the_bed_of_the_vise() {
    let b = shapes::block(60.0, 40.0, 90.0, 0.0);
    let (jaws, drawn) = drawn(&b, UP, JawType::Plain).expect("place");
    holds_and_clears(&b, &jaws, &drawn, "high block");
    assert!((jaws.grip_height - 44.45).abs() < 1e-6, "{jaws:?}");
    assert!((top(&b, &drawn, UP) - 44.45).abs() < 0.06);
}

#[test]
fn step_jaws_hold_the_lowest_step_of_the_part() {
    let b = part("low_plate");
    let (jaws, drawn) = drawn(&b, UP, JawType::Step).expect("place");
    holds_and_clears(&b, &jaws, &drawn, "low plate");
    assert!((jaws.grip_height - 6.35).abs() < 1e-6, "{jaws:?}");
}

/// The groove runs along the bar whichever way the bar and the tool lie in the file.
#[test]
fn a_bar_sits_in_the_v_standing_and_lying_in_every_direction() {
    // Thin enough for the flanks of the lying V (R9), between the two, and thick.
    for r in [7.5, 15.0, 25.0] {
        let bar = shapes::disc(2.0 * r, 60.0);
        for (turns, along) in [(0, 2), (1, 0), (2, 1)] {
            let b = lying(&bar, turns);
            let (lo, hi) = b.bbox();
            assert!((hi[along] - lo[along] - 60.0).abs() < 1e-6, "axis {along}");
            for d in six_axes() {
                let what = format!("R{r} along axis {along} from {d:?}");
                let (jaws, drawn) =
                    drawn(&b, d, JawType::V).unwrap_or_else(|e| panic!("{what}: {e:?}"));
                holds_and_clears(&b, &jaws, &drawn, &what);
                assert_eq!(drawn.names(), [v_jaw(), fixed_jaw()], "{what}");
                let (got, want) = if d[along].abs() > 0.5 {
                    (jaws.grip_height, 44.45)
                } else {
                    (jaws.grip_length, 60.0)
                };
                assert!((got - want).abs() < 1e-6, "{what}: {jaws:?}");
            }
        }
    }
}

#[test]
fn a_low_disc_is_not_under_the_top_of_its_v_jaws() {
    let b = shapes::disc(30.0, 12.0);
    let (jaws, drawn) = drawn(&b, UP, JawType::V).expect("place");
    holds_and_clears(&b, &jaws, &drawn, "disc");
    assert!((jaws.grip_height - 12.0).abs() < 1e-6, "{jaws:?}");
    assert!((top(&b, &drawn, UP) - 12.0).abs() < 0.06);
}
