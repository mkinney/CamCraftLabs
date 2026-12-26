//! The docked panel's text (CamCraftLabs#309): rows that fit its width, the findings grouped by
//! rule with titles and points, groups that open, a rule that shows only its own findings, a
//! fix area that follows the chosen row, and the run log.

use machinability::Settings;
use machinability::fix::Pick;
use machinability_plugin::list::{self, Kind, Saved, View, none_found};
use machinability_plugin::panel::{self, STATUS_ROWS, WIDTH};
use machinability_plugin::report::{Cell, screen};
use machinability_plugin::text::severity;
use machinability_plugin::{fix, rate, runlog};

fn read(rel: &str) -> String {
    let p = format!(
        "{}/../../data/machinability/{rel}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"))
}

/// The slot plate as the data's expected counts rate it: six sides and a 1 mm tool.
fn slot_plate() -> list::Model {
    let s = Settings {
        tool_min_radius: 1.0,
        directions: machinability::settings::six_axes(),
        ..Settings::default()
    };
    rate(
        &read("solidcraft/slot_plate.step"),
        &s,
        &["Body1".into()],
        &[],
    )
    .expect("rate")
    .model
}

/// The reply says what the list shows first (the CI case rate-grouped-slot-plate.json).
#[test]
fn the_reply_summarizes_the_list() {
    let s = Settings {
        tool_min_radius: 1.0,
        directions: machinability::settings::six_axes(),
        ..Settings::default()
    };
    let r = rate(
        &read("solidcraft/slot_plate.step"),
        &s,
        &["Body1".into()],
        &[],
    )
    .expect("rate");
    println!("list: {}", r.reply["list"]);
    assert_eq!(r.reply["list"]["rule_rows"], 2);
    // Two rules, their two groups and the thin wall's place; a long text takes two rows.
    assert_eq!(r.reply["list"]["rows"], 8);
    assert_eq!(
        r.reply["list"]["first_rule"],
        r.model.rules[0].rule_id.as_str()
    );
    let groups = r.reply["groups"].as_array().expect("groups");
    assert_eq!(
        groups
            .iter()
            .map(|g| g["count"].as_u64().unwrap_or(0))
            .sum::<u64>(),
        73
    );
}

/// The (id, text, indent) rows of a list's cells.
fn rows(cells: &[(String, Cell)]) -> Vec<(String, String, i64)> {
    let text = |p: &str| match cells.iter().find(|(k, _)| k == p).map(|(_, c)| c) {
        Some(Cell::Text(t)) => t.clone(),
        _ => String::new(),
    };
    let mut out = Vec::new();
    for k in 0.. {
        let id = format!("/findings/{k}/id");
        if !cells.iter().any(|(p, _)| *p == id) {
            break;
        }
        let indent = match cells
            .iter()
            .find(|(p, _)| *p == format!("/findings/{k}/indent"))
        {
            Some((_, Cell::Integer(n))) => *n,
            _ => -1,
        };
        out.push((text(&id), text(&format!("/findings/{k}/text")), indent));
    }
    out
}

/// The first row of each thing: a long text goes on in a next row with the same id.
fn firsts(mut rows: Vec<(String, String, i64)>) -> Vec<(String, String, i64)> {
    rows.dedup_by(|next, row| next.0 == row.0);
    rows
}

fn all_fit(cells: &[(String, Cell)]) {
    for (p, c) in cells {
        if let Cell::Text(t) = c
            && p.ends_with("/text")
        {
            assert!(t.chars().count() <= WIDTH, "{p}: {t}");
        }
    }
}

#[test]
fn long_text_breaks_into_rows_that_fit() {
    let t = "Rounded 72 corners with R4. Score 39 → 91. Undo to go back.";
    let r = panel::wrap(t, WIDTH);
    assert!(r.len() > 1 && r.iter().all(|x| x.chars().count() <= WIDTH));
    assert_eq!(r.join(" "), t);
    let cut = panel::rows_of(&t.repeat(5), 2);
    assert_eq!(cut.len(), 2);
    assert!(cut[1].ends_with("...") && cut[1].chars().count() <= WIDTH);
    // A word longer than a row is cut, not lost.
    assert_eq!(panel::wrap(&"x".repeat(50), WIDTH).concat(), "x".repeat(50));
}

/// The status is always the same number of rows, so a short one replaces a long one.
#[test]
fn the_status_has_a_fixed_number_of_rows() {
    for t in ["ok", &"word ".repeat(60)] {
        let cells = panel::status(t);
        assert_eq!(cells.len(), 2 * STATUS_ROWS, "{t}");
        all_fit(&cells);
    }
}

