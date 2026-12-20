//! Machine-limit input regressions for the job-specific limits contract (CamCraftLabs#663),
//! using our own synthetic programs and limits, without machine or control data.

use camcraft_postcheck::{Binding, Error, Limits, check};

fn limits() -> Limits {
    Limits::from_json(
        r#"{"units":"mm","source":"synthetic test","x":[-1,1],"spindle_max":100,"feed_max":10}"#,
    )
    .expect("valid limits")
}

fn refused(limits: &Limits, field: &str) {
    let binding = Binding::builtin("linuxcnc").expect("binding");
    // Even an empty program must reject invalid limits rather than return a coverage report.
    let err = check("", &binding, Some(limits)).expect_err("invalid limits");
    assert!(matches!(err, Error::Limits(_)), "{err}");
    assert!(err.to_string().contains(field), "{err}");
}

#[test]
fn rust_callers_cannot_disable_numeric_checks_with_nonfinite_limits() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for axis in 0..3 {
            for end in 0..2 {
                let mut l = limits();
                let mut range = [-1.0, 1.0];
                range[end] = bad;
                match axis {
                    0 => l.x = Some(range),
                    1 => l.y = Some(range),
                    _ => l.z = Some(range),
                }
                refused(&l, ["x", "y", "z"][axis]);
            }
        }
        let mut l = limits();
        l.spindle_max = Some(bad);
        refused(&l, "spindle_max");
        let mut l = limits();
        l.feed_max = Some(bad);
        refused(&l, "feed_max");
    }
}

#[test]
fn direct_deserialization_does_not_bypass_validation_at_check_time() {
    for (text, field) in [
        (r#"{"units":"ft","source":"test"}"#, "units"),
        (r#"{"units":"mm","source":"test","x":[2,1]}"#, "x"),
        (r#"{"units":"mm","source":"test","y":[2,1]}"#, "y"),
        (r#"{"units":"mm","source":"test","z":[2,1]}"#, "z"),
        (
            r#"{"units":"mm","source":"test","spindle_max":-1}"#,
            "spindle_max",
        ),
        (
            r#"{"units":"mm","source":"test","feed_max":-1}"#,
            "feed_max",
        ),
    ] {
        let direct: Limits = serde_json::from_str(text).expect("deserializes");
        refused(&direct, field);
        assert!(Limits::from_json(text).is_err(), "{text}");
    }
}

#[test]
fn zero_limits_are_enforced_and_omitted_limits_remain_optional() {
    let binding = Binding::builtin("linuxcnc").expect("binding");
    let l = Limits::from_json(
        r#"{"units":"mm","source":"test","x":[0,0],"spindle_max":0,"feed_max":0}"#,
    )
    .expect("zero limits are valid");
    let program = "G21 G17 G90 G54 G94 G97\nS1 M3\nG0 X0 Y0 Z0\nG1 X1 F1\n";
    let report = check(program, &binding, Some(&l)).expect("check");
    for id in ["soft-limit", "spindle-max", "feed-max"] {
        assert!(report.findings.iter().any(|f| f.check == id), "{id}");
    }
    let optional = Limits::from_json(r#"{"units":"mm","source":"test"}"#).expect("optional");
    let report = check(program, &binding, Some(&optional)).expect("check");
    assert!(
        !report
            .findings
            .iter()
            .any(|f| ["soft-limit", "spindle-max", "feed-max"].contains(&f.check))
    );
}
