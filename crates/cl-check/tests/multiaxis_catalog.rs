//! The reader and the kinematics against CamCraft's own posted five-axis
//! program and its built-in tilt-head machine. Needs CamCraft files, read
//! from the directory in `CAMCRAFT_CHECKOUT` (a read-only copy made with
//! `git show upstream/main:<path>`), and returns at once when it is not set,
//! so CI without a checkout skips it. The part mesh is not used.

use std::path::PathBuf;

use cl_check::multiaxis::kin::{Kinematics, Layout};
use cl_check::multiaxis::program;

fn file(rel: &str) -> Option<String> {
    let root = PathBuf::from(std::env::var_os("CAMCRAFT_CHECKOUT")?);
    Some(std::fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}")))
}

#[test]
fn the_five_axis_program_reads_on_the_tilt_head_machine() {
    let (Some(mch), Some(nc)) = (
        file("assets/machines/tilthead.mch"),
        file("examples/catalog/multiaxis/five-axis/five-axis.nc"),
    ) else {
        return;
    };
    let kin = Kinematics::from_mch(&mch).expect("machine");
    assert_eq!(kin.layout(), Layout::HeadHead);
    assert!(kin.rtcp, "G43.4 in the program and a tilt head");
    let w = program::read(&nc, &kin).expect("the whole program reads");
    assert!(w.len() > 100, "{} moves", w.len());
    let ops: Vec<&str> = w.iter().map(|m| m.op.as_str()).collect();
    for name in ["Swarf wall", "Contour surface", "Flow surface"] {
        assert!(ops.contains(&name), "operation {name}");
    }
    // The swarf passes turn B to +-90 (the README says so): the tool lies along X.
    let mut max_b = 0.0f64;
    for m in &w {
        let axis = kin.tool_axis(&m.to.angles);
        let n = axis.iter().map(|v| v * v).sum::<f64>().sqrt();
        assert!((n - 1.0).abs() < 1e-9, "unit axis at line {}", m.line);
        max_b = max_b.max(m.to.angles[1].abs());
    }
    assert!((max_b - 90.0).abs() < 1e-6, "largest |B| {max_b}");
}

/// An own closed cylinder mesh along X (radius `r`, `nx` by `nc` quads, both
/// ends capped), only to give the check a part of a realistic size.
fn cylinder_obj(r: f64, x0: f64, x1: f64, nx: usize, nc: usize) -> String {
    let mut s = String::new();
    for i in 0..=nx {
        let x = x0 + (x1 - x0) * i as f64 / nx as f64;
        for j in 0..nc {
            let t = std::f64::consts::TAU * j as f64 / nc as f64;
            s += &format!("v {x} {} {}\n", r * t.cos(), r * t.sin());
        }
    }
    s += &format!("v {x0} 0 0\nv {x1} 0 0\n");
    let (c0, c1) = ((nx + 1) * nc + 1, (nx + 1) * nc + 2);
    let v = |i: usize, j: usize| i * nc + j % nc + 1;
    for i in 0..nx {
        for j in 0..nc {
            s += &format!(
                "f {} {} {} {}\n",
                v(i, j),
                v(i, j + 1),
                v(i + 1, j + 1),
                v(i + 1, j)
            );
        }
    }
    for j in 0..nc {
        s += &format!("f {c0} {} {}\n", v(0, j + 1), v(0, j));
        s += &format!("f {c1} {} {}\n", v(nx, j), v(nx, j + 1));
    }
    s
}

#[test]
fn run_time_of_the_five_axis_program_on_a_part_of_realistic_size() {
    use cl_check::multiaxis::check::{self, Scene, Tolerances};
    use cl_check::multiaxis::interp::Limits;
    use cl_check::multiaxis::shapes::{Assembly, CutterKind, Obstacle, ToolSpec};
    let (Some(mch), Some(nc)) = (
        file("assets/machines/tilthead.mch"),
        file("examples/catalog/multiaxis/five-axis/five-axis.nc"),
    ) else {
        return;
    };
    let kin = Kinematics::from_mch(&mch).expect("machine");
    let w = program::read(&nc, &kin).expect("read");
    // The tool of the README: 6 mm ball nose, 60 mm flutes, 6 mm shank, no holder.
    let tool = Assembly::new(&ToolSpec {
        kind: CutterKind::BallNose,
        diameter: 6.0,
        corner_r: 3.0,
        flute_len: 60.0,
        shank_d: 6.0,
        shank_len: 40.0,
        holder_d: 0.0,
        holder_len: 0.0,
    })
    .expect("tool");
    // 100 x 400 quads = 80 000 triangles: far finer than the catalog part.
    let part = Obstacle::from_obj(&cylinder_obj(12.0, -24.0, 24.0, 100, 400)).expect("part");
    let scene = Scene {
        part,
        stock: None,
        fixtures: Vec::new(),
    };
    let lim = Limits {
        tolerance: 0.01,
        max_step: 1.0,
        reach: tool.reach,
    };
    let tol = Tolerances {
        gouge: 0.01,
        clearance: 0.1,
    };
    let n = check::count(&w, &lim);
    let out = check::run(&w, &kin, &tool, &scene, &tol, &lim).expect("run");
    eprintln!(
        "five-axis: {} moves, {} poses (counted {n}), {:.2} s, {} findings on a stand-in part",
        out.stats.moves,
        out.stats.poses,
        out.stats.seconds,
        out.findings.len()
    );
    assert_eq!(out.stats.poses, n);
}

#[test]
fn the_indexed_program_reads_and_its_first_pocket_axis_is_along_minus_y() {
    let (Some(mch), Some(nc)) = (
        file("assets/machines/tilthead.mch"),
        file("examples/catalog/multiaxis/indexed/indexed.nc"),
    ) else {
        return;
    };
    let kin = Kinematics::from_mch(&mch).expect("machine");
    let w = program::read(&nc, &kin).expect("read");
    // "G00 ... A90. B0.": A about X by 90 turns +Z to -Y.
    let first = w
        .iter()
        .find(|m| m.to.angles == [90.0, 0.0])
        .expect("A90 B0 move");
    let a = kin.tool_axis(&first.to.angles);
    assert!(
        a[0].abs() < 1e-9 && (a[1] + 1.0).abs() < 1e-9 && a[2].abs() < 1e-9,
        "{a:?}"
    );
}
