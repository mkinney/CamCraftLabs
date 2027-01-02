//! A short ledge where a hole runs into a groove that is open to the same face is a note without
//! points; every other thin wall there stays a fault (MACH-HOLE-EDGE, CamCraftLabs#1686). By hand, for
//! a hole of radius r in the middle of a round groove of radius R, whose axis lies c under the face:
//! the rim of the hole is nearest to the face at its two sides, h = c + sqrt(R R - r r) under it, and
//! the shortest way from there that does not cross the groove touches it: h R / r long. Each part is
//! rated in four ways (`four_ways`), and from a file in inches.
//! Provenance: our own tests on our own parts.

#[allow(dead_code)]
mod holepart;
#[allow(dead_code)]
mod holerate;
#[allow(dead_code)]
mod stepgen;

use findings::Severity;
use holepart::{Bore, End, Grooved, Top, grooved};
use holerate::{RULE, four_ways, plain_text, thin};
use machinability::{Analysis, Settings, analyze};
use machinability_web::step;

const INCH: f64 = 25.4;
const HIGH: f64 = 20.0;
/// The middle of the groove of `runner`.
const X0: f64 = 4.0;
/// The top is small: a place under 1/16 of a triangle of the mesh can be missed.
const LONG: f64 = 8.0;

/// A plain through hole D2`r` in the middle of a groove R`wide`, its axis `c` under the face.
fn part(wide: f64, r: f64, c: f64) -> Grooved {
    // A wall of 4 mm beside a large one is the limit in one test.
    let free = if wide > 3.0 { 6.0 } else { 2.8 };
    let (x0, y0) = (wide.max(1.2) + free, r + free);
    let half = (wide * wide - c * c).sqrt();
    let middle = [x0, HIGH - c];
    let to = [x0 + half, HIGH];
    let top = vec![
        Top::Line([x0 - half, HIGH]),
        Top::Hollow {
            to,
            middle,
            r: wide,
        },
        Top::Line([2.0 * x0, HIGH]),
    ];
    Grooved {
        size: [2.0 * x0, 2.0 * y0],
        high: HIGH,
        top,
        into: 1,
        at: [x0, y0],
        bore: Bore {
            wall: vec![[0.0, r], [HIGH - 0.1, r]],
            end: End::Through,
        },
    }
}

/// D2 in a groove R1.2 with its axis in the face: h = sqrt(1.44 - 1) = 0.663, the way 0.796.
fn runner() -> Grooved {
    part(1.2, 1.0, 0.0)
}
const LEDGE: f64 = 0.796;

/// The ledges that are notes.
fn ledges(a: &Analysis) -> Vec<f64> {
    let all = a.report.findings.iter();
    let notes = all.filter(|f| f.rule_id == RULE && f.severity == Severity::Note);
    notes
        .filter_map(|f| f.why.measured.as_deref()?.strip_prefix("web "))
        .map(|w| w.trim_end_matches(" mm").parse().expect("a number"))
        .collect()
}

/// The points that the rule takes off.
fn points(a: &Analysis) -> f64 {
    let own = a.deductions.iter().filter(|d| d.rule_id == RULE);
    own.map(|d| d.points).sum()
}

/// The same part with its numbers in inches.
fn inches(g: &Grooved) -> String {
    let n = |p: [f64; 2]| p.map(|x| x / INCH);
    let top = g.top.iter().map(|t| match *t {
        Top::Line(to) => Top::Line(n(to)),
        Top::Hollow { to, middle, r } => Top::Hollow {
            to: n(to),
            middle: n(middle),
            r: r / INCH,
        },
    });
    let bore = Bore {
        wall: g.bore.wall.iter().map(|p| n(*p)).collect(),
        end: g.bore.end,
    };
    let text = grooved(&Grooved {
        size: n(g.size),
        high: g.high / INCH,
        top: top.collect(),
        into: g.into,
        at: n(g.at),
        bore,
    });
    let mm = "(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT(.MILLI.,.METRE.))";
    assert!(text.contains(mm));
    let inch = "(CONVERSION_BASED_UNIT('INCH',#1)LENGTH_UNIT()NAMED_UNIT(*))";
    text.replace(mm, inch)
}

