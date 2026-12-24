//! The mold test parts from their STEP files, through the OpenCascade reader container.
//! Runs only when MOLD_DOCKER_TESTS=1 (the CI lane builds the image first:
//! `docker build -t camcraftlabs-step-reader tools/step-reader`).

mod common;

use common::data;
use machinability::reader;

fn enabled() -> bool {
    std::env::var("MOLD_DOCKER_TESTS").is_ok_and(|v| v == "1")
}

#[test]
fn step_files_give_the_expected_findings() {
    if !enabled() {
        eprintln!("skipped: MOLD_DOCKER_TESTS is not 1");
        return;
    }
    let fails = common::check_dir("parts", "step");
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

#[test]
fn stored_reader_output_matches_a_fresh_read() {
    if !enabled() {
        eprintln!("skipped: MOLD_DOCKER_TESTS is not 1");
        return;
    }
    let root = data("parts");
    let mut names: Vec<String> = std::fs::read_dir(&root)
        .unwrap_or_else(|e| panic!("{root}: {e}"))
        .filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|f| f.ends_with(".step"))
        .map(|f| f.trim_end_matches(".step").to_string())
        .collect();
    names.sort();
    assert!(!names.is_empty(), "no STEP files");
    for name in names {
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

/// The OpenCascade reader writes the exact normals of every edge and the tube radius and the side
/// of a torus (CamCraftLabs#1081): the root round of the cup is an inside one of 4 mm.
#[test]
fn a_fresh_read_has_the_normals_and_the_tube_of_a_torus() {
    if !enabled() {
        eprintln!("skipped: MOLD_DOCKER_TESTS is not 1");
        return;
    }
    let cup = reader::load(&data("parts/cup.step")).expect("fresh read");
    assert!(cup.edges.iter().all(|e| e.normals.is_some()), "normals");
    let tori: Vec<_> = cup.faces.iter().filter(|f| f.kind == "torus").collect();
    assert!(tori.iter().all(|f| f.radius.is_some_and(|r| r > 0.0)));
    let root = |r: f64| (r - 4.0).abs() < 1e-6;
    let found = tori.iter().find(|f| f.radius.is_some_and(root));
    assert_eq!(found.and_then(|f| f.concave), Some(true), "the root round");
}
