//! The bubble estimate of silicones and casting resins (CamCraftLabs#961), with answers worked by
//! hand. Provenance: our own tests.

use mold::bubbles::{Liquid, degassed, estimate, gap_under, in_open_air};
use mold::bubbles_cli::run;

fn cli(line: &str) -> Result<String, String> {
    let args: Vec<String> = line.split_whitespace().map(String::from).collect();
    run(&args)
}

fn near(got: f64, want: f64) {
    assert!((got / want - 1.0).abs() < 0.002, "{got} is not {want}");
}

/// Mold Star 30: 12.5 Pa s, 1120 kg/m3, 45 min = 2700 s, 50 mm. By hand:
/// d^2 = 18 x 12.5 x 0.05 / (1120 x 9.80665 x 2700) = 11.25 / 29655310 = 3.7936e-7 m2.
#[test]
fn the_bubble_of_a_silicone_is_the_one_worked_by_hand() {
    let liquid = Liquid {
        viscosity_cp: 12500.0,
        pot_life_min: 45.0,
        density_g_cm3: 1.12,
    };
    let e = estimate(&liquid, 50.0).expect("slow");
    near(e.leaves_over_mm, 0.6159);
    // A free surface has 12 for 18: sqrt(2/3) of it. A gap has the 12 too.
    near(e.stays_under_mm, 0.5029);
    near(e.gap_mm, 0.5029);
    // Four times the depth, or a quarter of the time: twice the size.
    near(
        estimate(&liquid, 200.0).expect("slow").leaves_over_mm,
        1.2318,
    );
}

/// From the cited laws and not from 18 and 12: at the speed that just crosses the depth in the pot
/// life, the drag (6 pi mu R u, or 4 pi mu R u on a clean bubble) carries the lift of the sphere,
/// and the plates' speed profile g y (w - y) / (2 nu), summed over the gap, has that speed as mean.
#[test]
fn the_sizes_balance_the_drag_and_the_flow_of_the_sources() {
    use std::f64::consts::PI;
    let (mu, rho, g, speed) = (12.5, 1120.0, 9.80665, 0.05 / 2700.0);
    let liquid = Liquid {
        viscosity_cp: 12500.0,
        pot_life_min: 45.0,
        density_g_cm3: 1.12,
    };
    let e = estimate(&liquid, 50.0).expect("slow");
    for (mm, factor) in [(e.leaves_over_mm, 6.0), (e.stays_under_mm, 4.0)] {
        let r = mm / 2000.0;
        near(
            factor * PI * mu * r * speed,
            4.0 / 3.0 * PI * r.powi(3) * rho * g,
        );
    }
    let (w, n) = (e.gap_mm / 1000.0, 1000);
    let at = |i: i32| w * (f64::from(i) + 0.5) / f64::from(n);
    let sum: f64 = (0..n)
        .map(|i| g * rho * at(i) * (w - at(i)) / (2.0 * mu))
        .sum();
    near(sum / f64::from(n), speed);
}

#[test]
fn a_liquid_like_water_is_refused() {
    let water = Liquid {
        viscosity_cp: 1.0,
        pot_life_min: 1.0,
        density_g_cm3: 1.0,
    };
    assert_eq!(estimate(&water, 1000.0), None);
    let e = cli("--depth 1000 --viscosity 1 --pot-life 1 --density 1").expect_err("too thin");
    assert!(e.contains("too fast"), "{e}");
}

/// At seven atmospheres above the open air the volume is an eighth, so the diameter is a half.
#[test]
fn a_bubble_under_pressure_is_larger_in_open_air() {
    near(in_open_air(0.5, 7.0 * 1.01325), 1.0);
    near(in_open_air(0.5, 0.0), 0.5);
    let text = cli("--silicone mold-star-30 --depth 50 --pressure 7.09275").expect("runs");
    assert!(
        text.contains("are 1.01 mm and 1.23 mm in open air"),
        "{text}"
    );
    // Half as wide, and the text says what pressure does and does not do.
    assert!(text.contains("0.50 times as wide"), "{text}");
    assert!(
        text.contains("does not help bubbles out") && text.contains("dissolve"),
        "{text}"
    );
    let json = cli("--silicone mold-star-30 --depth 50 --pressure 7.09275 --format json");
    let v: serde_json::Value = serde_json::from_str(&json.expect("runs")).expect("json");
    near(
        v["open_air_leaves_over_mm"].as_f64().expect("number"),
        1.2318,
    );
    near(
        v["open_air_stays_under_mm"].as_f64().expect("number"),
        1.0058,
    );
}

