//! The catalog of the mold findings (CamCraftLabs#711): a file whose texts are in the catalog has
//! none in its code, every id in the code has a text, and every text of the catalog is used.
//! Provenance: our own tests.

#[path = "../../plugin-panel/tests/code_text/mod.rs"]
mod code_text;
mod common;
mod data_ids;
mod filled;
mod make_common;
mod markup;
mod roto_shapes;

use code_text::{literals, sources};
use filled::assert_filled;
use markup::is_text;
use mold::Settings;
use mold::catalog::{CATALOGS, COUNTED, tf, without_step};
use mold::thread::parse_threads;
use serde_json::json;
use std::collections::BTreeSet;
use std::path::Path;

/// Each pending module owns its exemption file; migrating it removes only that file.
fn pending() -> BTreeSet<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::read_dir(root.join("tests/catalog_pending"))
        .expect("pending catalog directory")
        .filter_map(|entry| {
            let entry = entry.expect("pending catalog entry");
            assert!(entry.file_type().expect("entry type").is_file());
            let name = entry.file_name().into_string().expect("UTF-8 module name");
            if name == "README.md" {
                return None;
            }
            let module = name.strip_suffix(".txt").expect(".txt exemption file");
            assert!(module.ends_with(".rs"), "expected Rust module: {name}");
            assert!(root.join("src").join(module).is_file(), "no source: {name}");
            Some(module.to_owned())
        })
        .collect()
}

/// What reads as words but is no text, as (file, literal): the angle of a SolidCraft step, a
/// path in a serde attribute, the name of a body that a later step of the script asks for, the id
/// of a video, and the commands that the page shows as code.
const NOT_TEXT: [(&str, &str); 25] = [
    // The words of the command line that `without_command` takes out of a refusal.
    ("catalog.rs", "mold make: "),
    ("catalog.rs", "mold make"),
    ("catalog.rs", "--gate "),
    ("check.rs", "Option::is_none"),
    ("check.rs", "Vec::is_empty"),
    ("data.rs", "read 20"),     // Citation metadata marker, not display text.
    ("material.rs", "read 20"), // Citation metadata marker, not display text.
    ("draft.rs", "{} deg"),
    ("make_plan.rs", "Option::is_none"),
    ("make_plan.rs", "String::is_empty"),
    ("make_runner_shape.rs", "Option::is_none"),
    ("make_script.rs", "{} deg"),
    ("make_script.rs", "Mold"),
    ("make_script.rs", "Tool {i}"),
    ("page.rs", "<code>mold make</code>"),
    ("page.rs", "<code>mold make --process</code>"),
    ("page.rs", "<code>--machine</code>"),
    ("pour.rs", "IrS_-NalXt0"),
    ("pour.rs", "Gt_eLBkGRSc"),
    ("pour.rs", "XrIK-8stoiE"),
    // Markers that rules.rs matches in the data: the start of an own rule's source, a page
    // cited by section, and the date a web page was read.
    ("rules.rs", "Own rule"),
    ("rules.rs", "section "),
    ("rules.rs", "read 20"),
    ("silicone.rs", "Option::is_none"),
    ("silicone_script.rs", "Mold (1)"),
];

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
    let pending = pending();
    let wrong: Vec<String> = code
        .iter()
        .filter(|(file, _, s)| is_text(s) && !pending.contains(file))
        .map(|(file, line, s)| format!("{file}:{line}: \"{s}\""))
        .collect();
    assert!(
        wrong.is_empty(),
        "move these texts to src/catalog/en.rs:\n{}",
        wrong.join("\n")
    );
    for known in &pending {
        let still = code.iter().any(|(f, _, s)| f == known && is_text(s));
        assert!(still, "{known} has no text in its code: take it out");
    }
}

#[test]
fn every_id_in_the_code_has_a_text_and_every_text_is_used() {
    let ids: BTreeSet<&str> = CATALOGS.english.iter().map(|(id, _)| *id).collect();
    // The derived ids of the counted pairs: `x.few` and `x.many` are only in the catalogs of the
    // languages whose counts need them (CamCraftLabs#1107).
    let derived: BTreeSet<&str> = COUNTED.iter().flat_map(|row| [row.1, row.2]).collect();
    let group = |id: &str| id.split('.').next().unwrap_or_default().to_string();
    let groups: BTreeSet<String> = ids.iter().map(|id| group(id)).collect();
    let code = code();
    let used: BTreeSet<&str> = code.iter().map(|(_, _, s)| s.as_str()).collect();
    for (file, line, s) in &code {
        let shaped = s.contains('.')
            && s.chars()
                .all(|c| c.is_ascii_lowercase() || "._".contains(c));
        if shaped && groups.contains(&group(s)) && !derived.contains(s.as_str()) {
            assert!(ids.contains(s.as_str()), "{file}:{line}: no text `{s}`");
        }
    }
    let unused: Vec<_> = ids.iter().filter(|id| !used.contains(**id)).collect();
    assert!(unused.is_empty(), "no code uses {unused:?}");
}