#[test]
fn the_page_severity_words_and_short_places() {
    assert_eq!(severity("will_fail"), "Cannot be made as designed");
    assert_eq!(severity("costly"), "Costly");
    assert_eq!(
        panel::short_place("edge between face 10 and face 13 at (18.0, 26.0, 2.0)"),
        "faces 10 and 13 at (18, 26, 2)"
    );
    assert_eq!(panel::mm(3.9), "3.9");
    assert_eq!(panel::mm(4.0), "4");
}

/// The owner's slot plate: one row per rule with its title, places and points, most points
/// first; the 72 sharp corners are one group whose places show only when it is opened.
#[test]
fn the_slot_plate_lists_rules_then_groups() {
    let m = slot_plate();
    let points: Vec<f64> = m.rules.iter().map(|r| r.points).collect();
    assert!(points.windows(2).all(|w| w[0] >= w[1]), "{points:?}");
    let sharp = m
        .rules
        .iter()
        .find(|r| r.rule_id == list::FIXABLE)
        .expect("sharp corners");
    assert_eq!(sharp.count, 72);
    assert!(
        list::rule_text(sharp).contains(": 72 places"),
        "{}",
        list::rule_text(sharp)
    );
    assert!(
        m.rules
            .iter()
            .any(|r| r.rule_id == "MACH-THIN-WALL" && r.count == 1)
    );
    let shut = list::rows(&m, &View::default());
    all_fit(&shut);
    let shut = firsts(rows(&shut));
    assert!(shut.len() < 10, "{shut:?}");
    assert!(
        shut.iter()
            .any(|(id, t, i)| id.starts_with('r') && *i == 0 && t.starts_with("Sharp"))
    );
    assert!(shut.iter().any(|(id, _, i)| id.starts_with('g') && *i == 1));
    // The thin wall's one place shows at once; the corners' 72 do not.
    assert_eq!(shut.iter().filter(|(_, _, i)| *i == 2).count(), 1);
    let ids: std::collections::BTreeSet<&String> = shut.iter().map(|(id, _, _)| id).collect();
    assert_eq!(ids.len(), shut.len(), "row ids are unique");

    // A click on the corners' group opens it; a second click closes it.
    let group = sharp.problems[0].id.clone();
    let open = list::clicked(&m, &View::default(), &group);
    assert_eq!(open.open.as_deref(), Some(group.as_str()));
    let opened = firsts(rows(&list::rows(&m, &open)));
    assert_eq!(opened.len(), shut.len() + sharp.problems[0].count);
    assert_eq!(list::clicked(&m, &open, &group), View::default());

    // A click on the thin-wall rule shows only that rule, until Show all.
    let wall = m
        .rules
        .iter()
        .find(|r| r.rule_id == "MACH-THIN-WALL")
        .expect("wall");
    let only = list::clicked(&m, &View::default(), &wall.id);
    assert_eq!(only.only.as_deref(), Some("MACH-THIN-WALL"));
    let shown = rows(&list::rows(&m, &only));
    assert!(
        shown.iter().all(|(_, t, _)| !t.starts_with("Sharp")),
        "{shown:?}"
    );
    assert_eq!(shown[0].0, wall.id);
}

/// After a click the status says where SolidCraft's see-through style is, in the status rows.
#[test]
fn a_click_says_where_the_see_through_style_is() {
    let hint = list::shown_status(true);
    assert!(
        hint.contains("Visual Style") && hint.contains("Wireframe"),
        "{hint}"
    );
    for t in [hint, list::shown_status(false)] {
        assert!(
            panel::rows_of(t, STATUS_ROWS + 1).len() <= STATUS_ROWS,
            "{t}"
        );
    }
}

/// The fix area follows the chosen row (CamCraftLabs#309): what Fix chosen rounds, or a rule's
/// suggested changes when it has no automatic fix.
#[test]
fn the_fix_area_follows_the_chosen_row() {
    let m = slot_plate();
    let none = list::chosen(&m, None);
    assert!(none[0].contains("all 72 with R1.3"), "{none:?}");
    let sharp = m
        .rules
        .iter()
        .find(|r| r.rule_id == list::FIXABLE)
        .expect("sharp");
    let place = sharp.problems[0].places[0].id.clone();
    assert!(list::chosen(&m, Some(&place))[0].contains("rounds this corner"));
    assert!(list::chosen(&m, Some(&sharp.problems[0].id))[0].contains("corners like this"));
    assert!(list::chosen(&m, Some(&sharp.id))[0].contains("all 72 sharp inside corners"));
    let wall = m
        .rules
        .iter()
        .find(|r| r.rule_id == "MACH-THIN-WALL")
        .expect("wall");
    let text = list::chosen(&m, Some(&wall.id));
    assert!(text[0].contains("has no automatic fix"), "{text:?}");
    assert!(
        text.len() >= 2 && text[1..].iter().all(|t| t.starts_with("- ")),
        "{text:?}"
    );
}