#[test]
fn the_table_gives_the_values_with_their_page() {
    let text = cli("--silicone mold-star-30 --depth 50").expect("runs");
    for want in [
        "Mold Star 30",
        "12500 cP, pot life 45 min, 1.12 g/cm3",
        "PDF p. 1",
        "smaller than about 0.50 mm",
        "larger than about 0.62 mm",
        // The width is for this gap only: liquid that stands over a gap pushes too.
        "gap that starts at the surface of the liquid and is narrower than about 0.50 mm",
        "a narrower gap fills",
        "rough guide and not as a limit",
        // What the estimate leaves out, each the right way round.
        "about a fifth larger",
        "thicker for the bubble than its data sheet says",
        "small pits on a casting",
    ] {
        assert!(text.contains(want), "no {want:?} in {text}");
    }
    assert!(!text.contains("above the atmosphere") && !text.contains('{'));
    // The fast grade keeps larger bubbles: sqrt(45 x 1.12 / (6 x 1.18)) = 2.668 times.
    let fast = cli("--silicone mold-star-16-fast --depth 50").expect("runs");
    assert!(fast.contains("larger than about 1.64 mm"), "{fast}");
}

/// The BBDINO 30A of the issue: the label gives the time and a density, and no viscosity.
#[test]
fn a_missing_value_is_named_and_can_be_typed() {
    let e = cli("--depth 50 --pot-life 30 --density 1.08").expect_err("no viscosity");
    assert!(e.contains("Give --viscosity"), "{e}");
    assert!(!e.contains("--pot-life") && !e.contains("--density"), "{e}");
    // The row of the whole Mold Star family has a pot life only.
    let e = cli("--silicone mold-star --depth 50").expect_err("a family");
    assert!(e.contains("Give --viscosity, --density"), "{e}");
    // A typed value goes before the table's, and both sources are named.
    let text = cli("--silicone mold-star-30 --pot-life 20 --depth 50").expect("runs");
    assert!(
        text.contains("pot life 20 min") && text.contains("your value"),
        "{text}"
    );
    assert!(text.contains("PDF p. 1"), "{text}");
}

#[test]
fn json_has_the_numbers_and_a_wrong_option_is_an_error() {
    let text = cli("--silicone mold-star-30 --depth 50 --format json").expect("runs");
    let v: serde_json::Value = serde_json::from_str(&text).expect("json");
    near(v["leaves_over_mm"].as_f64().expect("number"), 0.6159);
    assert_eq!(v["viscosity_cp"], 12500.0);
    for wrong in [
        "",
        "--silicone mold-star-30",
        "--silicone nope --depth 50",
        "--silicone mold-star-30 --depth 0",
        "--silicone mold-star-30 --depth nan",
        "--silicone mold-star-30 --depth 50 --pressure -1",
        "--silicone mold-star-30 --depth 50 --format xml",
        "--silicone mold-star-30 --depth 50 part.step",
    ] {
        let e = cli(wrong).expect_err(wrong);
        assert!(!e.is_empty() && !e.contains('{'), "{wrong}: {e}");
    }
}

const MOLD_STAR_30: Liquid = Liquid {
    viscosity_cp: 12500.0,
    pot_life_min: 45.0,
    density_g_cm3: 1.12,
};

/// A gap of 40 mm under 10 mm of Mold Star 30. By hand: the way that counts is
/// 40 - 10 ln(1 + 40/10) = 40 - 16.094 = 23.906 mm for 50 mm, so the width is
/// 0.5029 x sqrt(23.906 / 50) = 0.3477 mm. With nothing over it, 0.5029 x sqrt(40 / 50) = 0.4498.
#[test]
fn liquid_over_a_gap_fills_a_narrower_one() {
    near(
        gap_under(&MOLD_STAR_30, 40.0, 10.0).expect("a width"),
        0.3477,
    );
    near(
        gap_under(&MOLD_STAR_30, 40.0, 0.0).expect("a width"),
        0.4498,
    );
    near(
        gap_under(&MOLD_STAR_30, 50.0, 0.0).expect("a width"),
        0.5029,
    );
    assert_eq!(gap_under(&MOLD_STAR_30, 40.0, -1.0), None);
    let text = cli("--silicone mold-star-30 --depth 50 --over 10").expect("runs");
    assert!(
        text.contains("With 10 mm of liquid over its top, a gap of 40 mm")
            && text.contains("wider than about 0.35 mm"),
        "{text}"
    );
    let e = cli("--silicone mold-star-30 --depth 50 --over 50").expect_err("no gap left");
    assert!(e.contains("--over"), "{e}");
}

