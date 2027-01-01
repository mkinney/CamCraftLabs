//! Upright holes beside the top point of a dome, and balls, lenses and webs over a hole
//! (CamCraftLabs#1617): the mesh puts points on the straight lines of the rim, a little inside the
//! circle of the drill, and those are no metal. A true ball over the hole is.
//! Provenance: our own parts; the right answer comes from their numbers.

#[allow(dead_code)]
mod stepgen;

use findings::Severity;
use machinability::{Settings, analyze};
use machinability_web::step;
use std::collections::BTreeMap;
use std::f64::consts::TAU;
use std::ops::Range;
use stepgen::dice::Dice;
use stepgen::domes::{Dome, ceiling};
use stepgen::lids::{Lid, Shape};
use stepgen::mouths::{Mouth, Top};
use stepgen::sloped::Along;

/// The mesh of the reader, and one 5 um from the true circle at most.
const MESHES: [Option<f64>; 2] = [None, Some(5e-3)];

struct Case {
    name: String,
    text: String,
    mesh: Option<f64>,
    tool: f64,
}

/// What is said about the wall of the hole, which is face 0.
fn said(c: &Case) -> &'static str {
    let b = match c.mesh {
        None => step::read(&c.text),
        Some(within) => step::read_within(&c.text, within),
    };
    let Ok(b) = b else {
        return "not read";
    };
    let s = Settings {
        tool_min_radius: c.tool,
        ..Settings::default()
    };
    let a = analyze("part", &b, &s).expect("an analysis");
    let of = |rule: &'static str| a.report.findings.iter().filter(move |f| f.rule_id == rule);
    let wall = of("MACH-UNDERCUT").find(|f| f.what.contains("cylinder face 0 "));
    match wall {
        Some(f) if f.severity == Severity::WillFail => "will fail",
        Some(_) => "undercut",
        None if of("MACH-NOT-JUDGED").next().is_some() => "not judged",
        None => "nothing",
    }
}

/// Rates the parts `all` in four threads; none of them may get one of the answers `wrong`.
fn none_of(all: Range<u64>, case: fn(u64) -> Case, wrong: &[&str]) {
    let threads: Vec<_> = (0..4)
        .map(|k| {
            let own = all.clone().skip(k).step_by(4).map(case);
            std::thread::spawn(move || own.map(|c| (said(&c), c.name)).collect::<Vec<_>>())
        })
        .collect();
    let (mut count, mut names) = (BTreeMap::<_, usize>::new(), Vec::new());
    for (said, name) in threads.into_iter().flat_map(|t| t.join().expect("a list")) {
        *count.entry(said).or_default() += 1;
        if wrong.contains(&said) {
            names.push(format!("{said}: {name}"));
        }
    }
    println!("{count:?}");
    assert!(names.is_empty(), "{count:?}, wrong: {names:#?}");
}

/// The answers that are wrong for a free hole, and for one with metal over it.
const FAILS: &[&str] = &["will fail", "undercut"];
const SILENT: &[&str] = &["nothing", "not judged", "undercut", "not read"];

fn tool(r: f64) -> f64 {
    if r < 2.95 { 3.0 } else { 8.0 }
}

fn holed(d: &Dome, mesh: Option<f64>) -> Case {
    Case {
        name: format!("{d:?}, {mesh:?}"),
        text: d.text(),
        mesh,
        tool: tool(d.r),
    }
}