/// The panel's fix buttons on each kind of row.
#[test]
fn a_fix_button_picks_by_the_kind_of_row() {
    let m = slot_plate();
    let sharp = m
        .rules
        .iter()
        .find(|r| r.rule_id == list::FIXABLE)
        .expect("sharp");
    let place = &sharp.problems[0].places[0].id;
    let n = fix::row_number(place).expect("number");
    assert_eq!(list::kind(place), Some((Kind::Finding, n)));
    assert_eq!(
        fix::row_pick(place, false, Some(&m)),
        Ok(Pick::Numbers(vec![n]))
    );
    // A group (and Fix all like chosen on one of its places) takes exactly the places the
    // group's row counts.
    let problem = &sharp.problems[0];
    let numbers: Vec<usize> = problem
        .places
        .iter()
        .map(|p| fix::row_number(&p.id).expect("number"))
        .collect();
    assert_eq!(problem.findings, numbers);
    assert_eq!(problem.findings.len(), problem.count);
    assert_eq!(
        fix::row_pick(place, true, Some(&m)),
        Ok(Pick::Numbers(numbers.clone()))
    );
    assert_eq!(
        fix::row_pick(&problem.id, false, Some(&m)),
        Ok(Pick::Numbers(numbers.clone()))
    );
    assert_eq!(
        fix::row_pick(&problem.id, true, Some(&m)),
        Ok(Pick::Numbers(numbers))
    );
    // With no saved list (or one saved before the numbers were kept), the row id alone.
    assert_eq!(fix::row_pick(place, true, None), Ok(Pick::Like(n)));
    assert_eq!(fix::row_pick(&sharp.id, false, Some(&m)), Ok(Pick::All));
    let wall = m
        .rules
        .iter()
        .find(|r| r.rule_id == "MACH-THIN-WALL")
        .expect("wall");
    assert!(matches!(
        fix::row_pick(&wall.id, false, Some(&m)),
        Ok(Pick::Like(_))
    ));
    assert!(fix::row_pick("none0", false, Some(&m)).is_err());
    let refused = "finding 73 is MACH-THIN-WALL, not MACH-SHARP-CORNER";
    assert!(fix::no_fix_status(refused).is_some_and(|s| s.contains("suggested changes")));
    assert_eq!(fix::no_fix_status("the walls are too narrow"), None);
}

/// A part with no findings (CamCraftLabs#337): the one-line headline, the checks in a closed row
/// that a click opens to one row per check (and a second click closes), and "Not checked".
#[test]
fn a_clean_part_says_so() {
    let r = rate(
        &read("solidcraft/clean.step"),
        &Settings::default(),
        &["Body1".into()],
        &[],
    )
    .expect("rate");
    assert!(r.model.rules.is_empty());
    let n = r.analysis.checks.len();
    assert!(n > 10, "{n}");
    assert_eq!(r.model.checks, r.analysis.checks);
    let closed = list::rows(&r.model, &View::default());
    all_fit(&closed);
    let shown = rows(&closed);
    let label = format!("What was checked ({n} checks)");
    assert_eq!(
        shown[..2],
        [
            ("none0".to_string(), none_found().to_string(), 0),
            (list::CHECKS_ROW.to_string(), label.clone(), 0),
        ]
    );
    // "Not checked" last, in as many rows as the panel's width needs.
    let tail = &shown[2..];
    assert!(
        tail.iter()
            .all(|(id, _, i)| list::is_info_row(id) && *i == 0)
    );
    let text: Vec<&str> = tail.iter().map(|(_, t, _)| t.as_str()).collect();
    assert_eq!(
        text.join(" "),
        "Not checked: see docs/machinability.md, section Limits."
    );
    assert_eq!(none_found(), "No problems found.");
    assert_eq!(r.reply["list"]["rows"], shown.len());
    assert_eq!(list::chosen(&r.model, None), ["Nothing to fix."]);

    // A click on the checks row opens it: one row per check, indented, each a sentence.
    let open = list::clicked(&r.model, &View::default(), list::CHECKS_ROW);
    assert_eq!(open.open.as_deref(), Some(list::CHECKS_ROW));
    let cells = list::rows(&r.model, &open);
    all_fit(&cells);
    let opened = rows(&cells);
    assert_eq!(opened[1].1, label);
    let checks: Vec<_> = opened.iter().filter(|(_, _, i)| *i == 1).collect();
    assert!(checks.len() >= n, "{opened:?}");
    assert!(checks.iter().all(|(id, _, _)| list::is_info_row(id)));
    assert!(
        checks.iter().any(|(_, t, _)| t == "Sharp inside corner"),
        "{opened:?}"
    );
    let last: Vec<&str> = opened[opened.len() - tail.len()..]
        .iter()
        .map(|(_, t, _)| t.as_str())
        .collect();
    assert_eq!(last, text, "{opened:?}");
    // A second click closes it again; a list saved before the checks were kept has no checks row.
    let closed_again = list::clicked(&r.model, &open, list::CHECKS_ROW);
    assert_eq!(rows(&list::rows(&r.model, &closed_again)), shown);
    let old = list::Model {
        checks: Vec::new(),
        make_it: None,
        ..r.model.clone()
    };
    assert_eq!(
        rows(&list::rows(&old, &View::default())).len(),
        shown.len() - 1
    );
}

