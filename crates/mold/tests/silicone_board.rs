//! The silicone mold check with the master on a board and held off it (CamCraftLabs#961): a pocket
//! that faces down, with a mouth narrower than its inside or straight, and the trapped air held
//! against the stretch. The parts are cut boxes, so the faces that hold are known from the drawing.
//! Provenance: our own tests on our own parts.

use machinability::brep::Brep;
use mold::air::{AirSettings, air};
use mold::silicone_agree::agreed;
use mold::silicone_ask::SiliconeAsk;
use mold::silicone_check::{Facts, PROCESS};
use mold::stretch::{Stretch, StretchSettings, stretch};
use mold::{Settings, rules};

#[path = "support/cut_box.rs"]
mod cut_box;
use cut_box::{P, UP, cut_box};

const DOWN: P = [0.0, 0.0, -1.0];
const NO_STRETCH: &str = "comes out of the mold with no stretch";

/// 60 x 60 x 40 mm with a pocket from below: a mouth of 20 x 20 mm, 10 mm deep, and behind it 40 x
/// 40 mm, 15 mm high. 4 + 24 = 28 cm3.
fn narrow_mouth() -> Brep {
    let mouth = ([20.0, 20.0, 0.0], [40.0, 40.0, 10.0]);
    let inside = ([10.0, 10.0, 10.0], [50.0, 50.0, 25.0]);
    cut_box([60.0, 60.0, 40.0], &[mouth, inside])
}

fn straight() -> Brep {
    let pocket = ([10.0, 10.0, 0.0], [50.0, 50.0, 25.0]);
    cut_box([60.0, 60.0, 40.0], &[pocket])
}

fn measured(b: &Brep, board: bool) -> Stretch {
    let s = StretchSettings {
        board,
        ..StretchSettings::default()
    };
    stretch(&rules::rules().expect("rules"), b, &s).expect("a stretch")
}

fn facts(b: &Brep, pull: P, board: bool) -> Facts {
    let s = Settings {
        process: PROCESS.into(),
        material: "smooth-cast-300".into(),
        pull,
        silicone: SiliconeAsk {
            board,
            ..SiliconeAsk::default()
        },
        ..Settings::default()
    };
    let c = mold::check("part", b, &s).expect("a check");
    c.silicone.expect("facts")
}

/// The stretch check takes the board only when there is one. Off it, silicone behind the narrow
/// mouth is held; on it, the board closes the pocket, and nothing is.
#[test]
fn the_stretch_takes_the_board_only_when_there_is_one() {
    let on = measured(&narrow_mouth(), true);
    assert!(on.not_measured.is_empty());
    assert!(on.report.findings.is_empty());
    let off = measured(&narrow_mouth(), false);
    assert!(!off.not_measured.is_empty());
    assert_eq!(off.report.findings.len(), 1);
    // Silicone in a straight pocket leaves it with the part open below.
    let off = measured(&straight(), false);
    assert!(off.not_measured.is_empty());
    assert!(off.measured && off.report.findings.is_empty());
    // So it does in a slot of 0.1 mm, narrower than the distance at which a face is looked at.
    let slot = ([20.05, 10.0, 0.0], [20.15, 40.0, 20.0]);
    let off = measured(&cut_box([100.0, 50.0, 30.0], &[slot]), false);
    assert!(off.not_measured.is_empty());
    // A hollow with no mouth holds no silicone, on the board or off it.
    let hollow = cut_box([40.0; 3], &[([10.0; 3], [30.0; 3])]);
    for board in [true, false] {
        assert!(measured(&hollow, board).not_measured.is_empty(), "{board}");
    }
}

/// "No stretch" is said only when nothing holds the silicone.
#[test]
fn no_stretch_is_not_said_where_the_silicone_is_held() {
    for (name, part, pull, board, free) in [
        ("mouth, off", narrow_mouth(), UP, false, false),
        ("mouth, turned over", narrow_mouth(), DOWN, false, false),
        ("straight, off", straight(), UP, false, true),
        ("straight, on", straight(), UP, true, true),
    ] {
        let f = facts(&part, pull, board);
        assert_eq!(f.stretch_held == 0, free, "{name}");
        assert_eq!(f.lines.join("\n").contains(NO_STRETCH), free, "{name}");
    }
}

/// A recess of 0.1 mm is too narrow for the grid of the trapped air, which may give no volume that
/// the board closes. It then counts as a pocket not measured.
#[test]
fn a_recess_that_the_board_closes_is_never_passed_over() {
    let slot = ([20.05, 10.0, 0.0], [20.15, 40.0, 20.0]);
    let f = facts(&cut_box([100.0, 50.0, 30.0], &[slot]), UP, true);
    assert!(f.board_cm3 > 0.0 || f.small_pockets > 0);
    // A wide one has its volume, 40 cm3, and is not told twice. A plain block has neither.
    let f = facts(&straight(), UP, true);
    assert!((f.board_cm3 - 40.0).abs() < 0.5, "{}", f.board_cm3);
    assert_eq!(f.small_pockets, 0);
    let f = facts(&cut_box([40.0, 40.0, 30.0], &[]), UP, true);
    assert_eq!((f.board_cm3, f.small_pockets), (0.0, 0));
}

/// The guard alone: with the air of a part held off the board and a stretch that took the board,
/// the two do not agree, and the faces over the narrow mouth count as not measured. A straight
/// pocket, and two that agree, stay as they are.
#[test]
fn air_and_stretch_that_do_not_agree_leave_the_stretch_open() {
    let rules = rules::rules().expect("rules");
    let of = |b: &Brep| air(&rules, b, &AirSettings::default()).expect("air");
    let b = narrow_mouth();
    let before = measured(&b, true);
    assert!(before.not_measured.is_empty());
    assert!(!agreed(&b, &of(&b), before).not_measured.is_empty());
    let b = straight();
    assert!(
        agreed(&b, &of(&b), measured(&b, true))
            .not_measured
            .is_empty()
    );
    let b = narrow_mouth();
    let before = measured(&b, false);
    let faces = before.not_measured.clone();
    assert_eq!(agreed(&b, &of(&b), before).not_measured, faces);
}
