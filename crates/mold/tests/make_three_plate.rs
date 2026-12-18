//! `mold make --gate pin` (CamCraftLabs#608): the three-plate mold of the sample parts with one,
//! two and four cavities. The gate sits under the part, the runner on its own plane with equal
//! lengths, steel stays round every cut, the planes open far enough to take the part and the
//! runner out, and the script splits the block into three plates. The place of the gate and the
//! refusals: make_pin.rs. The stored SolidCraft output: make_void.rs.

mod make_common;

use make_common::{data, part, settings};
use mold::make::{Cut, Made, make};
use mold::make_gate::{GateKind, GateSizes};
use mold::make_script::{CAVITY_COMMANDS, COMMANDS, script};
use mold::make_three_plate::ThreePlate;
use mold::shape::Shape;

type V = [f64; 3];

fn made(p: &str, machine: &str, material: &str, n: u32) -> Made {
    let mut s = settings(p, machine, material, false);
    s.gate = GateKind::Pin;
    s.cavities = n;
    make(&format!("{p}.brep.json"), &part(p), &s)
        .unwrap_or_else(|e| panic!("{p} x{n} on {machine}: {e}"))
}

fn all() -> Vec<(&'static str, u32, Made)> {
    let mut out = Vec::new();
    for (p, machine, material, counts) in [
        ("clean", "tormach", "pp", &[1, 2, 4][..]),
        ("clean", "morgan-g100t", "pp", &[1]),
        ("draft", "tormach", "abs", &[1, 2]),
        ("boss", "pim-150a", "ps", &[1]),
        ("hole", "tormach", "pp", &[1, 2, 4]),
    ] {
        for &n in counts {
            out.push((p, n, made(p, machine, material, n)));
        }
    }
    out
}

fn three(m: &Made) -> &ThreePlate {
    m.plan.three_plate.as_ref().expect("three plates")
}

fn offsets(m: &Made) -> Vec<V> {
    m.plan
        .layout
        .as_ref()
        .map_or(vec![[0.0; 3]], |l| l.offsets.clone())
}

fn of<'a>(m: &'a Made, rule: &'a str) -> impl Iterator<Item = &'a Cut> {
    m.plan.cuts.iter().filter(move |c| c.rule == rule)
}

fn sprue(m: &Made) -> [f64; 2] {
    match of(m, "MOLD-SPRUE").next().expect("sprue").shape {
        Shape::Frustum { base, .. } => [base[0], base[1]],
        _ => panic!("a sprue is a cone"),
    }
}

#[test]
fn the_pin_gate_opens_on_the_part_at_the_size_of_its_rule() {
    for (p, n, m) in all() {
        let wall = m.check.nominal_wall.expect("wall");
        let want = (0.5 * wall).clamp(0.8, 2.0);
        let Some(GateSizes::Pin { orifice, land, .. }) = m.plan.gate_sizes else {
            panic!("{p}: {:?}", m.plan.gate_sizes);
        };
        assert!((orifice - want).abs() < 1e-9, "{p}: {orifice} {want}");
        assert!((0.2..=0.5).contains(&land), "{p}: Gastrow's land, {land}");
        let t = three(&m);
        assert_eq!(t.gates.len(), n as usize, "{p}");
        let gates: Vec<&Cut> = of(&m, "MOLD-GATE-PIN").collect();
        assert_eq!(gates.len(), n as usize, "{p}");
        for (c, g) in gates.iter().zip(&t.gates) {
            let (
                Shape::Frustum {
                    base,
                    axis,
                    radius,
                    length,
                    ..
                },
                Some(Shape::Cylinder {
                    base: top, height, ..
                }),
            ) = (&c.shape, &c.start)
            else {
                panic!("{p}: {c:?}");
            };
            assert!((radius * 2.0 - orifice).abs() < 1e-3, "{p}");
            // The cone widens away from the part, from the land's end to the runner plane.
            assert_eq!(*axis, [0.0, 0.0, -1.0], "{p}");
            assert!((g[2] - base[2] - land).abs() < 1e-3, "{p}");
            assert!((base[2] - length - t.runner_plane).abs() < 1e-3, "{p}");
            // The start cylinder is the land, and ends inside the part.
            assert!(top[2] > g[2] && (top[2] - height - base[2]).abs() < 1e-3);
        }
    }
}

