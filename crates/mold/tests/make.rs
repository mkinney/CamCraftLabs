//! `mold make` (CamCraftLabs#234): each mold piece is sized from its rule and the machine, and
//! the script uses only the SolidCraft commands of section 6.1 of the research file.

mod make_common;

use make_common::{CASES, made, part, scripts, settings};
use mold::make::make;
use mold::make_feed::Seat;
use mold::make_script::COMMANDS;
use mold::rules::rules;
use mold::shape::Shape;
use serde_json::Value;

const IN: f64 = 25.4;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-3
}

fn cuts<'a>(m: &'a mold::make::Made, rule: &str) -> Vec<&'a Shape> {
    m.plan
        .cuts
        .iter()
        .filter(|c| c.rule == rule)
        .map(|c| &c.shape)
        .collect()
}

#[test]
fn the_script_uses_only_the_commands_of_section_6_1_of_the_research_file() {
    let research = std::fs::read_to_string(format!(
        "{}/../../docs/decisions/226-mold-research.md",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("research file");
    let start = research.find("#### 6.1").expect("section 6.1");
    let end = research.find("#### 6.2").expect("section 6.2");
    let section = &research[start..end];
    for c in COMMANDS {
        assert!(
            section.contains(&format!("`{c}`")),
            "{c} is not in section 6.1"
        );
    }
    for (_, p, machine, material, draft) in CASES {
        let m = made(p, machine, material, draft);
        let (mold, part_s) = scripts(&m, draft);
        for s in [&mold, &part_s] {
            for c in s["commands"].as_array().expect("commands") {
                let name = c["command"].as_str().unwrap_or("");
                assert!(COMMANDS.contains(&name), "{p}: {name}");
                assert!(c["params"].is_object(), "{p}: {name}");
            }
        }
        let names: Vec<&str> = mold["commands"]
            .as_array()
            .expect("commands")
            .iter()
            .filter_map(|c| c["command"].as_str())
            .collect();
        assert_eq!(
            names.last(),
            Some(&"solid.split_body"),
            "{p}: ends with the split"
        );
        assert!(
            !mold["note"].as_str().unwrap_or("").contains('/'),
            "{p}: no folder in the note"
        );
    }
}

#[test]
fn the_cavity_is_the_part_scaled_by_the_middle_of_the_material_shrinkage() {
    let m = made("clean", "morgan-g100t", "pp", false);
    // PP shrinks 1.0-2.5 % (materials.json, Rees and Catoen pp. 216, 218).
    assert!(close(m.plan.shrink_pct, 1.75) && close(m.plan.factor, 1.0175));
    let (mold_s, part_s) = scripts(&m, false);
    for s in [&mold_s, &part_s] {
        let scale = &s["commands"][0];
        assert_eq!(scale["command"], "solid.scale");
        assert_eq!(scale["params"]["bodies"][0], "clean");
        assert_eq!(scale["params"]["factor"], 1.0175);
    }
    // The scale is about the middle of the part's footprint on the parting plane.
    let (lo, hi) = part("clean").bbox();
    assert!(close(m.plan.origin[0], (lo[0] + hi[0]) / 2.0) && close(m.plan.origin[2], lo[2]));
    let mut s = settings("clean", "morgan-g100t", "pp", false);
    s.shrink_pct = Some(2.5);
    let own = make("clean.brep.json", &part("clean"), &s).expect("make");
    assert!(close(own.plan.factor, 1.025));
    s.shrink_pct = Some(-1.0);
    assert!(make("clean.brep.json", &part("clean"), &s).is_err());
}

#[test]
fn the_draft_step_comes_before_the_scale_only_when_asked() {
    let m = made("draft", "tormach", "abs", true);
    let (mold_s, part_s) = scripts(&m, true);
    for s in [&mold_s, &part_s] {
        let c = s["commands"].as_array().expect("commands");
        assert_eq!(c[0]["command"], "solid.draft");
        let first_scale = c.iter().position(|x| x["command"] == "solid.scale");
        let last_draft = c.iter().rposition(|x| x["command"] == "solid.draft");
        assert!(last_draft < first_scale);
    }
    let (plain, _) = scripts(&m, false);
    assert_eq!(plain["commands"][0]["command"], "solid.scale");
}

#[test]
fn sprue_and_nozzle_seat_follow_the_machine() {
    let r = rules().expect("rules");
    // Morgan G-100T: sprue 7/32 in at the nozzle, ball seat of the 1/2 in nozzle radius + 1 mm,
    // 3/32 in deep (Morgan manual p. 31; MOLD-SPRUE).
    let m = made("clean", "morgan-g100t", "pp", false);
    assert!(close(m.plan.sprue.entry_mm, 7.0 / 32.0 * IN));
    assert_eq!(
        m.plan.sprue.seat,
        Seat::Ball {
            radius: 0.5 * IN + r.limit("MOLD-SPRUE", "seat_over_nozzle_mm").expect("limit"),
            depth: 3.0 / 32.0 * IN
        }
    );
    assert!(close(m.plan.sprue.taper_per_side_deg, 1.2));
    assert_eq!(cuts(&m, "MOLD-SPRUE").len(), 2);
    // Tormach: a 90 deg countersink 0.300 in deep, sprue 0.200 in (Tormach manual p. 23).
    let t = made("draft", "tormach", "abs", false);
    assert_eq!(
        t.plan.sprue.seat,
        Seat::Countersink {
            half_angle_deg: 45.0,
            depth: 0.3 * IN
        }
    );
    assert!(close(t.plan.sprue.entry_mm, 0.2 * IN));
    // PIM-Shooter: no seat, the nozzle tip enters a 1/4 in sprue (PIM manual p. 6).
    let p = made("boss", "pim-150a", "ps", false);
    assert_eq!(p.plan.sprue.seat, Seat::None);
    assert!(close(p.plan.sprue.entry_mm, 0.25 * IN));
    assert_eq!(cuts(&p, "MOLD-SPRUE").len(), 1);
    // A machine whose data gives no seat is refused by its name, and the refusal names the
    // machines that have a known seat (CamCraftLabs#1503); no file, field or id is in it.
    let s = settings("clean", "galomb-b100", "pp", false);
    let e = make("clean.brep.json", &part("clean"), &s).expect_err("no seat");
    assert!(e.contains("Galomb B-100 has no known nozzle seat"), "{e}");
    assert!(
        !e.contains("galomb-b100") && !e.contains("machines.json"),
        "{e}"
    );
    let s = settings("clean", "no-such-machine", "pp", false);
    assert!(make("clean.brep.json", &part("clean"), &s).is_err());
}

#[test]
fn runner_well_gate_and_vents_follow_their_rules() {
    let m = made("clean", "morgan-g100t", "pp", false);
    // Runner under 3 in, PP: 0.062 in (Bryce vol. III p. 97); the well one diameter long (Jones p. 349).
    assert!(close(m.plan.runner_mm, 0.062 * IN));
    let Shape::Cylinder {
        base,
        radius,
        height,
        axis,
    } = *cuts(&m, "MOLD-RUNNER")[0]
    else {
        panic!("runner")
    };
    assert_eq!(axis, [1.0, 0.0, 0.0]);
    assert!(close(radius * 2.0, m.plan.runner_mm) && close(base[2], m.plan.parting));
    let sprue_x = match cuts(&m, "MOLD-SPRUE")[0] {
        Shape::Frustum { base, .. } => base[0],
        _ => panic!("sprue"),
    };
    assert!(close(sprue_x - base[0], m.plan.runner_mm), "the well");
    assert!(height > m.plan.runner_mm);
    // Gate: PP flows easily, 0.4 x the 3 mm wall; width 2-10 x the depth; land 1 mm (Bryce p. 108).
    let [gd, gw, land] = m.plan.gate;
    assert!(close(gd, 1.2) && gw >= 2.0 * gd - 1e-9 && gw <= 10.0 * gd + 1e-9 && close(land, 1.0));
    // ABS is stiff: 0.9 x the wall.
    let a = made("draft", "tormach", "abs", false);
    assert!(close(a.plan.gate[0], 0.9 * 2.0), "{:?}", a.plan.gate);
    // Vents: 0.001 in at the cavity and 0.002 in at the runner for PP (Bryce p. 117).
    let depth = |piece: &str| {
        m.plan
            .cuts
            .iter()
            .find(|c| c.piece == piece)
            .map(|c| match c.shape {
                Shape::Box { min, max } => max[2] - min[2],
                _ => 0.0,
            })
            .expect(piece)
    };
    assert!(close(depth("Cavity vent land"), 0.001 * IN));
    assert!(close(depth("Runner vent land"), 0.002 * IN));
    assert!(close(depth("Cavity vent relief"), 0.022 * IN));
    let b = m.plan.block_max[0];
    let reaches = m.plan.cuts.iter().any(|c| {
        c.piece == "Cavity vent relief" && matches!(c.shape, Shape::Box { max, .. } if max[0] > b)
    });
    assert!(reaches, "the relief runs out of the block");
}

#[test]
fn ejectors_dowels_and_block_follow_their_rules() {
    let m = made("boss", "pim-150a", "ps", false);
    assert!(!m.plan.pins.is_empty());
    for p in &m.plan.pins {
        assert!((1.5..=25.0).contains(&p.diameter), "{p:?}");
        assert!(p.at[2] > m.plan.parting);
    }
    let dowels = cuts(&m, "MOLD-ALIGN");
    assert_eq!(dowels.len(), 2);
    let centres: Vec<[f64; 2]> = dowels
        .iter()
        .map(|d| match d {
            Shape::Cylinder { base, radius, .. } => {
                assert!(close(*radius * 2.0, 0.25 * IN));
                [base[0], base[1]]
            }
            _ => panic!("dowel"),
        })
        .collect();
    let (lo, hi) = (m.plan.block_min, m.plan.block_max);
    let mid = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
    // Not at mirror points: the halves close one way only.
    let mirrored = [2.0 * mid[0] - centres[0][0], 2.0 * mid[1] - centres[0][1]];
    assert!((mirrored[0] - centres[1][0]).hypot(mirrored[1] - centres[1][1]) > 1.0);
    // Steel round the cavity: at least 1.5 x the depth, and 1 in on the Morgan press (mHUB).
    let c = made("clean", "morgan-g100t", "pp", false);
    let (plo, phi) = part("clean").bbox();
    let depth = (phi[2] - plo[2]) * c.plan.factor;
    assert!(c.plan.block_max[2] - (c.plan.parting + depth) >= IN - 1e-6);
    assert!(c.plan.parting - c.plan.block_min[2] >= IN - 1e-6);
    assert!(c.plan.block_max[0] - phi[0] * c.plan.factor >= 1.5 * depth);
    // The block fits the Morgan press: no MOLD-SIZE finding.
    assert!(!c.report.findings.iter().any(|f| f.rule_id == "MOLD-SIZE"));
}

#[test]
fn mold_make_runs_the_part_check_and_the_fit_first() {
    let m = made("draft", "tormach", "abs", false);
    let ids: Vec<&str> = m
        .report
        .findings
        .iter()
        .map(|f| f.rule_id.as_str())
        .collect();
    assert!(ids.contains(&"MOLD-DRAFT"), "{ids:?}");
    assert!(ids.contains(&"MOLD-FLOW"), "{ids:?}");
    assert!(m.plan.feed_volume_mm3 > 0.0);
    let mut s = settings("clean", "morgan-g100t", "pp", false);
    s.check.pull = [1.0, 0.0, 0.0];
    let e = make("clean.brep.json", &part("clean"), &s).expect_err("pull");
    assert!(e.contains("+Z"), "{e}");
}

#[test]
fn the_body_name_of_a_step_file_is_its_first_solid() {
    let step = "#1=PRODUCT('p','p','',(#2));\n#9=MANIFOLD_SOLID_BREP('clean',#8);\n";
    assert_eq!(mold::step_body_name(step).as_deref(), Some("clean"));
    assert_eq!(mold::step_body_name("#9=MANIFOLD_SOLID_BREP('',#8);"), None);
    assert_eq!(mold::step_body_name("no solid"), None);
    let text = std::fs::read_to_string(make_common::data("parts/clean.step")).expect("step");
    assert_eq!(mold::step_body_name(&text).as_deref(), Some("clean"));
}

#[test]
fn every_plan_value_is_finite() {
    for (_, p, machine, material, draft) in CASES {
        let m = made(p, machine, material, draft);
        let v: Value = serde_json::to_value(&m.plan).expect("json");
        let mut stack = vec![&v];
        while let Some(x) = stack.pop() {
            match x {
                Value::Number(n) => assert!(n.as_f64().is_some_and(f64::is_finite), "{p}"),
                Value::Array(a) => stack.extend(a),
                Value::Object(o) => stack.extend(o.values()),
                _ => {}
            }
        }
    }
}