#[test]
fn the_catalogs_are_well_formed() {
    // Another language's catalog may also hold the texts of the data files (CamCraftLabs#711).
    let problems = data_ids::catalog_problems(&CATALOGS);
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

/// The same for rotational molding (tight corners, a narrow rib, a large flat top) and for the
/// silicone molds, with the notes and the command scripts that a mold has.
#[test]
fn every_placeholder_of_rotational_molding_and_a_silicone_mold_is_filled() {
    let s = Settings {
        process: mold::rotational::PROCESS.into(),
        material: "hdpe".into(),
        parting: Some(100.0),
        ..Default::default()
    };
    let box_ = roto_shapes::hollow_box(2.0, 10.0, 0.0);
    let c = mold::check("box", &box_, &s).expect("check");
    let rules: BTreeSet<&str> = c.report.findings.iter().map(|f| &*f.rule_id).collect();
    for rule in ["ROTO-CORNER", "ROTO-PASSAGE", "ROTO-PANEL"] {
        assert!(rules.contains(rule), "no finding of {rule}: {rules:?}");
    }
    let mut texts = vec![format!("{:?} {:?}", c.report.findings, c.draft_script)];
    // No source gives the shrinkage of the metal, so the user does.
    for (process, material, silicone, shrink) in [
        ("resin-silicone", "smooth-cast-300", "mold-star", None),
        (
            "pewter-silicone",
            "pewter-low-melt",
            "mold-max-60",
            Some(0.5),
        ),
    ] {
        let mut s = make_common::silicone_settings("boss", process, material, silicone);
        s.shrink_pct = shrink;
        let m = mold::silicone::make("boss", &make_common::part("boss"), &s).expect("make");
        let (mold, part) = (
            mold::silicone_script::script(&m.plan),
            mold::silicone_script::part_script(&m.plan),
        );
        texts.push(format!("{m:?} {mold} {part}"));
    }
    assert_filled(&texts);
}

/// The same for the mold in each epoxy, with the shrinkage of the data and one that the user
/// gives, and for the tool and the errors of the MCP server.
#[test]
fn every_placeholder_of_an_epoxy_mold_and_the_mcp_server_is_filled() {
    let mut texts = Vec::new();
    for epoxy in ["sika-ec415", "sika-ec433", "sika-ec439", "epoxacast655"] {
        for shrink in [None, Some(2.0)] {
            let mut s = make_common::epoxy_settings("clean", "morgan-g100t", "pp", epoxy);
            s.shrink_pct = shrink;
            let m = mold::make::make("clean", &make_common::part("clean"), &s).expect("make");
            let rules: BTreeSet<&str> = m.report.findings.iter().map(|f| &*f.rule_id).collect();
            assert!(rules.contains("EPOXY-LIMITS"), "{epoxy}: {rules:?}");
            texts.push(format!("{m:?}"));
        }
    }
    let tool = "tools/call";
    for (method, params) in [
        ("tools/list", json!({})),
        ("nope", json!({})),
        (tool, json!({ "name": "nope" })),
        (tool, json!({ "name": "check_part" })),
        (
            tool,
            json!({ "name": "check_part", "arguments": { "path": "p", "parting": "x" } }),
        ),
        (
            tool,
            json!({ "name": "check_part", "arguments": { "path": "p", "load_faces": 1 } }),
        ),
        (
            tool,
            json!({ "name": "check_part", "arguments": { "path": "p", "load_faces": ["x"] } }),
        ),
    ] {
        let line = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
        texts.push(mold::mcp::handle(&line.to_string()).expect("a reply"));
    }
    texts.push(mold::mcp::handle("{bad").expect("a reply"));
    assert_filled(&texts);
}

/// The same for the page (with a mold, without a machine, of a casting), the shop report and the
/// errors of the command line.
#[test]
fn every_placeholder_of_the_page_the_report_and_the_command_line_is_filled() {
    let run = |args: &[&str]| {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        mold::render_cli::run(&args).unwrap_or_else(|e| e)
    };
    let part = common::data("parts/clean.brep.json");
    let mut texts = Vec::new();
    for (options, want) in [
        (
            &["--page", "--machine", "morgan-g100t"][..],
            "A two-plate mold",
        ),
        (&["--page"], "No machine was given"),
        (
            &[
                "--page",
                "--process",
                "gravity-sand",
                "--material",
                "aluminium-a356",
            ],
            "This page checks the part only",
        ),
        (&["--view", "top"], "seen from the Top view"),
        (&["--view"], "--view needs a value"),
        (&["--nope"], "unknown argument --nope"),
        (
            &["--process", "gravity-sand"],
            "give the metal with --material",
        ),
        (&["--pull", "q"], "pull 'q'"),
        (&["--pull", "0,0,0"], "not all zero"),
        (&["--gate", "q"], "point 'q'"),
        (&["--gate", "1,2"], "three numbers"),
        (&["--load", "q"], "faces 'q'"),
        (&["--side-action", "q"], "side action: pull 'q'"),
        (&["--snap", "q"], "snap arm: faces 'q'"),
        (&["--texture", "q"], "texture 'q': the depth"),
        (&["--texture", "1:q"], "texture '1:q': faces"),
        (&["--texture", "25"], "deg of draft, which no wall can have"),
    ] {
        let text = run(&[&[part.as_str()], options].concat());
        assert!(text.contains(want), "{options:?}: {text}");
        texts.push(text);
    }
    let c = mold::check_file(&common::data("parts/draft.brep.json"), &Default::default());
    let c = c.expect("check");
    let report = mold::shop::report(&c, &mold::shop::face_numbers(&c));
    texts.push(report.to_markdown());
    assert_filled(&texts);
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
        CATALOGS.text("xx", "corner.sharp.measure"),
        "inside radius 0 mm"
    );
}
