//! A failed run in plain words with what to do, as the panel shows it, and the memory check
//! before a rating (CamCraftLabs#315).

use machinability::Settings;
use machinability::text::with_language;
use machinability_plugin::failure::{
    BYTES_PER_SAMPLE, FIXED_BYTES, Failure, Plain, check_memory, fix_status, jaws_status,
    memory_need, plain, rate_cells,
};
use machinability_plugin::report::Cell;
use machinability_plugin::text::{CATALOGS, label, t, tf};
use machinability_plugin::{Memory, rate_within};

const USE_THE_CLI: &str = "Export the design to a STEP file and rate it with the machinability command-line tool or web page, which have no plugin limits.";

fn step(rel: &str) -> String {
    let path = format!(
        "{}/../../data/machinability/{rel}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(path).expect("STEP file")
}

fn text(cells: &[(String, Cell)], path: &str) -> String {
    match cells.iter().find(|(p, _)| p == path) {
        Some((_, Cell::Text(t))) => t.clone(),
        other => panic!("{path}: {other:?}"),
    }
}

#[test]
fn every_failure_says_what_to_do() {
    let all = [
        Failure::PermissionDenied("file group".into()),
        Failure::CommandFailed {
            command: "file.export_step".into(),
            reason: "no such folder".into(),
        },
        Failure::CommandFailed {
            command: "model.faces".into(),
            reason: "busy".into(),
        },
        Failure::LimitExceeded("read over 1 MiB".into()),
        Failure::InvalidInput {
            field: "params".into(),
            reason: "stock: give X, Y and Z".into(),
        },
        Failure::InvalidInput {
            field: "row".into(),
            reason: "click a sharp corner in the panel's findings first".into(),
        },
        Failure::Trap("unreachable".into()),
        Failure::Cancelled,
        Failure::Unsupported(t("error.no_body").into()),
        Failure::Unsupported("the part has no MACH-SHARP-CORNER finding to fix".into()),
    ];
    for f in &all {
        let p = plain(f);
        assert!(!p.problem.is_empty() && !p.todo.is_empty(), "{f:?}: {p:?}");
        // One sentence, capitalised, ending with a full stop.
        assert!(p.problem.ends_with('.'), "{p:?}");
        assert!(
            p.problem.chars().next().is_some_and(char::is_uppercase),
            "{p:?}"
        );
        assert!(p.todo.ends_with('.'), "{p:?}");
    }
    let p = plain(&all[1]);
    assert!(
        p.problem
            .contains("export the design to STEP: no such folder"),
        "{p:?}"
    );
    assert!(p.todo.contains("work folder"), "{p:?}");
    assert!(plain(&all[0]).todo.contains("Install the plugin again"));
    assert!(plain(&all[4]).todo.contains("Settings"));
    assert!(plain(&all[5]).todo.contains("click the finding"));
    assert!(plain(&all[8]).todo.contains("solid body"));
    assert_eq!(plain(&all[3]).todo, USE_THE_CLI);
    let triangles = tf("error.too_large", &[("most", &80)]);
    assert_eq!(plain(&Failure::Unsupported(triangles)).todo, USE_THE_CLI);
}

/// Each refusal of **Show jaws** (component/show_jaws.rs) with advice that fits it, in every
/// language (CamCraftLabs#1273): no setting is wrong in a design that holds fixtures only.
#[test]
fn a_refusal_of_show_jaws_gives_advice_that_fits() {
    let refused = |field: &str, reason: &str| {
        plain(&Failure::InvalidInput {
            field: field.into(),
            reason: reason.into(),
        })
    };
    let fixtures = refused("bodies", t("error.jaws.noparts"));
    assert_eq!(
        jaws_status(&fixtures),
        "Not drawn, the design is as it was. The design has no part to draw jaws round: it holds fixtures only. Add a part or open a design with one, then press Show jaws again."
    );
    for field in ["jaws", "step", "analyze"] {
        let todo = refused(field, "no").todo;
        assert_eq!(
            todo,
            "Change the part, the way to hold it or the settings, then press Show jaws again."
        );
    }
    for (code, _) in CATALOGS.others {
        with_language(code, || {
            let button = label("entry.show-jaws.title");
            for field in ["bodies", "jaws"] {
                let todo = refused(field, "no").todo;
                assert!(todo.contains(button), "{code} {field}: {todo}");
            }
            // The rating's own words and advice for a part over the triangle limit.
            let large = plain(&Failure::Unsupported(tf(
                "error.too_large",
                &[("most", &80)],
            )));
            assert_eq!(large.todo, t("failure.limit.todo"), "{code}");
        });
    }
}

#[test]
fn a_failed_rating_fills_the_summary_not_an_empty_panel() {
    let p = Plain {
        problem: "SolidCraft could not export the design to STEP: no such folder.".into(),
        todo: "Check the work folder.".into(),
    };
    let cells = rate_cells(&p);
    // The answer is that it is not checked, and the status says so (CamCraftLabs#1386).
    assert_eq!(text(&cells, "/summary/0/label"), "Not checked yet");
    assert!(text(&cells, "/status/0/label").starts_with("Not rated"));
    let step = text(&cells, "/step/0/text");
    assert!(p.problem.starts_with(&step), "the tab Fix says why: {step}");
    // The problem and what to do fill the list in whole rows (CamCraftLabs#309), each row at
    // most one panel row wide.
    let list: Vec<String> = (0..)
        .map_while(|i| {
            cells
                .iter()
                .find(|(path, _)| *path == format!("/findings/{i}/text"))
                .map(|(_, c)| match c {
                    Cell::Text(t) => t.clone(),
                    other => panic!("{other:?}"),
                })
        })
        .collect();
    assert_eq!(list.join(" "), format!("{} {}", p.problem, p.todo));
    assert!(
        list.iter()
            .all(|r| r.chars().count() <= machinability_plugin::panel::WIDTH)
    );
    // Nothing of the old rating's tables.
    let tables = [
        "/summary/",
        "/status/",
        "/say-fix/",
        "/say-all/",
        "/step/",
        "/findings/",
        "/make/",
    ];
    assert!(
        cells
            .iter()
            .all(|(path, _)| tables.iter().any(|t| path.starts_with(t)))
    );
    let status = fix_status(&p);
    assert!(
        status.starts_with("Not fixed, the design is as it was."),
        "{status}"
    );
    assert!(
        status.contains(&p.problem) && status.contains(&p.todo),
        "{status}"
    );
}

#[test]
fn a_design_too_large_for_the_memory_is_refused_in_plain_words() {
    assert_eq!(check_memory(10 << 20, 20 << 20, 512 << 20), Ok(()));
    let e = check_memory(700 << 20, 400 << 20, 512 << 20).expect_err("refused");
    assert!(e.contains("about 700 MiB"), "{e}");
    assert!(e.contains("400 MiB left of the 512 MiB"), "{e}");
    let p = plain(&Failure::Unsupported(e));
    assert_eq!(p.todo, USE_THE_CLI);
    assert!(p.problem.starts_with("This design is too large"), "{p:?}");
}

#[test]
fn the_estimate_covers_the_measured_peak_and_refuses_before_the_analysis() {
    let text = step("solidcraft/slot_plate.step");
    let brep = machinability_web::step::read(&text).expect("read");
    let need = memory_need(&brep, &Settings::default());
    // tests/memory.rs measures the slot plate's rating at about 17 MB: the estimate is above
    // it, so a design that fits is not refused, and within a few times of it.
    assert!(need > 20_000_000 && need < 80_000_000, "{need}");
    assert!(need > FIXED_BYTES + BYTES_PER_SAMPLE * 100_000, "{need}");
    let s = Settings::default();
    let tight = Memory {
        free: need - 1,
        limit: 512 << 20,
    };
    let e = rate_within(&text, &s, &["Plate".into()], &[], Some(tight))
        .err()
        .expect("refused");
    assert!(e.contains("too large for the plugin's memory"), "{e}");
    let room = Memory {
        free: need,
        limit: 512 << 20,
    };
    assert!(rate_within(&text, &s, &["Plate".into()], &[], Some(room)).is_ok());
}

/// The guide names the failures the panel cannot show, and the decision index says what the
/// decision file says about the request (#318 review).
#[test]
fn the_docs_name_what_the_panel_cannot_show_and_the_request_as_decided() {
    let guide = include_str!("../../../docs/machinability-plugin.md");
    let para = guide
        .lines()
        .find(|l| l.starts_with("- **When a run from the panel fails**"))
        .expect("guide paragraph");
    assert!(
        para.contains("a hole or radius fix that fails after its edit"),
        "{para}"
    );
    // A corner fix takes its fillet back and says so in the panel (CamCraftLabs#461).
    assert!(
        para.contains("is taken back first and says so in the panel too"),
        "{para}"
    );
    assert!(para.contains("runs out of memory or fuel"), "{para}");

    let file = include_str!("../../../docs/decisions/315-plugin-memory.md");
    let row = file
        .lines()
        .find(|l| l.starts_with("summary: "))
        .expect("summary");
    let mib = machinability_plugin::manifest::MEMORY_MIB;
    assert!(row.contains(&format!("{mib} MiB")), "{row}");
    assert!(!row.contains("about twice"), "{row}");
    assert!(
        row.contains("ten times") && row.contains("48.5 MiB"),
        "{row}"
    );
    assert!(row.contains("open for the owner"), "{row}");

    assert!(file.contains("**Open for the owner:** item 1"), "{file}");
    assert!(file.contains("peaks at 45.5 MiB") && file.contains("48.5 MiB"));
}

/// After a failed rating the say lists say what to do: the press that failed is not answered by
/// pressing again (CamCraftLabs#1498).
#[test]
fn a_failed_rating_says_what_to_do_above_the_lists() {
    let p = Plain {
        problem: "SolidCraft could not export the design to STEP: no such folder.".into(),
        todo: "Check the work folder.".into(),
    };
    let cells = rate_cells(&p);
    for bind in ["/say-fix/", "/say-all/"] {
        let rows: Vec<String> = (0..)
            .map_while(|i| {
                cells
                    .iter()
                    .find(|(path, _)| *path == format!("{bind}{i}/label"))
                    .map(|(_, c)| match c {
                        Cell::Text(t) => t.clone(),
                        other => panic!("{other:?}"),
                    })
            })
            .collect();
        let joined = rows.join(" ");
        assert!(joined.contains("Check the work folder"), "{bind}: {joined}");
        assert!(
            !joined.contains("Press Check part first"),
            "{bind}: {joined}"
        );
    }
}
