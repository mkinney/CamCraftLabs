//! The same parts, from the STEP files through the OpenCascade reader container.
//! Runs only when MACHINABILITY_DOCKER_TESTS=1 (the CI lane builds the image first:
//! `docker build -t camcraftlabs-step-reader tools/step-reader`).

mod common;

use common::data;
use machinability::reader;

fn enabled() -> bool {
    std::env::var("MACHINABILITY_DOCKER_TESTS").is_ok_and(|v| v == "1")
}

#[test]
fn step_files_give_the_expected_findings() {
    if !enabled() {
        eprintln!("skipped: MACHINABILITY_DOCKER_TESTS is not 1");
        return;
    }
    let fails = common::check_parts("step");
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

#[test]
fn stored_reader_output_matches_a_fresh_read() {
    if !enabled() {
        eprintln!("skipped: MACHINABILITY_DOCKER_TESTS is not 1");
        return;
    }
    for name in common::expected()["parts"]
        .as_object()
        .expect("parts")
        .keys()
    {
        let fresh = reader::load(&data(&format!("parts/{name}.step"))).expect("fresh read");
        let stored = reader::load(&data(&format!("parts/{name}.brep.json"))).expect("stored");
        assert_eq!(fresh.faces.len(), stored.faces.len(), "{name}: faces");
        assert_eq!(fresh.edges.len(), stored.edges.len(), "{name}: edges");
        assert!(
            (fresh.volume - stored.volume).abs() < 1e-3 * stored.volume.max(1.0),
            "{name}: volume"
        );
    }
}
