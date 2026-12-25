//! The bosses with rounded tops of CamCraftLabs#1229, through the plugin's own STEP path: the
//! medallion says its whole height, and every boss of the audit's matrix gives its whole height,
//! straight and turned with its pull. The parts of `data/mold/round-tops/` are made by
//! tools/mold-parts/make_round_tops.py with SolidCraft headless, as the audit of the issue made
//! them; a round whose torus would cross itself comes from SolidCraft as a B-spline, as in the
//! audit's parts. Provenance: our own test input.

use mold::bosses;
use serde_json::json;

fn data(rel: &str) -> String {
    format!("{}/../../data/mold/{rel}", env!("CARGO_MANIFEST_DIR"))
}

/// The medallion read from its STEP file by the plugin says the whole height of its raised
/// center: 1.6 mm, not 0.6 (CamCraftLabs#1229).
#[test]
fn the_medallion_read_from_its_step_by_the_plugin_says_the_whole_height() {
    let step = std::fs::read_to_string(data("examples/medallion.step")).expect("medallion.step");
    let checked = moldability_plugin::check(
        &step,
        &mold::Settings::default(),
        &["medallion".to_string()],
        &[],
    )
    .expect("check");
    let boss = checked
        .check
        .report
        .findings
        .iter()
        .find(|f| f.rule_id == "MOLD-BOSS")
        .expect("a MOLD-BOSS finding");
    assert!(boss.what.contains("1.6 mm high"), "{}", boss.what);
}

/// The matrix of the audit: radius 3 to 12 mm, 1.6, 5 and 10 mm high, the top edge rounded by
/// 0.5 to 2 mm, each part straight (pull +Z) and turned 30 degrees about Y with its pull; and
/// larger bosses, whose mesh lies further off the surface: B-spline rounds of 3 to 11.7 mm, a
/// torus that starts with a leaning triangle (radius 20, rounded 3), and a post on a rounded boss,
/// which does not raise it. Every boss gives its whole height through the plugin's STEP path.
#[test]
fn every_round_top_boss_gives_its_whole_height_straight_and_turned() {
    let dir = format!("{}/../../data/mold/round-tops", env!("CARGO_MANIFEST_DIR"));
    let mut files: Vec<String> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{dir}: {e}"))
        .map(|e| e.expect("entry").file_name().into_string().expect("a name"))
        .filter(|f| f.ends_with(".step"))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no parts in data/mold/round-tops");
    let mut wrong = Vec::new();
    for f in &files {
        let step = std::fs::read_to_string(format!("{dir}/{f}")).expect("step");
        let brep = moldability_plugin::read_step(&step).unwrap_or_else(|e| panic!("{f}: {e}"));
        let (want_r, want_h) = from_name(f);
        match bosses::find(&brep)
            .iter()
            .find(|b| (b.radius - want_r).abs() < 1e-6)
        {
            None => wrong.push(format!("{f}: no boss of radius {want_r}")),
            Some(b) if (b.height - want_h).abs() > 1e-6 => {
                wrong.push(format!("{f}: {} mm high, want {want_h}", b.height))
            }
            Some(_) => {}
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The finding of the plugin carries the whole height too, straight and turned: a boss of
/// radius 3, 5 mm high, rounded 1.5 (a round SolidCraft gives as a B-spline) and one of radius
/// 12, rounded 1 (a torus), each say "5.0 mm high", with the pull turned with the part. So do
/// larger ones: radius 6 with a B-spline round of 3 and radius 20 with a torus of 3.
#[test]
fn the_finding_of_a_round_top_boss_says_the_whole_height() {
    // The pull turned 30 degrees about Y, as the turned parts are.
    let tilted = "0.5,0,0.8660254037844386";
    for (name, pull, height) in [
        ("boss_r3_h5_f1p5.step", "+z", "5.0 mm high"),
        ("boss_r3_h5_f1p5_t30.step", tilted, "5.0 mm high"),
        ("boss_r12_h5_f1.step", "+z", "5.0 mm high"),
        ("boss_r12_h5_f1_t30.step", tilted, "5.0 mm high"),
        ("boss_r6_h3p2_f3.step", "+z", "3.2 mm high"),
        ("boss_r6_h10_f3_t30.step", tilted, "10.0 mm high"),
        ("boss_r20_h3p2_f3_t30.step", tilted, "3.2 mm high"),
    ] {
        let step = std::fs::read_to_string(data(&format!("round-tops/{name}")))
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let s = moldability_plugin::options::settings(&json!({"pull": pull}))
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let checked = moldability_plugin::check(&step, &s, &["Boss".to_string()], &[])
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let boss = checked
            .check
            .report
            .findings
            .iter()
            .find(|f| f.rule_id == "MOLD-BOSS")
            .unwrap_or_else(|| panic!("{name}: no MOLD-BOSS finding"));
        assert!(boss.what.contains(height), "{name}: {}", boss.what);
    }
}

/// The radius and the height of a part from its name, boss_r3_h1p6_f0p5[_post][_t30].step.
fn from_name(f: &str) -> (f64, f64) {
    let stem = f.trim_end_matches(".step").trim_end_matches("_t30");
    let field = |tag: &str| -> f64 {
        stem.split(tag)
            .nth(1)
            .and_then(|s| s.split('_').next())
            .unwrap_or_else(|| panic!("{f}: no {tag} in the name"))
            .replace('p', ".")
            .parse()
            .unwrap_or_else(|e| panic!("{f}: {tag}: {e}"))
    };
    (field("_r"), field("_h"))
}