/// A rating with findings keeps its rule rows: no clean headline and no checks row.
#[test]
fn a_rating_with_findings_has_no_clean_rows() {
    let m = slot_plate();
    let shown = rows(&list::rows(&m, &View::default()));
    assert!(!shown.is_empty());
    assert!(shown.iter().all(|(id, t, _)| {
        id != list::CHECKS_ROW && !list::is_info_row(id) && t != none_found()
    }));
}

/// A click draws the whole panel again from what the work folder keeps.
#[test]
fn the_panel_is_drawn_again_from_its_saved_form() {
    let m = slot_plate();
    assert!(!m.rating.is_empty() && m.rating[0].starts_with("Score "));
    let saved = Saved {
        model: m.clone(),
        view: View::default(),
        chosen: None,
        status: "Rated the design as it is now.".into(),
    };
    let text = serde_json::to_string(&saved).expect("json");
    let back: Saved = serde_json::from_str(&text).expect("read back");
    assert_eq!(back, saved);
    let cells = screen(&saved);
    all_fit(&cells);
    for bind in ["/summary/", "/step/", "/rating/", "/fix/", "/findings/"] {
        assert!(cells.iter().any(|(p, _)| p.starts_with(bind)), "{bind}");
    }
    let a = list::model_file("design-a");
    assert_eq!(a, list::model_file("design-a"));
    assert_ne!(a, list::model_file("design-b"));
    assert!(a.starts_with("machinability-panel-") && a.ends_with(".json"));
}

#[test]
fn the_run_log_keeps_the_last_runs_newest_first() {
    assert_eq!(runlog::utc(0), "1970-01-01 00:00:00 UTC");
    assert_eq!(runlog::utc(951_868_800), "2000-03-01 00:00:00 UTC");
    assert_eq!(runlog::utc(951_868_800 - 1), "2000-02-29 23:59:59 UTC");
    let run = runlog::Run {
        started: 951_868_800,
        seconds: 4,
        entry: "rate".into(),
        design: "Body1".into(),
        faces: Some(171),
        memory_bytes: 50 << 20,
        memory_limit_bytes: 512 << 20,
        result: "score 39, 73 findings".into(),
    };
    let line = runlog::line(&run);
    assert_eq!(
        line,
        "2000-03-01 00:00:00 UTC rate on Body1, 171 faces, 50 of 512 MiB, 4 s: score 39, 73 findings"
    );
    let long = runlog::line(&runlog::Run {
        result: "x".repeat(1000),
        ..run.clone()
    });
    assert!(long.len() <= runlog::LINE_BYTES);
    assert!(runlog::line(&runlog::Run::default()).starts_with("(no clock)"));
    let mut log = Vec::new();
    for i in 0..runlog::KEEP + 5 {
        log = runlog::push(log, format!("run {i}"));
    }
    assert_eq!(log.len(), runlog::KEEP);
    assert_eq!(log[0], "run 5");
    let cells = runlog::rows(&log);
    assert!(matches!(&cells[1].1, Cell::Text(t) if t == &format!("run {}", runlog::KEEP + 4)));
    assert!(matches!(&runlog::rows(&[])[1].1, Cell::Text(t) if t == "No runs yet."));
    let file = runlog::file_text(&log, "9.9.9");
    assert!(file.starts_with("machinability plugin 9.9.9"));
    assert_eq!(file.lines().count(), runlog::KEEP + 1);
    let stored = serde_json::json!(["a", "b"]);
    assert_eq!(runlog::lines(Some(&stored)), ["a", "b"]);
}
