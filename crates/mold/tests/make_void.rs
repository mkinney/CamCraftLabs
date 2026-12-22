//! The stored SolidCraft output of `mold make` (CamCraftLabs#234), made by
//! tools/mold-make/make.sh under SolidCraft 0.58.0 in the mold make lane: data/mold/make/
//! <case>.{mold,part}.json (the scripts), <case>.halves.{step,brep.json} (the two halves) and
//! <case>.part.{step,brep.json} (the part as SolidCraft drafted and scaled it).
//!
//! The void test: on a grid through the block, a point lies in one of the halves exactly when it
//! lies neither in the scaled part nor in a cut of the plan (sprue, seat, runner and well, gate,
//! vents, ejector and dowel holes). Points within 0.35 mm of a surface are left out, since the
//! reader's mesh stands 0.1 mm off a curved face. So the halves together leave the scaled part
//! as void, and the feed system and holes, and nothing else.
//!
//! With MOLD_MAKE_FRESH=<dir> (the lane) the same tests also run on the fresh output in <dir>,
//! and its volumes are compared with the stored ones.

mod make_common;

use machinability::brep::Brep;
use machinability::reader;
use make_common::solid::Solid;
use make_common::{
    CASES, EPOXY_CASES, Mold, PIN_CASES, SILICONE_CASES, data, made, made_epoxy, made_pin,
    made_silicone, part, scripts,
};
use mold::silicone::SiliconePlan;
use mold::silicone_script::LOWER_BODY;

type V = [f64; 3];

/// True when `f` gives the same answer at `p` and 0.35 mm away along each axis.
fn steady(f: &dyn Fn(V) -> bool, p: V) -> bool {
    let here = f(p);
    (0..3).all(|k| {
        [-0.35, 0.35].iter().all(|d| {
            let mut q = p;
            q[k] += d;
            f(q) == here
        })
    })
}

/// The void test of one case; returns the problems. The keys of a silicone mold are not in the
/// cuts: a key joined to one half fills its seat in the other, so the halves together leave no
/// void there.
fn void_test(name: &str, plan: &Mold, halves: &Brep, cavity: &Brep) -> Vec<String> {
    let (h, c) = (Solid::new(halves), Solid::new(cavity));
    let in_part = |p: V| {
        plan.offsets
            .iter()
            .any(|o| c.contains([p[0] - o[0], p[1] - o[1], p[2] - o[2]]))
    };
    let void = |p: V| {
        in_part(p)
            || plan
                .cuts
                .iter()
                .any(|k| k.shape.contains(p) || k.start.as_ref().is_some_and(|s| s.contains(p)))
    };
    let (lo, hi) = (plan.lo, plan.hi);
    let step = 1.2;
    // Odd offsets keep the grid off the faces and edges of the block, which lie on round numbers.
    let off = [0.371, 0.613, 0.287];
    let (mut fails, mut steel, mut empty, mut part_void) = (Vec::new(), 0, 0, 0);
    let count = |k: usize| ((hi[k] - lo[k] - off[k]) / step) as usize + 1;
    for i in 0..count(0) {
        for j in 0..count(1) {
            for l in 0..count(2) {
                let p = [
                    lo[0] + off[0] + i as f64 * step,
                    lo[1] + off[1] + j as f64 * step,
                    lo[2] + off[2] + l as f64 * step,
                ];
                if !steady(&void, p) || !steady(&|q| h.contains(q), p) {
                    continue;
                }
                let (want_void, is_steel) = (void(p), h.contains(p));
                match (want_void, is_steel) {
                    (true, true) => {
                        fails.push(format!("{name}: steel at {p:?}, where the plan has a void"))
                    }
                    (false, false) => {
                        fails.push(format!("{name}: void at {p:?}, where the plan has steel"))
                    }
                    (true, false) => {
                        empty += 1;
                        part_void += usize::from(in_part(p));
                    }
                    (false, true) => steel += 1,
                }
            }
        }
    }
    if part_void == 0 || steel == 0 || empty == 0 {
        fails.push(format!(
            "{name}: the grid saw {part_void} points in the part, {empty} void, {steel} steel"
        ));
    }
    fails.truncate(20);
    fails
}

/// The halves are split at the parting plane: no face crosses it, and there is steel on both
/// sides.
fn split_test(name: &str, plan: &Mold, halves: &Brep) -> Vec<String> {
    let p = plan.parting;
    let mut out = Vec::new();
    let (mut below, mut above) = (false, false);
    for f in &halves.faces {
        let lo = f.vertices.iter().map(|v| v[2]).fold(f64::MAX, f64::min);
        let hi = f.vertices.iter().map(|v| v[2]).fold(f64::MIN, f64::max);
        if lo < p - 1e-3 && hi > p + 1e-3 {
            out.push(format!("{name}: face F{} crosses the parting plane", f.id));
        }
        if let Some(q) = plan.runner_plane
            && lo < q - 1e-3
            && hi > q + 1e-3
        {
            out.push(format!("{name}: face F{} crosses the runner plane", f.id));
        }
        below |= hi < p - 1e-3;
        above |= lo > p + 1e-3;
    }
    if !(below && above) {
        out.push(format!("{name}: no fixed and moving half"));
    }
    out
}