/// The mesh of the groove is flat triangles, and the way past it goes along them: the number is up to
/// 0.06 too small or 0.1 too large.
fn near(got: &[f64], want: &[f64]) -> bool {
    got.len() == want.len()
        && got
            .iter()
            .zip(want)
            .all(|(a, b)| (-0.06..0.1).contains(&(a - b)))
}

/// The notes and the faults in mm and in inches.
fn found(at: &str, g: &Grooved, notes: &[f64], faults: &[f64]) {
    let mut all = four_ways(&grooved(g)).to_vec();
    all.push(plain_text(&inches(g)));
    for (i, a) in all.iter().enumerate() {
        let (got, walls) = (ledges(a), thin(a));
        let text = format!("{at}, way {i}: notes {got:?}, faults {walls:?}");
        assert!(near(&got, notes) && near(&walls, faults), "{text}");
        // A costly rule takes 8 points for its first problem and 2 for each more. A note adds none.
        let want = faults.len() as f64 * 2.0 + if faults.is_empty() { 0.0 } else { 6.0 };
        assert_eq!(points(a), want, "{at}");
    }
}

#[test]
fn a_short_ledge_is_a_note_without_points() {
    found("runner", &runner(), &[LEDGE], &[]);
    // R0.787 and D1.5, as in two of the example halves: h = 0.238, the way 0.250.
    found("small", &part(0.787, 0.75, 0.0), &[0.25], &[]);
}

#[test]
fn a_groove_that_narrows_to_the_face_is_a_fault() {
    // Its axis 0.1 over the face: h = 0.563, the way 0.676. The sides open up.
    found("open", &part(1.2, 1.0, -0.1), &[0.676], &[]);
    // 0.1 under the face: h = 0.763, the way 0.916. The sides hang over the groove at the face.
    found("narrow", &part(1.2, 1.0, 0.1), &[], &[0.916]);
}

/// The notes and the faults of the part with this `min_wall`.
fn with_limit(g: &Grooved, min_wall: f64) -> [usize; 2] {
    let brep = step::read(&grooved(g)).expect("the part reads");
    let s = Settings {
        min_wall,
        ..Settings::default()
    };
    let a = analyze("part", &brep, &s).expect("the part is analysed");
    [ledges(&a).len(), thin(&a).len()]
}

#[test]
fn a_ledge_over_2_5_is_a_fault() {
    // R6: sqrt(36 - 5.46 5.46) = 2.488 and sqrt(36 - 5.45 5.45) = 2.510.
    assert_eq!(with_limit(&part(6.0, 5.46, 0.0), 4.0), [1, 0]);
    assert_eq!(with_limit(&part(6.0, 5.45, 0.0), 4.0), [0, 1]);
}

#[test]
fn a_hole_that_is_hardly_longer_than_the_ledge_is_a_fault() {
    // The ledge is 0.663 high; the other mouth has to be more than 2.5 past it, at 3.163.
    let plate = |high: f64| {
        let mut g = runner();
        let by = high - HIGH;
        g.high = high;
        for t in &mut g.top {
            match t {
                Top::Line(to) => to[1] += by,
                Top::Hollow { to, middle, .. } => {
                    to[1] += by;
                    middle[1] += by;
                }
            }
        }
        g.bore.wall[1][0] += by;
        g
    };
    found("3.20", &plate(3.20), &[LEDGE], &[]);
    found("3.12", &plate(3.12), &[], &[LEDGE]);
}

#[test]
fn a_groove_that_is_open_to_the_face_at_one_side_only_is_a_fault() {
    // Right of the groove the top stands 3 higher.
    let mut g = runner();
    g.top.insert(2, Top::Line([X0 + 1.2, HIGH + 3.0]));
    g.top[3] = Top::Line([LONG, HIGH + 3.0]);
    found("one side", &g, &[], &[LEDGE]);
}

