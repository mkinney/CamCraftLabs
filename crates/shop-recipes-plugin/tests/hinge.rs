//! The hinge's geometry, checked by a second way of calculating it: areas by the outline, the
//! movement step by step, the bend rule by hand. The sizes are those that ci/design_check.py draws.
//! CamCraftLabs#1297.

use serde_json::{Value, json};
use shop_recipes_plugin::length::Unit;
use shop_recipes_plugin::things::{
    self,
    hinge::sizes::{HOLES, KNUCKLES, LIMITS, Sizes, Way},
    hinge::{bends, draw, sweep},
};
use std::f64::consts::PI;

/// The form values of each case, and those of its later change.
fn cases() -> Vec<(String, Value)> {
    let all: Value = serde_json::from_str(include_str!("../ci/design-cases.json")).expect("cases");
    let mut out = Vec::new();
    for c in all.as_array().expect("a list") {
        let name = c["name"].as_str().expect("name").to_string();
        out.push((name.clone(), c["form"].clone()));
        if let Some(changed) = c["changed_form"].as_object() {
            let mut form = c["form"].clone();
            for (k, v) in changed {
                form[k] = v.clone();
            }
            out.push((format!("{name}, changed"), form));
        }
    }
    out
}

fn read(form: &Value) -> Sizes {
    Sizes::read(form).unwrap_or_else(|r| panic!("{form}: {}: {}", r.field, r.reason))
}

fn refused(form: Value) -> (&'static str, String) {
    match Sizes::read(&form) {
        Ok(_) => panic!("{form} is not refused"),
        Err(r) => (r.field, r.reason),
    }
}

fn near(a: f64, b: f64, by: f64) -> bool {
    (a - b).abs() <= by * b.abs().max(1e-9)
}

/// The area inside an outline.
fn area(o: &[(f64, f64)]) -> f64 {
    let next = o.iter().cycle().skip(1);
    let twice: f64 = o.iter().zip(next).map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum();
    twice.abs() / 2.0
}

#[test]
fn the_cases_are_strips_from_1_to_5_mm_in_mm_and_inches_and_every_way() {
    let all: Vec<Sizes> = cases().iter().map(|(_, f)| read(f)).collect();
    for way in Way::ALL {
        let of: Vec<&Sizes> = all.iter().filter(|s| s.way == way).collect();
        assert!(!of.is_empty(), "{way:?}");
    }
    for unit in [Unit::Mm, Unit::Inch] {
        assert!(all.iter().filter(|s| s.unit == unit).count() >= 3);
    }
    let thin = all.iter().map(Sizes::t).fold(f64::INFINITY, f64::min);
    let thick = all.iter().map(Sizes::t).fold(0.0, f64::max);
    assert!(thin <= 1.0 && thick >= 5.0, "{thin} to {thick}");
}

#[test]
fn the_volume_of_a_leaf_is_its_outline_times_its_fingers() {
    for (name, form) in cases() {
        let s = read(&form);
        let mut section = area(&bends::section(&s));
        if s.way == Way::Milled {
            section -= PI * s.r() * s.r();
        }
        let bare = area(&bends::bare_leaf(&s));
        let holes = f64::from(s.holes) * PI / 4.0 * s.hole.mm.powi(2) * s.t();
        let (a, b, _) = s.volumes();
        let (fa, fb) = s.finger_widths();
        for (got, fingers) in [(a, fa), (b, fb)] {
            let want = bare * s.length.mm + (section - bare) * fingers - holes;
            assert!(near(got, want, 1e-3), "{name}: {got} and {want}");
        }
    }
}

#[test]
fn the_flat_pattern_holds_as_much_metal_as_the_leaf() {
    for (name, form) in cases() {
        let s = read(&form);
        if s.way == Way::Milled {
            continue;
        }
        let holes = f64::from(s.holes) * PI / 4.0 * s.hole.mm.powi(2) * s.t();
        let (a, b, _) = s.volumes();
        let (fa, fb) = s.finger_widths();
        let body = (s.width.mm - s.notch()) * s.length.mm;
        for (got, fingers) in [(a, fa), (b, fb)] {
            let flat = (body + s.finger() * fingers) * s.t() - holes;
            assert!(near(got, flat, 1e-9), "{name}: {got} and {flat}");
        }
        // The two blanks fit on the strip, and little of it is waste.
        assert!(
            a + b < s.stock() && s.waste() < 0.15,
            "{name}: {}",
            s.waste()
        );
    }
}