#[test]
fn every_cut_under_the_cavity_keeps_its_steel() {
    for (p, n, m) in all() {
        let t = three(&m);
        let (lo, hi) = part(p).bbox();
        let (o, k) = (m.plan.origin, m.plan.factor);
        let sc = |x: f64, i: usize| o[i] + (x - o[i]) * k;
        // The runner, its wells and the sprue end 10 mm or more under the cavity (MOLD-BLOCK).
        for c in of(&m, "MOLD-RUNNER").chain(of(&m, "MOLD-SPRUE")) {
            let top = c.shape.bounds().1[2];
            assert!(sc(lo[2], 2) - top >= 10.0 - 1e-3, "{p} x{n}: {}", c.piece);
        }
        // 10 mm between the well over the sprue and each drop.
        let s = sprue(&m);
        let well = of(&m, "MOLD-RUNNER").next().expect("well");
        let (a, b) = well.shape.bounds();
        let Some(GateSizes::Pin { drop_foot, .. }) = m.plan.gate_sizes else {
            panic!("{p}");
        };
        for g in &t.gates {
            let d = (g[0] - s[0]).hypot(g[1] - s[1]);
            let steel = d - (b[0] - a[0]) / 2.0 - drop_foot / 2.0;
            assert!(steel >= 10.0 - 1e-3, "{p} x{n}: {steel}");
        }
        assert!(drop_foot <= m.plan.runner_mm + 1e-9, "{p}: {drop_foot}");
        // Cavities stand the block's side wall apart, inside the block.
        let boxes: Vec<[[f64; 2]; 2]> = offsets(&m)
            .iter()
            .map(|d| [0, 1].map(|i| [sc(lo[i], i) + d[i], sc(hi[i], i) + d[i]]))
            .collect();
        let gap = m.plan.layout.as_ref().map_or(0.0, |l| l.gap_mm);
        for (i, a) in boxes.iter().enumerate() {
            for b in &boxes[i + 1..] {
                let apart = [0, 1].map(|k| (b[k][0] - a[k][1]).max(a[k][0] - b[k][1]));
                assert!(apart[0].max(apart[1]) >= gap - 1e-3, "{p} x{n}: {apart:?}");
            }
            for (k, side) in a.iter().enumerate() {
                assert!(side[0] - m.plan.block_min[k] >= gap - 1e-3);
                assert!(m.plan.block_max[k] - side[1] >= gap - 1e-3);
            }
        }
        // Only the vents' reliefs, the ejector holes and the dowels leave the block's sides.
        for c in m
            .plan
            .cuts
            .iter()
            .filter(|c| !c.piece.ends_with("relief") && c.rule != "MOLD-ALIGN")
        {
            let (a, b) = c.shape.bounds();
            for k in 0..2 {
                let inside = a[k] > m.plan.block_min[k] && b[k] < m.plan.block_max[k];
                assert!(inside, "{p} x{n}: {}", c.piece);
            }
        }
    }
}