#[test]
fn a_face_that_leans_is_a_fault() {
    // The face turned about the axis of the groove. Square to the hole is up to 0.81 degrees.
    let leaning = |degrees: f64| {
        let (sin, cos) = f64::to_radians(degrees).sin_cos();
        let on = |x: f64| [X0 + x * cos, HIGH + x * sin];
        let mut g = runner();
        g.high = HIGH - X0 * sin / cos;
        g.top[0] = Top::Line(on(-1.2));
        g.top[1] = Top::Hollow {
            to: on(1.2),
            middle: [X0, HIGH],
            r: 1.2,
        };
        g.top[2] = Top::Line([LONG, HIGH + (LONG - X0) * sin / cos]);
        g
    };
    for (degrees, note) in [(0.7, 1), (0.9, 0)] {
        for a in four_ways(&grooved(&leaning(degrees))) {
            let got = [ledges(&a).len(), thin(&a).len()];
            assert_eq!(got, [note, 1 - note], "{degrees} degrees");
        }
    }
}

/// The runner with a deep square groove `wall` from the hole, 12 deep and 4 wide.
fn beside(wall: f64) -> Grooved {
    let (mut g, from) = (runner(), X0 + 1.0 + wall);
    let long = from + 8.0;
    g.size[0] = long;
    g.top[2] = Top::Line([long, HIGH]);
    let corners = [
        [from, 20.0],
        [from, 8.0],
        [from + 4.0, 8.0],
        [from + 4.0, 20.0],
    ];
    g.top.splice(2..2, corners.map(Top::Line));
    g
}

#[test]
fn a_thin_wall_along_a_groove_stays_a_fault_beside_the_note() {
    // The wall of 0.9 stands 12 mm high between the hole and the deep groove. It is thicker than the
    // ledge: one search for the thinnest wall alone would hide it behind the note. The groove of the
    // runner is 0.2 nearer, a fault of its own.
    found("0.9", &beside(0.9), &[LEDGE], &[0.9, 0.7]);
    // A wall thinner than the ledge is the one finding of the hole, as before.
    found("0.5", &beside(0.5), &[], &[0.5, 0.3]);
    // Over the limit of 1 mm. (From 2 on there is no note about the edge distance, with its points.)
    assert_eq!(with_limit(&beside(1.25), 1.0), [1, 0]);
    found("2.1", &beside(2.1), &[LEDGE], &[]);
}

#[test]
fn a_wider_part_of_the_hole_under_the_groove_stays_a_fault() {
    // D2.3 up to 0.6 under the bottom of the groove R0.787, then D1.5 into it. The ledge is 0.25.
    let mut g = part(0.787, 0.75, 0.0);
    let step = HIGH - 0.787 - 0.6;
    g.bore.wall = vec![[0.0, 1.15], [step, 1.15], [step, 0.75], [HIGH - 0.1, 0.75]];
    // The step is no side of a groove and is not 2.5 past the ledge: both stay faults.
    found("0.6", &g, &[], &[0.25, 0.6]);
}

#[test]
fn the_four_example_halves_have_the_note_and_no_fault_from_it() {
    let halves = [
        // The wall of 0.57 is another one: the D3 hole beside the flat end that it starts in.
        ("boss-pim", 0.71, vec![0.57]),
        ("clean-morgan", 0.24, vec![]),
        ("draft-tormach", 0.71, vec![]),
        ("epoxy-clean", 0.24, vec![]),
    ];
    for (name, ledge, faults) in halves {
        let data = env!("CARGO_MANIFEST_DIR");
        let path = format!("{data}/../../data/mold/make/{name}.halves.step");
        let a = plain_text(&std::fs::read_to_string(path).expect("the file is there"));
        let (got, walls) = (ledges(&a), thin(&a));
        assert!(near(&got, &[ledge]), "{name}: notes {got:?}");
        assert!(near(&walls, &faults), "{name}: faults {walls:?}");
    }
}