#[test]
fn the_leaves_turn_without_touching_and_the_parts_beside_each_other_keep_the_gap() {
    for (name, form) in cases() {
        let s = read(&form);
        for a in 0..=s.opening as u32 {
            let gap = sweep::gap_at(&s, f64::from(a));
            assert!(gap >= s.gap.mm - 0.005, "{name}: {gap} at {a}");
        }
        // The two finger widths and the gaps between them make up the length.
        let (fa, fb) = s.finger_widths();
        let gaps = f64::from(s.knuckles - 1) * s.gap.mm;
        assert!(near(fa + fb + gaps, s.length.mm, 1e-9), "{name}");
        let motion = draw::motion(&s);
        assert_eq!(motion.values.first(), Some(&0.0));
        assert_eq!(motion.values.last(), Some(&s.opening));
    }
}

#[test]
fn a_leaf_that_would_run_into_the_other_is_seen() {
    let mut s =
        read(&json!({"length": "60 mm", "width": "30 mm", "thickness": "2 mm", "pin": "5 mm"}));
    let limit = sweep::opens_to(&s);
    assert!((180.0..270.0).contains(&limit), "{limit}");
    assert!(sweep::gap_at(&s, limit + 5.0) < s.gap.mm);
    // Cut-outs made for a thinner strip are too shallow for this one.
    let leaf = bends::bare_leaf(&s);
    s.thickness.mm = 4.0;
    let thick = bends::section(&s);
    assert_eq!(
        sweep::distance(&thick, &bends::as_leaf_b(&leaf, 180.0)),
        0.0
    );
    // One outline inside the other is a collision too.
    let square = |r: f64| vec![(-r, -r), (r, -r), (r, r), (-r, r)];
    assert_eq!(sweep::distance(&square(1.0), &square(5.0)), 0.0);
    assert_eq!(sweep::distance(&square(5.0), &square(1.0)), 0.0);
}

#[test]
fn the_bend_rule_is_the_manuals() {
    let s = read(
        &json!({"length": "60 mm", "width": "30 mm", "thickness": "2 mm", "pin": "5 mm", "with_own_play": "0.2 mm"}),
    );
    // R 2.6, T 2, 270 degrees and asin(2.1 / 4.6) more = 297.165 degrees; on the middle line
    // 297.165 x pi / 180 x 3.6 = 18.672; by the manual (0.0173 x 2.6 + 0.0078 x 2) x 297.165 = 18.002.
    assert!(near(s.bent(), 18.672, 1e-4), "{}", s.bent());
    let less = s.finger() - s.finger_by_rule();
    assert!(near(less, 18.672 - 18.002, 5e-3), "{less}");
}

#[test]
fn a_bend_under_the_smallest_radius_is_refused_with_a_pin_that_works() {
    for m in &bends::MATERIALS {
        for t in [1.0, 1.5, 2.0, 3.0, 5.0] {
            let least = m.least_radius(t).expect("a radius");
            if 2.0 * least < 1.3 {
                continue; // The thinnest pin of the form is thick enough.
            }
            let form = |pin: f64| {
                json!({"length": "150 mm", "width": "80 mm", "material": m.id, "with_own_gap": 0.3,
                       "thickness": t, "pin": pin, "with_own_play": 0.1, "with_own_knuckles": 3})
            };
            let (field, reason) = refused(form(2.0 * least - 0.2));
            assert_eq!(field, "pin", "{reason}");
            let named = reason
                .split("Take a pin of ")
                .nth(1)
                .and_then(|r| r.split(' ').next());
            let pin: f64 = named.and_then(|p| p.parse().ok()).expect("a pin");
            assert!(read(&form(pin)).r() >= least - 1e-9, "{} {t}", m.id);
            // A milled eye is not bent.
            let mut milled = form(2.0 * least - 0.2);
            milled["how"] = json!("milled");
            assert!(Sizes::read(&milled).is_ok());
        }
    }
    let at = |id, t| bends::material(id).and_then(|m| m.least_radius(t));
    assert_eq!(at("aluminium-5754", 1.0), Some(0.5));
    assert_eq!(
        at("aluminium-5754", 1.5),
        Some(1.5),
        "the larger value at the step"
    );
    assert_eq!(at("mild-steel", 6.1), None);
}

