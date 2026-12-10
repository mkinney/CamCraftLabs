//! Each formula against a value worked by hand, in millimetres and in inches. The numbers are
//! arbitrary test values, not cutting advice. The inch cases are the same cut as a metric one
//! (1 in = 25.4 mm; 1 ft = 0.3048 m), so the two systems must agree.

use std::f64::consts::PI;

use formulas_web::calc::compute_json;
use serde_json::Value;

fn run(id: &str, values: &str) -> Vec<(String, f64)> {
    let r: Value = serde_json::from_str(&compute_json(id, values)).unwrap();
    assert_eq!(r["ok"], true, "{id} {values}: {r}");
    r["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| {
            (
                x["unit"].as_str().unwrap().to_string(),
                x["value"].as_f64().unwrap(),
            )
        })
        .collect()
}

fn close(got: f64, want: f64) {
    assert!(
        (got - want).abs() <= 1e-9 * want.abs().max(1.0),
        "{got} != {want}"
    );
}

#[test]
fn scallop_height_from_the_3_4_5_triangle() {
    // R = 5, s = 6: half stepover 3, sqrt(25 - 9) = 4, h = 5 - 4 = 1.
    let r = run("scallop-height", r#"{"R":5,"s":6}"#);
    close(r[0].1, 1.0);
    assert_eq!(r[0].0, "mm");
    // The same in inches: 0.5 in ball radius, 0.6 in stepover, 0.1 in cusp.
    let r = run("scallop-height", r#"{"units":"inch","R":0.5,"s":0.6}"#);
    close(r[0].1, 0.1);
    assert_eq!(r[0].0, "in");
}

#[test]
fn scallop_stepover_from_cusp_height() {
    // R = 5, h = 1: s = 2 sqrt(2*5*1 - 1) = 2 * 3 = 6.
    close(run("scallop-stepover", r#"{"R":5,"h":1}"#)[0].1, 6.0);
    close(
        run("scallop-stepover", r#"{"units":"inch","R":0.5,"h":0.1}"#)[0].1,
        0.6,
    );
}

#[test]
fn engagement_angle_at_a_quarter_of_the_diameter() {
    // ae/D = 1/4: phi = acos(1 - 1/2) = acos(1/2) = 60 degrees = pi/3.
    let r = run("engagement-angle", r#"{"ae":1,"D":4}"#);
    close(r[0].1, 60.0);
    close(r[1].1, PI / 3.0);
    let r = run("engagement-angle", r#"{"units":"inch","ae":0.1,"D":0.4}"#);
    close(r[0].1, 60.0);
    assert_eq!(r[0].0, "deg");
}

#[test]
fn width_for_an_engagement_angle() {
    // phi = 60 degrees, D = 4: ae = 4 (1 - 1/2) / 2 = 1.
    close(run("width-for-angle", r#"{"phi_deg":60,"D":4}"#)[0].1, 1.0);
    let r = run(
        "width-for-angle",
        r#"{"units":"inch","phi_deg":60,"D":0.4}"#,
    );
    close(r[0].1, 0.1);
    assert_eq!(r[0].0, "in");
}

#[test]
fn chip_thinning_mean_chip_thickness() {
    // fz = 0.1, ae/D = 1/4: phi = pi/3, hm = 0.1 (1 - 1/2) / (pi/3) = 0.15 / pi.
    let r = run("mean-chip-thickness", r#"{"fz":0.1,"ae":1,"D":4}"#);
    close(r[0].1, 60.0);
    close(r[1].1, 0.15 / PI);
    let r = run(
        "mean-chip-thickness",
        r#"{"units":"inch","fz":0.004,"ae":0.1,"D":0.4}"#,
    );
    // 0.004 in = 0.1016 mm, so hm = 0.0381 / pi / 25.4 in = 0.006 / pi in.
    close(r[1].1, 0.006 / PI);
    assert_eq!(r[1].0, "in");
}

#[test]
fn chord_error_of_a_60_degree_chord() {
    // r = 10, theta = 60 degrees: e = 10 (1 - cos 30 degrees) = 10 (1 - sqrt(3)/2).
    close(
        run("chord-sagitta", r#"{"r":10,"theta_deg":60}"#)[0].1,
        10.0 * (1.0 - 3f64.sqrt() / 2.0),
    );
    close(
        run("chord-sagitta", r#"{"units":"inch","r":1,"theta_deg":60}"#)[0].1,
        1.0 - 3f64.sqrt() / 2.0,
    );
}

#[test]
fn longest_chord_for_a_chord_error() {
    // r = 5, e = 1: L = 2 sqrt(2*5*1 - 1) = 6.
    close(run("chord-length", r#"{"r":5,"e":1}"#)[0].1, 6.0);
    close(
        run("chord-length", r#"{"units":"inch","r":0.5,"e":0.1}"#)[0].1,
        0.6,
    );
}

#[test]
fn spindle_speed_and_feed_from_surface_speed_and_chip_load() {
    // Vc = 100 m/min, D = 10 mm: n = 1000 * 100 / (pi * 10) = 10000 / pi rev/min.
    // fz = 0.05 mm, z = 2: vf = 0.05 * 2 * n = 1000 / pi mm/min.
    let r = run("spindle-speed-feed", r#"{"Vc":100,"D":10,"fz":0.05,"z":2}"#);
    close(r[0].1, 10000.0 / PI);
    close(r[1].1, 1000.0 / PI);
    assert_eq!((r[0].0.as_str(), r[1].0.as_str()), ("rev/min", "mm/min"));
    // Inch: 100 ft/min, D = 0.5 in: n = 12 * 100 / (pi * 0.5) = 2400 / pi rev/min.
    // fz = 0.002 in, z = 2: vf = 0.004 * 2400 / pi = 9.6 / pi in/min.
    let r = run(
        "spindle-speed-feed",
        r#"{"units":"inch","Vc":100,"D":0.5,"fz":0.002,"z":2}"#,
    );
    close(r[0].1, 2400.0 / PI);
    close(r[1].1, 9.6 / PI);
    assert_eq!((r[0].0.as_str(), r[1].0.as_str()), ("rev/min", "in/min"));
}

#[test]
fn a_bad_unit_system_is_refused() {
    let r: Value = serde_json::from_str(&compute_json(
        "scallop-height",
        r#"{"units":"furlong","R":5,"s":6}"#,
    ))
    .unwrap();
    assert_eq!(r["ok"], false);
    assert!(r["error"].as_str().unwrap().contains("units"));
}
