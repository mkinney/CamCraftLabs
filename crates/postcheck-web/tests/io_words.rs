//! Browser-facing I/O findings and coverage from the checker's ncfacts bindings (CamCraftLabs#663).

use postcheck_web::report::check_json;
use serde_json::{Value, json};

#[test]
fn missing_io_words_reach_the_page_with_lines_and_citations() {
    let r: Value =
        serde_json::from_str(&check_json("linuxcnc", "", "M64\nM68 E0\n")).expect("json");
    assert_eq!(r["errors"], 2);
    assert_eq!(r["findings"][0]["check"], "io-words");
    assert_eq!(r["findings"][0]["line"], 1);
    assert_eq!(r["findings"][0]["block"], "M64");
    assert_eq!(r["findings"][0]["cite"]["page"], 982);
    assert_eq!(r["findings"][1]["cite"]["page"], 984);
    let uncovered: Value =
        serde_json::from_str(&check_json("haas-ngc-mill", "", "M64")).expect("json");
    assert!(
        uncovered["no_fact"]
            .as_array()
            .expect("categories")
            .contains(&json!("I/O words (M62 to M68)"))
    );
}