/// The bodies of a three-plate mold in the stored STEP: the moving half, the floating plate and the
/// sprue plate, each from one plane to the next.
fn plates_test(dir: &str, name: &str, plan: &Mold) -> Vec<String> {
    let path = format!("{dir}/{name}.halves.step");
    let Ok(text) = std::fs::read_to_string(&path) else {
        return vec![format!("{path}: not found")];
    };
    let mut z: Vec<(f64, f64)> = make_common::step_bodies(&text)
        .iter()
        .map(|b| (b.1, b.2))
        .collect();
    z.sort_by(|a, b| a.0.total_cmp(&b.0));
    let Some(q) = plan.runner_plane else {
        return vec![format!("{name}: no runner plane")];
    };
    let want = [
        (plan.lo[2], q),
        (q, plan.parting),
        (plan.parting, plan.hi[2]),
    ];
    let same =
        |a: &(f64, f64), b: &(f64, f64)| (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3;
    if z.len() == 3 && z.iter().zip(&want).all(|(a, b)| same(a, b)) {
        Vec::new()
    } else {
        vec![format!("{name}: plates {z:?}, want {want:?}")]
    }
}

/// The keys of a silicone mold stand on the lower half: in the stored STEP the lower half
/// (`LOWER_BODY`) reaches the key radius above the parting plane, the upper half not below it.
fn keys_test(dir: &str, name: &str, plan: &SiliconePlan) -> Vec<String> {
    let path = format!("{dir}/{name}.halves.step");
    let Ok(text) = std::fs::read_to_string(&path) else {
        return vec![format!("{path}: not found")];
    };
    let bodies = make_common::step_bodies(&text);
    let z = |n: &str| bodies.iter().find(|b| b.0 == n).map(|b| (b.1, b.2));
    let r = match plan.keys.first() {
        Some(mold::shape::Shape::Sphere { radius, .. }) => *radius,
        _ => return vec![format!("{name}: no keys")],
    };
    let p = plan.parting;
    match (z(LOWER_BODY), z("Mold")) {
        (Some((_, lower_top)), Some((upper_low, _)))
            if (lower_top - (p + r)).abs() < 1e-3 && (upper_low - p).abs() < 1e-3 =>
        {
            Vec::new()
        }
        other => vec![format!(
            "{name}: the keys are not on the lower half: {other:?} for parting {p}, key radius {r} ({bodies:?})"
        )],
    }
}

/// The cup of CamCraftLabs#966, both ways up: the split mold of the mouth-up cup is two bodies,
/// its two halves, and the open mold is one body, with the core joined to the block. The
/// mouth-down cup in a split mold would leave a third body, the loose core (the issue's repro),
/// so the command refuses it.
#[test]
fn the_cup_molds_have_no_loose_core_both_ways_up() {
    let Ok(dir) = std::env::var("MOLD_MAKE_FRESH") else {
        eprintln!("skipped: MOLD_MAKE_FRESH is not set (the mold make lane sets it)");
        return;
    };
    for (name, want) in [
        ("cup-up-silicone", 2),
        ("cup-up-open", 1),
        ("cup-down-open", 1),
    ] {
        let path = format!("{dir}/{name}.halves.step");
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let bodies = make_common::step_bodies(&text);
        assert_eq!(bodies.len(), want, "{name}: {bodies:?}");
    }
}

#[test]
fn solidcraft_names_the_lower_piece_of_a_split_with_the_suffix() {
    // The stored injection halves (split at Z 0 with normal +Z): 'Mold' is the upper half and
    // 'Mold (1)' the lower one. The silicone script joins its keys to LOWER_BODY on this.
    let text = std::fs::read_to_string(data("make/clean-morgan.halves.step")).expect("step");
    let b = make_common::step_bodies(&text);
    assert_eq!(b.len(), 2, "{b:?}");
    assert_eq!((b[0].0.as_str(), b[1].0.as_str()), ("Mold", LOWER_BODY));
    let p = made("clean", "morgan-g100t", "pp", false).plan.parting;
    assert!(
        (b[0].1 - p).abs() < 1e-6 && (b[1].2 - p).abs() < 1e-6,
        "{b:?}"
    );
}

fn load(dir: &str, file: &str) -> Brep {
    let path = format!("{dir}/{file}");
    reader::load(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The split, void and scale tests of one stored case.
fn check_case(
    dir: &str,
    name: &str,
    p: &str,
    plan: &Mold,
    factor: f64,
    draft: bool,
) -> Vec<String> {
    let mut fails = Vec::new();
    let halves = load(dir, &format!("{name}.halves.brep.json"));
    let cavity = load(dir, &format!("{name}.part.brep.json"));
    fails.extend(split_test(name, plan, &halves));
    fails.extend(void_test(name, plan, &halves, &cavity));
    if !draft {
        // SolidCraft scaled the part by the shrinkage: its volume grows by the factor cubed.
        let want = part(p).volume * factor.powi(3);
        if (cavity.volume - want).abs() > 2e-3 * want {
            fails.push(format!(
                "{name}: scaled part {} mm3, want {want}",
                cavity.volume
            ));
        }
    }
    fails
}

/// Every stored case: the injection molds, the epoxy tools, the three-plate molds and the
/// silicone molds.
fn names() -> Vec<&'static str> {
    CASES
        .iter()
        .map(|c| c.0)
        .chain(EPOXY_CASES.iter().map(|c| c.0))
        .chain(PIN_CASES.iter().map(|c| c.0))
        .chain(SILICONE_CASES.iter().map(|c| c.0))
        .collect()
}

fn check_dir(dir: &str) -> Vec<String> {
    let mut fails = Vec::new();
    for (name, p, machine, material, draft) in CASES {
        let m = made(p, machine, material, draft);
        fails.extend(check_case(
            dir,
            name,
            p,
            &(&m.plan).into(),
            m.plan.factor,
            draft,
        ));
    }
    for (name, p, machine, plastic, epoxy) in EPOXY_CASES {
        let m = made_epoxy(p, machine, plastic, epoxy);
        fails.extend(check_case(
            dir,
            name,
            p,
            &(&m.plan).into(),
            m.plan.factor,
            false,
        ));
    }
    for (name, p, machine, material, n) in PIN_CASES {
        let m = made_pin(p, machine, material, n);
        let plan: Mold = (&m.plan).into();
        fails.extend(check_case(dir, name, p, &plan, m.plan.factor, false));
        fails.extend(plates_test(dir, name, &plan));
    }
    for (name, p, process, material, sil) in SILICONE_CASES {
        let m = made_silicone(p, process, material, sil);
        fails.extend(check_case(
            dir,
            name,
            p,
            &(&m.plan).into(),
            m.plan.factor,
            false,
        ));
        fails.extend(keys_test(dir, name, &m.plan));
    }
    fails
}

#[test]
fn the_stored_scripts_are_what_mold_make_writes_now() {
    let mut all = Vec::new();
    for (name, p, machine, material, draft) in CASES {
        all.push((name, scripts(&made(p, machine, material, draft), draft)));
    }
    for (name, p, machine, plastic, epoxy) in EPOXY_CASES {
        all.push((
            name,
            scripts(&made_epoxy(p, machine, plastic, epoxy), false),
        ));
    }
    for (name, p, machine, material, n) in PIN_CASES {
        all.push((name, scripts(&made_pin(p, machine, material, n), false)));
    }
    for (name, p, process, material, sil) in SILICONE_CASES {
        let m = made_silicone(p, process, material, sil);
        let pair = (
            mold::silicone_script::script(&m.plan),
            mold::silicone_script::part_script(&m.plan),
        );
        all.push((name, pair));
    }
    for (name, (mold, part_s)) in all {
        for (file, fresh) in [("mold", mold), ("part", part_s)] {
            let path = data(&format!("make/{name}.{file}.json"));
            let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
            let stored: serde_json::Value = serde_json::from_str(&text).expect("json");
            assert_eq!(
                stored, fresh,
                "{path} is out of date: run tools/mold-make/make.sh (the mold make lane) and store its output"
            );
        }
    }
}

#[test]
fn the_stored_halves_leave_exactly_the_scaled_part_and_the_feed_as_void() {
    let fails = check_dir(&data("make"));
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

#[test]
fn the_fresh_lane_output_matches_the_stored_output() {
    let Ok(dir) = std::env::var("MOLD_MAKE_FRESH") else {
        eprintln!("skipped: MOLD_MAKE_FRESH is not set (the mold make lane sets it)");
        return;
    };
    let mut fails = check_dir(&dir);
    for name in names() {
        for part_name in ["halves", "part"] {
            let file = format!("{name}.{part_name}.brep.json");
            let (fresh, stored) = (load(&dir, &file), load(&data("make"), &file));
            if fresh.faces.len() != stored.faces.len()
                || (fresh.volume - stored.volume).abs() > 1e-3 * stored.volume.max(1.0)
            {
                fails.push(format!(
                    "{file}: the fresh output differs from the stored one"
                ));
            }
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}
