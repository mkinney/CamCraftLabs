//! A fix writes a number over a size only when that size is proven to be plain numbers
//! (CamCraftLabs#1669, driven.rs). The same through SolidCraft headless:
//! sequence-tests/driven-*.json. Original tests; what SolidCraft reads in each text is from its
//! public source, v0.78.0 (`crates/doc/src/expr.rs`).

use machinability_plugin::driven::plain_radius;
use serde_json::{Value, json};

fn fillet(radius: Value) -> Value {
    json!({"type": "fillet", "definition": {"radius": radius}})
}

/// The texts of `all` that are refused (`true`) or taken for plain sizes (`false`).
fn those(all: &[&'static str], refused: bool) -> Vec<&'static str> {
    all.iter()
        .copied()
        .filter(|text| plain_radius(&fillet(json!(text)), "Fillet1").is_err() == refused)
        .collect()
}

#[test]
fn plain_numbers_with_a_length_unit_may_be_replaced() {
    let plain = [
        "7",
        " 7.5 ",
        ".5",
        "7.",
        "7mm",
        "7 mm",
        "-(-7) mm",
        "0.25 in",
        "1/4 in",
        "2 1/8 in",
        "(1 + 2) mm",
        "2 * 3 mm",
        "10 mm - 3 mm",
        "1e3",
        "1e-3 in",
        "1.5E+1mm",
        // Every length unit of SolidCraft's table, and its second spelling of the micrometre.
        "1 cm",
        "0.007 m",
        "7000 um",
        "5 \u{b5}m",
        "5 \u{3bc}m",
        "1 inch",
        "0.02 ft",
        "0.01 yd",
        "0.000007 km",
        "125 mil",
        "7000000 nm",
        "1/4\"",
        "1/4\u{2033}",
        "1'",
        "1\u{2032}",
        "1' 3\"",
        // Full-width digits, as Japanese, Chinese and Korean keyboards type them.
        "\u{ff15} mm",
        "\u{ff11}\u{ff12}.\u{ff15}mm",
        "1e\u{ff13}",
    ];
    assert_eq!(those(&plain, true), Vec::<&str>::new());
}

#[test]
fn everything_else_may_hang_on_a_parameter() {
    let driven = [
        "edgeSize",
        "_r",
        "edgeSize / 2",
        "2 * edgeSize",
        "2 edgeSize",
        "7 mm + gap",
        "sqrt(2) * 3 mm",
        "pi * 2 mm",
        "m",
        "2 * m",
        "mm",
        "Größe",
        "e",
        "3 * e1",
        "4 parsec",
        // `dm` is no unit of SolidCraft, so it is a legal name of a parameter.
        "2 dm",
        "2dm",
        "0.5 dm + 1 mm",
        // An exponent touches its digits; these are 2 x and 0.5 x a parameter.
        "2 e3",
        "(2) e3",
        "(2)e3",
        "0.5 E1",
        "2 e-3",
        "2e",
        "1e3e4",
        // A unit is a whole word, in small letters.
        "2 mm3",
        "2 mm_",
        "2 MM",
        "2 mm\u{b2}",
        "2 \u{ff4d}\u{ff4d}",
        "2 deg",
        "2 kg",
        // Nothing that is not on the list, whatever SolidCraft makes of it.
        "r = 4 mm",
        "=4 mm",
        "2^3 mm",
        "7 % 4",
        "2,5 mm",
        "1.2.3",
        ".",
        "p1.x",
        "3 mm.x",
        "\u{b2}",
        "\u{663}",
        "7 #",
        "",
        " ",
        "()",
    ];
    assert_eq!(those(&driven, false), Vec::<&str>::new());
}

#[test]
fn a_radius_that_is_no_text_is_plain_only_as_a_number() {
    assert_eq!(plain_radius(&fillet(json!(4.0)), "Fillet1"), Ok(()));
    for radius in [Value::Null, json!(["4"]), json!({"value": "r"})] {
        assert!(
            plain_radius(&fillet(radius.clone()), "Fillet1").is_err(),
            "{radius}"
        );
    }
}

/// The words hold for a size that a parameter drives and for one that the plugin cannot read.
#[test]
fn a_refusal_names_the_expression_and_says_what_may_be() {
    for radius in ["pocketR / 2", "2^3 mm"] {
        let why = plain_radius(&fillet(json!(radius)), "Fillet1")
            .err()
            .unwrap_or_default();
        assert_eq!(
            why,
            format!(
                "the radius of the Fillet feature \"Fillet1\" is the expression \"{radius}\"; \
                 the size may depend on a parameter, so no number is written over it; \
                 change it in Parameters"
            )
        );
    }
}