/// The two parts of the triage of #1624.
#[test]
fn a_hole_beside_the_top_of_a_dome_is_free() {
    let mut wrong = Vec::new();
    for (ball, r, off, at) in [(6.5, 2.75, 3.05, 1.5), (6.4, 2.5, 3.0, 2.0)] {
        for along in [Along::Angle, Along::Length] {
            let d = Dome {
                ball,
                r,
                off,
                at,
                along,
            };
            let c = holed(&d, None);
            let said = said(&c);
            if said != "nothing" {
                wrong.push(format!("{said}: {}", c.name));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A dome in round numbers with a hole just beside its top point.
fn some_dome(seed: u64) -> Dome {
    let mut d = Dice(seed.wrapping_mul(0x9000_001B));
    let round = |x: f64, to: f64| (x / to).round() * to;
    loop {
        let r = round(d.from(2.0, 5.9), 0.1) / 2.0;
        let ball = round(r * d.from(2.1, 3.2), 0.1);
        let off = round(r + d.from(0.05, 0.6), 0.05);
        // Less than half a turn from the seam, and off it (#1650, #1691).
        let at = round(d.from(0.3, 3.0), 0.1);
        let clear = at.cos() < 0.0 || off * at.sin() > r + 0.05;
        if off > r + 0.02 && off + r < 0.95 * ball && clear {
            let along = d.pick(&[Along::Length, Along::Angle]);
            return Dome {
                ball,
                r,
                off,
                at,
                along,
            };
        }
    }
}

fn random_dome(seed: u64) -> Case {
    holed(&some_dome(seed), MESHES[0])
}

fn finer_dome(seed: u64) -> Case {
    holed(&some_dome(seed), MESHES[1])
}

/// The hole in a top of which the file gives no ball but a B-spline surface.
fn freeform_dome(seed: u64) -> Case {
    let d = some_dome(seed);
    let text = d.freeform();
    let mesh = MESHES[seed as usize % 2];
    let name = format!("freeform {d:?}, {mesh:?}");
    Case {
        name,
        text,
        ..holed(&d, mesh)
    }
}

/// The hole beside the tip of a cone.
fn coned(seed: u64) -> Case {
    let d = some_dome(seed);
    let steep = Dice(seed.wrapping_mul(0xD000_0029)).scale(0.1, 3.0);
    let text = d.on_cone(steep);
    let mesh = MESHES[0];
    let name = format!("cone {steep:.3}, {d:?}, {mesh:?}");
    Case {
        name,
        text,
        ..holed(&d, mesh)
    }
}

/// A hole that closes in a ball to a neck which is narrower by 0.2 to 5 % of the radius.
fn neck(seed: u64) -> Case {
    let mut d = Dice(seed.wrapping_mul(0xC000_0025));
    let r = d.scale(1.0, 15.0) / 2.0;
    let open = r - (2e-3 * r.max(1.0)).max(r * d.scale(2e-3, 0.05));
    let ball = r * d.scale(1.001, 4.0);
    let mesh = MESHES[seed as usize % 2];
    Case {
        name: format!("r {r:.3}, ball {ball:.3}, neck {open:.3}, {mesh:?}"),
        text: ceiling(r, ball, open),
        mesh,
        tool: tool(r),
    }
}

#[test]
fn random_domes_leave_the_drill_free() {
    none_of(0..120, random_dome, FAILS);
    none_of(0..40, finer_dome, FAILS);
}

/// The hole of the radius `r` in a level top under `lid`.
fn under(r: f64, lid: Lid, mesh: Option<f64>) -> Case {
    let hole = Mouth {
        r,
        top: Top::Slope(0.0),
        sink: None,
        along: Along::Angle,
    };
    Case {
        name: format!("r {r:.3}: {lid:?}, {mesh:?}"),
        text: hole.text(&[lid], 1.0),
        mesh,
        tool: tool(r),
    }
}

/// A lens over a hole, or the web that a hole from below leaves under a dome.
fn random_lens(seed: u64) -> Case {
    let mut d = Dice(seed.wrapping_mul(0xA000_001D));
    let r = d.scale(1.0, 8.0) / 2.0;
    let mesh = MESHES[seed as usize / 2 % 2];
    if seed.is_multiple_of(2) {
        let wide = r * d.from(0.3, 3.0);
        let lid = Lid {
            shape: Shape::Lens(wide, wide * d.scale(1.05, 20.0)),
            near: r * (1.0 - d.from(0.05, 1.0)),
            turn: d.from(0.0, TAU),
        };
        return under(r, lid, mesh);
    }
    let ball = r * d.from(2.5, 6.0);
    let dome = Dome {
        ball,
        r,
        off: d.from(0.0, 0.9 * ball - r),
        at: d.from(0.0, TAU),
        along: Along::Angle,
    };
    let web = d.scale(0.02, 0.5);
    Case {
        name: format!("{dome:?}, a web of {web:.3}, {mesh:?}"),
        text: dome.with_web(web),
        mesh,
        tool: tool(r),
    }
}

/// A loose ball that reaches over a hole by 5 to 100 % of the radius.
fn random_ball(seed: u64) -> Case {
    let mut d = Dice(seed.wrapping_mul(0xB000_0021));
    let r = d.scale(1.0, 15.0) / 2.0;
    let lid = Lid {
        shape: Shape::Ball(r * d.scale(0.2, 2.0)),
        near: r * (1.0 - d.scale(0.05, 1.0)),
        turn: d.from(0.0, TAU),
    };
    under(r, lid, MESHES[seed as usize % 2])
}

#[test]
fn lenses_and_webs_over_a_hole_stop_the_drill() {
    none_of(0..160, random_lens, SILENT);
}

#[test]
fn balls_over_a_hole_stop_the_drill() {
    none_of(0..78, random_ball, SILENT);
}

/// The face through which the hole comes out is itself in the way.
#[test]
fn a_neck_on_the_ball_that_ends_the_hole_stops_the_drill() {
    none_of(0..100, neck, SILENT);
}

#[test]
fn a_hole_beside_the_top_of_a_freeform_dome_is_no_undercut() {
    none_of(0..60, freeform_dome, FAILS);
}

#[test]
fn a_hole_beside_the_tip_of_a_cone_is_no_undercut() {
    none_of(0..200, coned, FAILS);
}

/// Run it with `--release -- --ignored --nocapture`.
#[test]
#[ignore = "1330 domes take minutes"]
fn many_domes() {
    none_of(1000..2330, random_dome, FAILS);
}

/// The same on the 5 um mesh.
#[test]
#[ignore = "1330 domes take minutes"]
fn many_domes_on_the_fine_mesh() {
    none_of(1000..2330, finer_dome, FAILS);
}