/// From the flow and not from the closed form: the front at the depth x is pushed by the liquid
/// in the gap and by the layer over it, so it moves at k (1 + over / x). Stepped through the pot
/// life with the width of the answer, it ends at the gap's length.
#[test]
fn the_front_under_a_layer_reaches_the_end_of_the_gap_in_the_pot_life() {
    let (mu, rho, g) = (12.5, 1120.0, 9.80665);
    let (length, over, seconds) = (0.04, 0.01, 2700.0);
    let w = gap_under(&MOLD_STAR_30, 40.0, 10.0).expect("a width") / 1000.0;
    let k = g * w * w * rho / (12.0 * mu);
    // Midpoint steps in x: dt = dx / (k (1 + over / x)).
    let n = 200_000;
    let dx = length / f64::from(n);
    let time: f64 = (0..n)
        .map(|i| {
            let x = (f64::from(i) + 0.5) * dx;
            dx / (k * (1.0 + over / x))
        })
        .sum();
    near(time, seconds);
}

/// Mold Star 30, 50 mm deep, 5 min at 30 mbar. By hand: at that pressure the bubble that crosses
/// in 5 min is 0.6159 x sqrt(45 / 5) = 1.8477 mm. It is (1013.25 / 30)^(1/3) = 3.232 times as wide
/// as in open air, where it is 1.8477 / 3.232 = 0.5716 mm.
#[test]
fn a_vacuum_takes_out_bubbles_that_are_small_in_open_air() {
    let d = degassed(&MOLD_STAR_30, 50.0, 5.0, 30.0).expect("a vacuum");
    near(d.wider, 3.2324);
    near(d.leaves_over_mm, 0.5716);
    // No vacuum at all: the bubble of 5 min in open air.
    near(
        degassed(&MOLD_STAR_30, 50.0, 5.0, 1013.25)
            .expect("open")
            .leaves_over_mm,
        1.8477,
    );
    for wrong in [0.0, -5.0, 1100.0, f64::NAN] {
        assert_eq!(degassed(&MOLD_STAR_30, 50.0, 5.0, wrong), None, "{wrong}");
    }
    let line = "--silicone mold-star-30 --depth 50 --vacuum 30 --vacuum-time 5";
    let text = cli(line).expect("runs");
    assert!(
        text.contains("3.23 times as wide")
            && text.contains("larger than about 0.57 mm in open air"),
        "{text}"
    );
    let e = cli("--silicone mold-star-30 --depth 50 --vacuum 30").expect_err("no time");
    assert!(e.contains("--vacuum-time"), "{e}");
    let e = cli("--silicone mold-star-30 --depth 50 --vacuum 2000 --vacuum-time 5");
    assert!(e.expect_err("over the atmosphere").contains("1013"));
}

/// A vacuum that is asked for longer than the pot life works no longer than the pot life: 300 min
/// on a liquid of 3 min is answered as 3 min, in the bubble size and in the time that is said.
#[test]
fn a_vacuum_lasts_no_longer_than_the_pot_life() {
    let ask = |min: u32| {
        let line = format!(
            "--viscosity 12500 --pot-life 3 --density 1.12 --depth 50 --vacuum 30 \
             --vacuum-time {min} --format json"
        );
        let v: serde_json::Value = serde_json::from_str(&cli(&line).expect("runs")).expect("json");
        v
    };
    let (long, short) = (ask(300), ask(3));
    assert_eq!(long["degassed"], short["degassed"]);
    assert_eq!(long["vacuum_min"], 3.0);
}

/// A thin urethane resin must be answered, not refused: 80 cP, 3 min, 1.05 g/cm3, 50 mm. By hand:
/// d^2 = 18 x 0.08 x 0.05 / (1050 x 9.80665 x 180) = 0.072 / 1853457 = 3.8846e-8 m2, so 0.1971 mm,
/// and 0.1609 mm with 12. Its Reynolds number is 1050 x 2.778e-4 x 1.971e-4 / 0.08 = 7e-4.
#[test]
fn a_thin_resin_is_answered() {
    let resin = Liquid {
        viscosity_cp: 80.0,
        pot_life_min: 3.0,
        density_g_cm3: 1.05,
    };
    let e = estimate(&resin, 50.0).expect("slow enough");
    near(e.leaves_over_mm, 0.1971);
    near(e.stays_under_mm, 0.1609);
}
