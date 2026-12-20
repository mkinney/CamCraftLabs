//! The catalog of the mold findings (CamCraftLabs#711): a file whose texts are in the catalog has
//! none in its code, every id in the code has a text, and every text of the catalog is used.
//! Provenance: our own tests.

#[path = "../../plugin-panel/tests/code_text/mod.rs"]
mod code_text;
mod common;

use code_text::{literals, reads_as_text, sources};
use mold::Settings;
use mold::catalog::{CATALOGS, tf, without_step};
use mold::thread::parse_threads;
use std::collections::BTreeSet;
use std::path::Path;

/// The files whose texts are still in the code. Take a file out when its texts move to the
/// catalog; a new file writes its texts there from the start.
const NOT_YET: [&str; 54] = [
    "cast.rs",
    "cast_feed.rs",
    "cast_findings.rs",
    "cast_junction.rs",
    "cast_layout.rs",
    "cast_make.rs",
    "cast_notes.rs",
    "cast_part.rs",
    "check.rs",
    "data.rs",
    "epoxy.rs",
    "fit.rs",
    "fit_checks.rs",
    "gate_place.rs",
    "gate_weld.rs",
    "hints.rs",
    "hit.rs",
    "main.rs",
    "make.rs",
    "make_cavities.rs",
    "make_checks.rs",
    "make_cli.rs",
    "make_feed.rs",
    "make_gate.rs",
    "make_gate_tunnel.rs",
    "make_pin.rs",
    "make_plan.rs",
    "make_runner.rs",
    "make_runner_shape.rs",
    "make_script.rs",
    "make_three_parts.rs",
    "make_three_plate.rs",
    "material.rs",
    "mcp.rs",
    "mesh.rs",
    "page.rs",
    "picture.rs",
    "picture_size.rs",
    "render_cli.rs",
    "rotational.rs",
    "rotational_part.rs",
    "rotational_size.rs",
    "rubber.rs",
    "rubber_knife.rs",
    "rubber_part.rs",
    "rules.rs",
    "score.rs",
    "settings.rs",
    "shop.rs",
    "silicone.rs",
    "silicone_findings.rs",
    "silicone_script.rs",
    "silicone_vents.rs",
    "weld.rs",
];

/// What reads as words but is no text, as (file, literal): the angle of a SolidCraft step.
const NOT_TEXT: [(&str, &str); 1] = [("draft.rs", "{} deg")];

/// Every literal of the crate's code as (file, line, literal), without its unit tests and the
/// catalogs themselves.
fn code() -> Vec<(String, usize, String)> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut out = Vec::new();
    for path in sources(&src) {
        let name = path.strip_prefix(&src).expect("in src");
        let name = name.to_string_lossy().replace('\\', "/");
        if name.ends_with("tests.rs") || name.starts_with("catalog/") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("source");
        let text = text.split("#[cfg(test)]\nmod tests {").next();
        for (line, literal) in literals(text.unwrap_or_default()) {
            if !NOT_TEXT.contains(&(name.as_str(), literal.as_str())) {
                out.push((name.clone(), line, literal));
            }
        }
    }
    assert!(out.len() > 1000, "only {} literals found", out.len());
    out
}

#[test]
fn no_text_is_written_in_the_code_of_a_moved_file() {
    let code = code();
    let wrong: Vec<String> = code
        .iter()
        .filter(|(file, _, s)| reads_as_text(s) && !NOT_YET.contains(&file.as_str()))
        .map(|(file, line, s)| format!("{file}:{line}: \"{s}\""))
        .collect();
    assert!(
        wrong.is_empty(),
        "move these texts to src/catalog/en.rs:\n{}",
        wrong.join("\n")
    );
    for known in NOT_YET {
        let still = code.iter().any(|(f, _, s)| f == known && reads_as_text(s));
        assert!(still, "{known} has no text in its code: take it out");
    }
}

