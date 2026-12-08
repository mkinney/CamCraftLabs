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