#[test]
fn wrong_sizes_are_refused_at_their_field() {
    let base = json!({"length": "60 mm", "width": "30 mm", "thickness": "2 mm", "pin": "5 mm"});
    let with = |more: Value| {
        let mut form = base.clone();
        for (k, v) in more.as_object().expect("an object") {
            form[k] = v.clone();
        }
        refused(form)
    };
    for (more, field, words) in [
        (json!({"length": ""}), "length", "Type this size"),
        (json!({"length": "long"}), "length", "is not a length"),
        (json!({"length": "2 m"}), "length", "is not a length"),
        (json!({"thickness": "9 mm"}), "thickness", "1 mm to 5 mm"),
        (json!({"pin": "1 in"}), "pin", "in to 0.708 in"),
        (json!({"with_own_knuckles": 4}), "with_own_knuckles", "odd"),
        (
            json!({"length": "25 mm", "with_own_knuckles": 15}),
            "with_own_knuckles",
            "fewer",
        ),
        (json!({"with_holes": 1.5}), "with_holes", "whole number"),
        (json!({"with_holes": 10}), "with_holes", "too near"),
        (json!({"width": "12 mm"}), "width", "wide or wider"),
        (json!({"opening": 260}), "opening", "Type that angle"),
        (json!({"opening": 10}), "opening", "30 to 270"),
        (
            json!({"with_own_gap": "2.9 mm"}),
            "with_own_gap",
            "smaller gap",
        ),
        (
            json!({"how": "milled", "width": "40 mm", "thickness": "5 mm", "pin": "1 mm", "with_own_gap": "1.5 mm"}),
            "pin",
            "thicker pin",
        ),
        (json!({"how": "cast"}), "how", "not one of"),
        (json!({"material": "wood"}), "material", "not one of"),
    ] {
        let (got, reason) = with(more.clone());
        assert_eq!(got, field, "{more}: {reason}");
        assert!(reason.contains(words), "{more}: {reason}");
        assert!(!reason.contains('{'), "{reason}");
    }
}

/// The size that stands in `reason` after `before`, with its unit, as a person would type it.
fn named(reason: &str, before: &str) -> Option<String> {
    let mut words = reason.split(before).nth(1)?.split(' ');
    Some(format!("{} {}", words.next()?, words.next()?))
}

#[test]
fn a_size_that_a_refusal_names_is_accepted_as_it_is_printed() {
    let mut seen = 0;
    for how in ["rolled", "welded", "riveted", "milled"] {
        for unit in ["mm", "in"] {
            for step in 0..15 {
                // Thicknesses and pins that are on no round step of the page.
                let t = 1.0 + f64::from(step) * 0.2637;
                let (t, pin) = if unit == "mm" {
                    (t, 2.3 * t)
                } else {
                    (t / 25.4, 2.3 * t / 25.4)
                };
                for field in ["width", "pin"] {
                    let mut form = json!({"how": how, "length": "200 mm", "width": "100 mm",
                        "thickness": format!("{t:.4} {unit}"), "pin": format!("{pin:.4} {unit}")});
                    form[field] = json!(if field == "width" { "5 mm" } else { "1 mm" });
                    let Err(r) = Sizes::read(&form) else { continue };
                    let before = if field == "width" {
                        "Make it "
                    } else {
                        "Take a pin of "
                    };
                    let Some(size) = named(&r.reason, before) else {
                        continue;
                    };
                    seen += 1;
                    form[field] = json!(size);
                    if let Err(again) = Sizes::read(&form) {
                        assert_ne!(again.field, field, "{form}: {}", again.reason);
                    }
                }
            }
        }
    }
    assert!(seen > 150, "{seen}");
    // The ends of a range too: 18 mm is 0.7087 in, and 0.709 in is more.
    for (field, low, high) in LIMITS {
        let form = |typed: &str| {
            let mut form =
                json!({"length": "3 in", "width": "2 in", "thickness": "0.1 in", "pin": "0.3 in"});
            form[field] = json!(typed);
            form
        };
        let (_, reason) = refused(form("99 in"));
        let least = named(&reason, "tested for: ").expect("a least size");
        let most = named(&reason, " to ")
            .expect("a largest size")
            .replace("in.", "in");
        for typed in [least, most] {
            if let Err(r) = Sizes::read(&form(&typed)) {
                assert!(
                    !r.reason.contains("tested for"),
                    "{low} {high} {typed}: {}",
                    r.reason
                );
            }
        }
    }
}