#[test]
fn every_id_in_the_code_has_a_text_and_every_text_is_used() {
    let ids: BTreeSet<&str> = CATALOGS.english.iter().map(|(id, _)| *id).collect();
    let group = |id: &str| id.split('.').next().unwrap_or_default().to_string();
    let groups: BTreeSet<String> = ids.iter().map(|id| group(id)).collect();
    let code = code();
    let used: BTreeSet<&str> = code.iter().map(|(_, _, s)| s.as_str()).collect();
    for (file, line, s) in &code {
        let shaped = s.contains('.')
            && s.chars()
                .all(|c| c.is_ascii_lowercase() || "._".contains(c));
        if shaped && groups.contains(&group(s)) {
            assert!(ids.contains(s.as_str()), "{file}:{line}: no text `{s}`");
        }
    }
    let unused: Vec<_> = ids.iter().filter(|id| !used.contains(**id)).collect();
    assert!(unused.is_empty(), "no code uses {unused:?}");
}

#[test]
fn the_catalogs_are_well_formed() {
    let problems = CATALOGS.problems();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// A placeholder that the code does not fill stays in the text, so no finding may show one.
#[test]
fn every_placeholder_of_a_finding_is_filled() {
    let names: BTreeSet<&str> = CATALOGS
        .english
        .iter()
        .flat_map(|(_, t)| findings::catalog::placeholders(t))
        .collect();
    let pa66 = |part: &'static str| {
        let s = Settings {
            material: "pa66-gf".into(),
            texture_depth: Some(0.025),
            ..Default::default()
        };
        (part, s)
    };
    let mut cases = [
        "parts/boss",
        "parts/draft",
        "parts/hole_edge",
        "parts/rib",
        "parts/undercut",
        "parts/wall_uniform",
        "test-parts/boss_pair_near",
        "test-parts/boss_wall_near",
        "test-parts/gusset_sharp",
        "test-parts/gusset_tall",
        "test-parts/pin_blind_deep",
        "test-parts/hinge_short",
        "test-parts/snap_root_thick",
        "test-parts/snap_root_tight",
    ]
    .map(pa66);
    // What the user marks: shut-off faces, threads, a hinge and two snap-fit arms.
    cases[0].1.shutoff_faces = vec![0, 1, 2, 3];
    cases[0].1.threads = parse_threads("F6:0.5;F8:0.5").expect("threads");
    cases[11].1.hinges = vec![vec![6, 12, 13]];
    cases[12].1.snap_arms = vec![(0..7).collect()];
    cases[13].1.snap_arms = vec![(0..7).collect()];
    let mut seen = 0;
    let mut rules = BTreeSet::new();
    for (part, s) in cases {
        let path = common::data(&format!("{part}.brep.json"));
        let c = mold::check_file(&path, &s).expect("check");
        for f in &c.report.findings {
            let text = format!("{f:?} {:?}", c.hinges);
            for name in &names {
                assert!(!text.contains(&format!("{{{name}}}")), "{path}: {text}");
            }
            rules.insert(f.rule_id.clone());
            seen += 1;
        }
    }
    for rule in [
        "MOLD-DRAFT-SHUTOFF",
        "MOLD-HINGE",
        "MOLD-SNAP",
        "MOLD-SNAP-ROOT",
        "MOLD-THREAD",
    ] {
        assert!(rules.contains(rule), "no finding of {rule}: {rules:?}");
    }
    assert!(seen > 30, "only {seen} findings");
}

/// The panel and the shop report leave out the step that a draft fix carries for a script.
#[test]
fn a_fix_is_cut_before_its_solidcraft_step() {
    let c = mold::check_file(&common::data("parts/draft.brep.json"), &Default::default());
    let c = c.expect("check");
    let fix = |f: &findings::Finding| f.suggestions.first().map(|s| s.fix.clone());
    let fixes: Vec<String> = c.report.findings.iter().filter_map(fix).collect();
    let with_step: Vec<&String> = fixes.iter().filter(|f| f.contains("solid.draft")).collect();
    assert!(!with_step.is_empty(), "{fixes:?}");
    for f in with_step {
        let people = without_step(f);
        assert!(people.ends_with("about the parting plane"), "{people}");
    }
    assert_eq!(without_step("Add a rib."), "Add a rib.");
}

#[test]
fn a_text_is_filled_and_an_unknown_language_gives_english() {
    assert_eq!(
        tf("boss.cored", &[("d", &"8.00"), ("hole", &"4.00")]),
        "D8.00 boss with a D4.00 hole"
    );
    assert_eq!(
        CATALOGS.text("de", "corner.sharp.measure"),
        "inside radius 0 mm"
    );
}
