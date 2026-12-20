//! Browser API input checks for our own machine-limit format (CamCraftLabs#663).

use postcheck_web::report::check_json;

#[test]
fn negative_machine_maxima_return_an_input_error_without_a_report() {
    for field in ["spindle_max", "feed_max"] {
        let limits = format!(r#"{{"units":"mm","source":"test","{field}":-1}}"#);
        let answer: serde_json::Value =
            serde_json::from_str(&check_json("linuxcnc", &limits, "G21 G17 G90 G54\nG0 X0\n"))
                .expect("JSON response");
        assert_eq!(answer["ok"], false);
        assert!(
            answer["error"].as_str().is_some_and(|e| e.contains(field)),
            "{answer}"
        );
        assert!(answer.get("findings").is_none(), "{answer}");
    }
}
