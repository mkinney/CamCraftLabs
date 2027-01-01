//! The never-crash harness of CamCraftLabs#25: property and fuzz targets for
//! CamCraft's geometry, import and post code, through its public crates.
//!
//! One target is one function `fn(&[u8]) -> Result<(), String>`. The same
//! function runs from three places: `proptest` (tests/props.rs, the
//! pre-merge lane), `cargo-fuzz` (fuzz/, the nightly lane) and the corpus
//! replay (tests/corpus.rs, which makes each stored input a regression test).
//!
//! Provenance: our own code. Rule source: CamCraft's AGENTS.md, "Prime
//! Directive: Never Crash, Never Gouge". Tools: `proptest` (MIT or
//! Apache-2.0), `cargo-fuzz` and `libfuzzer-sys` (MIT or Apache-2.0).

pub mod bytes;
pub mod describe;
pub mod far;
pub mod gen2d;
pub mod guard;
pub mod mesh;
pub mod plane;
pub mod post;
pub mod size;

use guard::Target;

/// Every target: its name (also the corpus folder and the fuzz target) and
/// its function.
pub const TARGETS: &[(&str, Target)] = &[
    ("stl_read", mesh::stl_read),
    ("obj_read", mesh::obj_read),
    ("step_read", mesh::step_read),
    ("region_ops", plane::region_ops),
    ("region_ops_strict", plane::region_ops_strict),
    ("kernel_region", plane::kernel_region),
    ("pocket_gen", gen2d::pocket_gen),
    ("contour_gen", gen2d::contour_gen),
    ("contour_valid", gen2d::contour_valid),
    ("contour_gen_strict", gen2d::contour_gen_strict),
    ("params_validate", gen2d::params_validate),
    ("post_stream", post::post_stream),
    ("pocket_to_nc", post::pocket_to_nc),
];

/// The entry of a cargo-fuzz target: run the target directly (libFuzzer owns
/// the time limit and the panic hook) and abort with the property text.
///
/// A failed property, or an unknown target name, aborts the process: that is
/// how libFuzzer records a finding (and the code of this crate has no
/// `panic!`).
pub fn fuzz_check(name: &str, data: &[u8]) {
    let Some(f) = target(name) else {
        eprintln!("no target {name}");
        std::process::abort();
    };
    if let Err(text) = f(data) {
        eprintln!("{name}: {text}");
        std::process::abort();
    }
}

/// The function of a target, by name.
pub fn target(name: &str) -> Option<Target> {
    TARGETS.iter().find(|(n, _)| *n == name).map(|(_, f)| *f)
}