#[test]
fn every_limit_of_the_form_is_a_size_that_is_drawn() {
    let all: Vec<Sizes> = cases().iter().map(|(_, f)| read(f)).collect();
    for (field, low, high) in LIMITS {
        let of = |s: &Sizes| match field {
            "length" => s.length.mm,
            "width" => s.width.mm,
            "thickness" => s.thickness.mm,
            "pin" => s.pin.mm,
            "with_own_play" => s.play.mm,
            "with_own_gap" => s.gap.mm,
            _ => s.hole.mm,
        };
        for limit in [low, high] {
            assert!(
                all.iter().any(|s| near(of(s), limit, 1e-9)),
                "{field}: {limit}"
            );
        }
    }
    assert!(all.iter().any(|s| s.holes == HOLES) && all.iter().any(|s| s.knuckles == KNUCKLES.1));
}

#[test]
fn a_page_warns_of_the_work_that_its_steps_ask_for() {
    let hinge = things::find("hinge").expect("the hinge");
    for how in Way::ALL {
        for holes in [0, 2] {
            for m in &bends::MATERIALS {
                let form = json!({"how": how.id(), "material": m.id, "with_holes": holes,
                    "length": "60 mm", "width": "40 mm", "thickness": "2 mm", "pin": "8 mm"});
                let recipe = (hinge.plan)(&form).expect("a plan").recipe;
                let dangers = recipe.dangers.join(" ");
                let steps: Vec<String> = recipe
                    .steps
                    .iter()
                    .map(|s| format!("{} {}", s.title, s.text))
                    .collect();
                let steps = steps.join(" ");
                let drills = steps.contains("Drill ") || steps.contains("Mill ");
                assert_eq!(
                    dangers.contains("Clamp the metal down before you drill"),
                    drills,
                    "{form}"
                );
                assert_eq!(
                    drills,
                    holes > 0 || matches!(how, Way::Riveted | Way::Milled),
                    "{form}"
                );
                let weld = steps.contains("Weld ");
                assert_eq!(dangers.contains("can cause lung cancer"), weld, "{form}");
                assert_eq!(
                    dangers.contains("chromium"),
                    weld && m.id == "stainless",
                    "{form}"
                );
                assert_eq!(
                    dangers.contains("fume fever"),
                    weld && ["brass", "copper"].contains(&m.id),
                    "{form}"
                );
                // It asks for a trial piece only when a step makes one.
                assert_eq!(
                    recipe.made.contains("trial piece"),
                    steps.contains("trial piece"),
                    "{form}"
                );
            }
        }
    }
}

#[test]
fn the_pin_of_a_tight_bend_leaves_room_for_the_tab_too() {
    let mut form = json!({"how": "welded", "length": "100 mm", "width": "60 mm", "thickness": "2 mm",
        "pin": "2 mm", "with_own_gap": "2.5 mm"});
    let (field, reason) = refused(form.clone());
    assert_eq!(field, "pin", "{reason}");
    form["pin"] = json!(named(&reason, "Take a pin of ").expect("a pin"));
    read(&form);
}