#[test]
fn the_runner_is_as_long_to_each_gate_and_ends_in_a_vented_well() {
    for (p, n, m) in all() {
        let t = three(&m);
        let s = sprue(&m);
        let d = m.plan.runner_mm;
        let len = |g: &V| (g[0] - s[0]).hypot(g[1] - s[1]);
        let first = len(&t.gates[0]);
        for g in &t.gates {
            assert!((len(g) - first).abs() < 1e-3, "{p} x{n}");
        }
        if let Some(l) = &m.plan.layout {
            assert_eq!(l.flow_mm.len(), n as usize);
            assert_eq!(l.cavities, n);
            assert!(l.flow_mm.iter().all(|f| (f - first).abs() < 1e-3));
        }
        let runs: Vec<&Cut> = of(&m, "MOLD-RUNNER")
            .filter(|c| c.piece.starts_with("Runner to"))
            .collect();
        assert_eq!(runs.len(), n as usize, "{p}");
        for (i, c) in runs.iter().enumerate() {
            let Shape::Cylinder {
                base,
                axis,
                radius,
                height,
            } = c.shape
            else {
                panic!("{p}: {c:?}");
            };
            assert!((base[2] - t.runner_plane).abs() < 1e-9);
            assert!((radius * 2.0 - d).abs() < 1e-3);
            // One runner diameter past the drop (MOLD-COLD-SLUG).
            assert!((height - first - d).abs() < 1e-3, "{p}: {height} {first}");
            // Its vent starts inside the runner and joins a relief that leaves the block.
            let name = |what: &str| format!("Runner {} vent {what}", i + 1);
            let find = |what: &str| {
                let c = m.plan.cuts.iter().find(|c| c.piece == name(what));
                c.expect("vent").shape.bounds()
            };
            let (land, relief) = (find("land"), find("relief"));
            let end = [0, 1].map(|k| base[k] + axis[k] * (height - d / 4.0));
            let mid = (land.0[1] + land.1[1]) / 2.0;
            // The plan rounds a slanting runner's axis to 1e-4, some um at its end.
            assert!((mid - end[1]).abs() < 1e-2, "{p} x{n}");
            assert!((land.0[2] - t.runner_plane).abs() < 1e-9);
            assert!(land.0[0] <= end[0] + 1e-2 && land.1[0] >= end[0] - 1e-2);
            let touch = (relief.0[0] - land.1[0])
                .abs()
                .min((land.0[0] - relief.1[0]).abs());
            assert!(touch < 1e-3, "{p} x{n}: the relief meets the land");
            assert!(
                relief.0[0] < m.plan.block_min[0] || relief.1[0] > m.plan.block_max[0],
                "{p} x{n}"
            );
        }
    }
}

#[test]
fn no_vent_runs_into_another_cavity() {
    for (p, n, m) in all() {
        let (lo, hi) = part(p).bbox();
        let (o, k) = (m.plan.origin, m.plan.factor);
        let sc = |x: f64, i: usize| o[i] + (x - o[i]) * k;
        let lands = |i: usize| {
            let head = format!("Cavity {} ", i + 1);
            let is = |c: &&Cut| c.piece.starts_with(&head) && c.piece.ends_with("land");
            m.plan.cuts.iter().filter(is).count()
        };
        // One cavity: all four sides; two: the three free sides; four: the two outer sides.
        let want = [4, 3, 0, 2][n as usize - 1];
        for (i, d) in offsets(&m).iter().enumerate() {
            assert_eq!(lands(i), want, "{p} x{n}");
            let own = format!("Cavity {} ", i + 1);
            for c in of(&m, "MOLD-VENT").filter(|c| c.piece.starts_with("Cavity")) {
                let (a, b) = c.shape.bounds();
                let meets = (0..2).all(|k| {
                    a[k] < sc(hi[k], k) + d[k] - 1e-3 && b[k] > sc(lo[k], k) + d[k] + 1e-3
                });
                let mine = c.piece.starts_with(&own) && c.piece.ends_with("land");
                assert_eq!(meets, mine, "{p} x{n}: {} and cavity {}", c.piece, i + 1);
            }
        }
    }
}

