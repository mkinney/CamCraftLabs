//! The wall between a bore and the round outside with the same axis is the difference of their radii
//! (CamCraftLabs#1621): a D12 post with a D10 bore has a wall of (12 - 10) / 2 = 1.00 mm, which is
//! not under the limit of 1 mm. The parts are turned solids read by the plugin's own STEP reader.
//! Provenance: our own parts.

#[allow(dead_code)]
mod stepgen;

use machinability::{Analysis, Settings, analyze};
use machinability_web::step;
use stepgen::turned::{in_inches, turned};

const RULE: &str = "MACH-THIN-CYL-WALL";

/// A tube 6 high of bore radius `r` and wall `t`.
fn tube(r: f64, t: f64, high: f64) -> String {
    turned(&[(r, 0.0), (r + t, 0.0), (r + t, high), (r, high)])
}

fn rate(text: &str) -> Analysis {
    let b = step::read(text).unwrap_or_else(|e| panic!("{e}"));
    analyze("tube", &b, &Settings::default()).unwrap_or_else(|e| panic!("{e}"))
}

fn walls(a: &Analysis) -> Vec<&findings::Finding> {
    let all = a.report.findings.iter();
    all.filter(|f| f.rule_id == RULE).collect()
}

#[test]
fn a_wall_at_the_limit_is_not_thin_and_one_below_it_is() {
    for r in [2.0, 5.0, 12.0, 40.0] {
        for t in [1.0, 1.01] {
            let a = rate(&tube(r, t, 6.0));
            assert!(walls(&a).is_empty(), "R{r}, wall {t}: {:?}", walls(&a));
        }
        let a = rate(&tube(r, 0.99, 6.0));
        let found = walls(&a);
        assert_eq!(found.len(), 1, "R{r}: {found:?}");
        let measured = found[0].why.measured.as_deref().unwrap_or_default();
        assert!(measured.contains("0.99"), "R{r}: {measured}");
    }
}

/// The same three walls in a file in inches: each number is that of the part in mm over 25.4.
#[test]
fn the_limit_is_the_same_in_a_file_in_inches() {
    let inch = |x: f64| x / 25.4;
    for (t, thin) in [(0.99, true), (1.0, false), (1.01, false)] {
        let text = in_inches(&tube(inch(5.0), inch(t), inch(6.0)));
        let b = step::read(&text).expect("a file in inches");
        let bore = b.faces.iter().find(|f| f.concave == Some(true));
        let r = bore.and_then(|f| f.radius).expect("the bore");
        assert!((r - 5.0).abs() < 1e-6, "{r}");
        let a = rate(&text);
        assert_eq!(!walls(&a).is_empty(), thin, "wall {t}: {:?}", walls(&a));
    }
}

/// 5 and 6 mm to six places of an inch give a wall of 0.999998 mm: that is the limit, and 12 mm of
/// it is 12 x. A wall of 0.99 mm, rounded the same way, is thin.
#[test]
fn rounded_inches_do_not_make_a_wall_thin() {
    let inch = |x: f64| (x / 25.4 * 1e6).round() / 1e6;
    let of = |t: f64, high: f64| {
        let (r0, r1, z) = (inch(5.0), inch(5.0 + t), inch(high));
        rate(&in_inches(&turned(&[
            (r0, 0.0),
            (r1, 0.0),
            (r1, z),
            (r0, z),
        ])))
    };
    assert!((inch(6.0) - inch(5.0)) * 25.4 < 1.0);
    for high in [6.0, 12.0] {
        let a = of(1.0, high);
        assert!(walls(&a).is_empty(), "{high}: {:?}", walls(&a));
    }
    assert_eq!(walls(&of(0.99, 6.0)).len(), 1);
}

/// The height over the wall has the exact wall too: 12 mm of a 1 mm wall is the limit of 12.
#[test]
fn the_height_of_a_tube_is_held_against_its_true_wall() {
    assert!(walls(&rate(&tube(5.0, 1.0, 12.0))).is_empty());
    let a = rate(&tube(5.0, 1.0, 12.2));
    let found = walls(&a);
    assert_eq!(found.len(), 1, "{found:?}");
    let measured = found[0].why.measured.as_deref().unwrap_or_default();
    assert!(
        measured.contains("12.2") && measured.contains("1.00"),
        "{measured}"
    );
}

/// A D10/D12 tube, 50 high, whose outside leans by `lean` radians from the middle of the lower end;
/// the file names the point of its axis at the height `at`. What the rule says, with the limit of
/// the height just over the true 50 walls.
fn leaning(lean: f64, at: f64) -> Vec<(String, Option<String>)> {
    let mut b = step::read(&tube(5.0, 1.0, 50.0)).expect("a tube");
    for f in &mut b.faces {
        if f.kind == "cylinder" && f.concave == Some(false) {
            f.axis = Some([lean.sin(), 0.0, lean.cos()]);
            f.origin = Some([lean.tan() * at, 0.0, at]);
        }
        for p in &mut f.vertices {
            if p[0].hypot(p[1]) > 5.5 {
                p[0] = p[0] / lean.cos() + lean.tan() * p[2];
            }
        }
    }
    let s = Settings {
        min_wall: 0.4,
        max_wall_ratio: 50.2,
        ..Settings::default()
    };
    let a = analyze("tube", &b, &s).expect("an analysis");
    walls(&a)
        .into_iter()
        .map(|f| (f.what.clone(), f.why.measured.clone()))
        .collect()
}

/// The radii give the wall only when the two axes are one line over the whole tube, and the point
/// that the file names on a leaning axis changes nothing.
#[test]
fn a_leaning_outside_is_measured_wherever_its_origin_is() {
    for at in [0.0, 25.0, 50.0, -30.0] {
        assert!(leaning(0.0, at).is_empty(), "no lean, {at}");
    }
    let found = leaning(0.01, 25.0);
    assert_eq!(found.len(), 1, "{found:?}");
    for at in [0.0, 50.0, -30.0] {
        assert_eq!(leaning(0.01, at), found, "{at}");
    }
}