#[test]
fn the_planes_open_far_enough_for_the_part_and_the_runner() {
    for (p, n, m) in all() {
        let t = three(&m);
        let (lo, hi) = part(p).bbox();
        let height = (hi[2] - lo[2]) * m.plan.factor;
        assert!(t.parting_stroke_mm >= height + 10.0 - 1e-3, "{p}");
        // The runner as one piece: from the lowest point of the sprue to the tip of the drop.
        let solid = |c: &Cut| {
            ["Sprue", "Runner to", "Pin gate", "Cold-slug"]
                .iter()
                .any(|h| c.piece.starts_with(h))
        };
        let z = m.plan.cuts.iter().filter(|c| solid(c));
        let (a, b) = z.fold((f64::MAX, f64::MIN), |(a, b), c| {
            let (l, h) = c.shape.bounds();
            (a.min(l[2]), b.max(h[2]))
        });
        assert!((t.runner_stroke_mm - (b - a) - 10.0).abs() < 1e-3, "{p}");
        // The plates add up to the block, each with the cuts it holds.
        let stack = t.sprue_plate_mm + t.floating_plate_mm + t.moving_plate_mm;
        let block = m.plan.block_max[2] - m.plan.block_min[2];
        assert!((stack - block).abs() < 1e-3, "{p}: {stack} {block}");
        assert!(m.plan.block_min[2] < t.runner_plane && t.runner_plane < m.plan.parting);
        for word in ["Open the parting plane first", "OPEN-PIN-DROP"] {
            assert!(m.plan.notes.iter().any(|x| x.contains(word)), "{p} x{n}");
        }
    }
}

#[test]
fn the_script_splits_the_block_into_three_plates() {
    for (p, n, m) in all() {
        let s = script(&m.plan, None);
        let cmds = s["commands"].as_array().expect("commands");
        for c in cmds {
            let name = c["command"].as_str().unwrap_or("");
            let known = COMMANDS.contains(&name) || (n > 1 && CAVITY_COMMANDS.contains(&name));
            assert!(known, "{p}: {name}");
        }
        // The sprue plate comes off first: the upper piece keeps the name 'Mold' (make_void.rs
        // reads that from the stored output), so the second split takes the two other plates.
        let splits: Vec<(f64, &str)> = cmds[cmds.len() - 2..]
            .iter()
            .map(|c| {
                assert_eq!(c["command"], "solid.split_body", "{p}");
                let q = &c["params"];
                assert_eq!(q["plane"]["normal"][2], 1.0);
                (
                    q["plane"]["origin"][2].as_f64().expect("z"),
                    q["body"].as_str().expect("body"),
                )
            })
            .collect();
        let want = [(three(&m).runner_plane, "Mold"), (m.plan.parting, "Mold")];
        assert_eq!(splits, want, "{p} x{n}");
        let note = s["note"].as_str().unwrap_or("");
        assert!(note.contains("three-plate") && note.contains("pin gate"));
    }
}

#[test]
fn the_clamp_holds_the_larger_of_the_two_planes() {
    let mut seen = 0;
    for (p, n, m) in all() {
        let tris = mold::make_checks::tris(&part(p));
        let part_area = mold::mesh::projected_area(&tris, [0.0, 0.0, 1.0]).expect("area");
        let runner: f64 = of(&m, "MOLD-RUNNER").map(|c| c.shape.shadow_z()).sum();
        let want = runner.max(part_area * f64::from(n)) / 25.4f64.powi(2);
        // The clamp finding names the area that it was worked out from.
        let clamp = |f: &&findings::Finding| f.rule_id == "MOLD-CLAMP";
        for f in m.report.findings.iter().filter(clamp) {
            assert!(
                f.what.contains(&format!("{want:.2} in2")),
                "{p} x{n}: {}",
                f.what
            );
            seen += 1;
        }
    }
    assert!(seen > 0);
}

#[test]
fn the_command_line_writes_the_three_plate_mold() {
    let out = std::env::temp_dir().join(format!("camcraft-608-{}.json", std::process::id()));
    let out_s = out.to_string_lossy().to_string();
    let file = data("parts/clean.brep.json");
    for (name, n) in [("pin", "1"), ("pinpoint", "2")] {
        let args = [
            &file,
            "--machine",
            "tormach",
            "--material",
            "pp",
            "--part-body",
            "clean",
            "--gate",
            name,
            "--cavities",
            n,
            "--out",
            &out_s,
        ];
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        mold::make_cli::run(&args).expect("cli");
        let text = std::fs::read_to_string(&out).expect("out");
        let _ = std::fs::remove_file(&out);
        let fresh: serde_json::Value = serde_json::from_str(&text).expect("json");
        let m = made("clean", "tormach", "pp", n.parse().expect("count"));
        assert_eq!(fresh, script(&m.plan, None));
    }
}
