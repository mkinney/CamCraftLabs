//! The panel: summary and finding rows within its width, every row of a finding selects that
//! finding's faces, the "no problems" row and a failed check, and the declarations.

use machinability_plugin::panel::{RATING_ROW, STATUS_ROW, WIDTH};
use machinability_plugin::report::Cell;
use moldability_plugin::report::{
    self, CHECKED, NONE_ROW, failed_cells, is_info_row, panel_declarations, parse_row,
};
use moldability_plugin::stale::{OTHER_DESIGN, STALE};
use moldability_plugin::{check, select_params};
use std::collections::BTreeMap;

fn part(name: &str) -> String {
    let p = format!(
        "{}/../../data/mold/solidcraft/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"))
}

/// The panel's rows of one table: row key to (id, text).
fn table(cells: &[(String, Cell)], bind: &str) -> BTreeMap<usize, (String, String)> {
    let mut out: BTreeMap<usize, (String, String)> = BTreeMap::new();
    for (path, c) in cells {
        let mut it = path.trim_start_matches('/').split('/');
        if it.next() != Some(bind) {
            continue;
        }
        let k: usize = it.next().expect("key").parse().expect("number");
        let Cell::Text(t) = c else { panic!("{path}") };
        match it.next() {
            Some("id") => out.entry(k).or_default().0 = t.clone(),
            Some("text") => out.entry(k).or_default().1 = t.clone(),
            other => panic!("{path}: {other:?}"),
        }
    }
    out
}

#[test]
fn the_panel_shows_each_finding_in_rows_that_fit_and_select_its_faces() {
    let bodies = ["Box".to_string()];
    let c = check(&part("undercut"), &mold::Settings::default(), &bodies, &[]).expect("check");
    let summary = table(&c.cells, "summary");
    assert_eq!(summary[&STATUS_ROW].1, CHECKED);
    assert!(
        summary
            .values()
            .any(|(_, t)| t.contains("Process injection, material pp."))
    );
    assert!(summary.values().any(|(_, t)| t.contains("Pull +Z")));
    let rows = table(&c.cells, "findings");
    assert!(
        rows.values().all(|(_, t)| t.chars().count() <= WIDTH),
        "{rows:?}"
    );
    // The first row of each finding (its id has no `|<k>` after the faces) starts with its
    // number and severity, most serious first; its later rows say where and the first fix.
    let n = c.check.report.findings.len();
    let heads: Vec<&String> = rows
        .values()
        .filter(|(id, _)| id.matches('|').count() == 1)
        .map(|(_, t)| t)
        .collect();
    assert_eq!(heads.len(), n, "{heads:?}");
    assert!(
        heads[0].starts_with("1. Cannot be made as designed:"),
        "{}",
        heads[0]
    );
    for (k, h) in heads.iter().enumerate() {
        assert!(h.starts_with(&format!("{}. ", k + 1)), "{h}");
    }
    let text: Vec<&str> = rows.values().map(|(_, t)| t.as_str()).collect();
    assert_eq!(text.iter().filter(|t| t.starts_with("Where: ")).count(), n);
    assert!(text.iter().any(|t| t.starts_with("Fix: ")));
    // Every row of a finding parses and names its finding's number.
    for (id, _) in rows.values() {
        assert!(parse_row(id).is_ok(), "{id}");
        assert!(!is_info_row(id));
    }
    // Row ids are unique, so a click names one row.
    let mut ids: Vec<&String> = rows.values().map(|(id, _)| id).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), rows.len());
    // The reply holds what the panel shows, whole.
    assert_eq!(c.reply["finding_count"], n);
    assert_eq!(c.reply["rules"]["MOLD-UNDERCUT"], 1);
    assert_eq!(c.reply["findings"][0]["rule_id"], "MOLD-UNDERCUT");
    assert_eq!(c.reply["findings"][0]["severity"], "will_fail");
}

#[test]
fn a_side_action_set_in_the_dialog_shows_the_window_as_a_costed_finding() {
    // CamCraftLabs#569: the window through the +Y wall of the `undercut` box, with a slide
    // that leaves along +Y, set as the dialog sets it.
    let s = moldability_plugin::options::settings(&serde_json::json!({"side_actions": "+y"}))
        .expect("settings");
    let bodies = ["Box".to_string()];
    let c = check(&part("undercut"), &s, &bodies, &[]).expect("check");
    assert_eq!(c.reply["rules"]["MOLD-SIDE-ACTION"], 1);
    assert!(
        c.reply["rules"].get("MOLD-UNDERCUT").is_none(),
        "{}",
        c.reply["rules"]
    );
    let rows = table(&c.cells, "findings");
    let text: Vec<&str> = rows.values().map(|(_, t)| t.as_str()).collect();
    assert!(
        text.iter()
            .all(|t| !t.contains("Cannot be made as designed")),
        "{text:?}"
    );
    assert!(
        text.iter()
            .any(|t| t.contains("Costly") && t.contains("side action")),
        "{text:?}"
    );
    let side = c.reply["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .find(|f| f["rule_id"] == "MOLD-SIDE-ACTION")
        .expect("side action");
    assert_eq!(side["severity"], "costly");
    // A side action that does not free the window leaves it an undercut.
    let wrong = moldability_plugin::options::settings(&serde_json::json!({"side_actions": "+x"}))
        .expect("settings");
    let c = check(&part("undercut"), &wrong, &bodies, &[]).expect("check");
    assert_eq!(c.reply["rules"]["MOLD-UNDERCUT"], 1);
}

#[test]
fn a_part_with_no_problem_says_so_and_its_row_selects_nothing() {
    let c = check(
        &part("clean"),
        &mold::Settings::default(),
        &["Plate".into()],
        &[],
    )
    .expect("check");
    assert_eq!(c.reply["finding_count"], 0);
    let rows = table(&c.cells, "findings");
    assert!(rows.values().all(|(id, _)| id == NONE_ROW));
    assert!(rows[&0].1.starts_with("No problems found"));
    assert!(
        table(&c.cells, "summary")
            .values()
            .any(|(_, t)| t == "No problems found.")
    );
    assert!(select_params(NONE_ROW, &["Plate".into()]).is_err());
}

#[test]
fn the_summary_and_findings_are_whole_sentences_with_no_empty_row() {
    for name in ["undercut", "draft", "boss", "clean"] {
        let bodies = ["Box".to_string()];
        let c = check(&part(name), &mold::Settings::default(), &bodies, &[]).expect("check");
        for bind in ["summary", "findings"] {
            for (_, t) in table(&c.cells, bind).values() {
                assert!(!t.trim().is_empty(), "{name} {bind}: empty row");
                assert!(!t.ends_with("..."), "{name} {bind}: {t}");
            }
        }
        // The draft step's JSON is for the reply, not the panel.
        let findings = table(&c.cells, "findings");
        assert!(
            findings.values().all(|(_, t)| !t.contains("\"params\"")),
            "{name}"
        );
        // A count and its severity are never split over two rows.
        for (_, t) in table(&c.cells, "summary").values() {
            assert!(t.ends_with(['.', ':']), "{name}: {t}");
        }
    }
}

#[test]
fn the_status_after_a_click_fits_above_the_summary() {
    let rows = table(&report::later_status(report::CLICKED), "summary");
    assert_eq!(rows.len(), report::LATER_STATUS_ROWS);
    assert!(rows.keys().all(|k| (STATUS_ROW..RATING_ROW).contains(k)));
    // Each sentence starts its own row.
    assert_eq!(rows[&STATUS_ROW].1, "Selected the faces of the finding.");
    assert_eq!(
        rows[&(STATUS_ROW + 1)].1,
        "Click another one, or press Check again."
    );
}

/// A status drawn later goes over the panel without clearing it (SolidCraft's `set-data`
/// cannot take a row away), so a shorter one must leave no row of the one before it.
#[test]
fn a_later_status_replaces_every_row_of_the_one_before() {
    let later = [CHECKED, report::CLICKED, STALE, OTHER_DESIGN];
    for before in later {
        for after in later {
            let mut panel = table(&report::later_status(before), "summary");
            panel.extend(table(&report::later_status(after), "summary"));
            let text: Vec<&str> = panel
                .values()
                .map(|(_, t)| t.as_str())
                .filter(|t| !t.is_empty())
                .collect();
            assert_eq!(text.join(" "), after, "{before} then {after}");
        }
    }
    // A check's own status, drawn after a clear, has no empty row.
    assert_eq!(table(&report::status(&[CHECKED]), "summary").len(), 1);
}

/// CamCraftLabs#564: the status after a fix keeps "Undo to go back." and, drawn over a cleared
/// panel, leaves no empty row.
#[test]
fn the_status_after_a_fix_is_whole_and_has_no_empty_row() {
    let texts = [
        "Added draft for 3 findings. 1 left: no automatic fix. Undo to go back.",
        "Added draft for 1 finding. Undo to go back.",
        "Rounded the inside corners of 12 findings with R2.5. 1 left: no automatic fix. Undo to go back.",
    ];
    for text in texts {
        let rows = table(&report::status_after_fix(text), "summary");
        assert!(rows.len() <= report::LATER_STATUS_ROWS, "{text}");
        assert!(rows.keys().all(|k| (STATUS_ROW..RATING_ROW).contains(k)));
        let shown: Vec<&str> = rows.values().map(|(_, t)| t.as_str()).collect();
        assert!(shown.iter().all(|t| !t.is_empty()), "{text}");
        assert_eq!(shown.join(" "), text);
    }
}

/// CamCraftLabs#564: a click or a listener message over a check's status (one row) adds no empty
/// row, and still replaces every row of the status before it.
#[test]
fn a_status_after_a_check_adds_no_empty_row() {
    let shown = [CHECKED, STALE, OTHER_DESIGN];
    for text in [report::CLICKED, STALE, OTHER_DESIGN] {
        let mut panel = table(&report::status(&[CHECKED]), "summary");
        panel.extend(table(&report::later_status_over(text, &shown), "summary"));
        let rows: Vec<&str> = panel.values().map(|(_, t)| t.as_str()).collect();
        assert!(rows.iter().all(|t| !t.is_empty()), "{text}: {rows:?}");
        assert_eq!(rows.join(" "), text);
    }
    // A fix's longer status is replaced whole, with no row left of it.
    let fixed = "Added draft for 3 findings. 1 left: no automatic fix. Undo to go back.";
    let mut panel = table(&report::status_after_fix(fixed), "summary");
    panel.extend(table(
        &report::later_status_over(report::CLICKED, &[fixed, STALE, OTHER_DESIGN]),
        "summary",
    ));
    let rows: Vec<&str> = panel
        .values()
        .map(|(_, t)| t.as_str())
        .filter(|t| !t.is_empty())
        .collect();
    assert_eq!(rows.join(" "), report::CLICKED);
    // With no check on record the panel's status is not known: every status row is filled.
    assert_eq!(
        table(&report::later_status_over(report::CLICKED, &[]), "summary").len(),
        report::LATER_STATUS_ROWS
    );
}

/// The panel as the component keeps it: the rows drawn, the note that only an edit entry writes
/// and the check record's status. `edit` is an edit entry (it notes); `listen` is the
/// `design.changed` listener (read-only: it draws and cannot note). Both choose the shown texts
/// with `report::shown_over`, as the component does.
struct Sim {
    panel: BTreeMap<usize, (String, String)>,
    noted: Option<String>,
    last_status: Option<String>,
}

impl Sim {
    /// A check: clear, draw `CHECKED`, note it, keep it as the record's status.
    fn check() -> Sim {
        Sim {
            panel: table(&report::status(&[CHECKED]), "summary"),
            noted: Some(CHECKED.into()),
            last_status: Some(CHECKED.into()),
        }
    }

    fn draw(&mut self, text: &str) {
        let shown = report::shown_over(self.noted.as_deref(), self.last_status.as_deref());
        self.panel
            .extend(table(&report::later_status_over(text, &shown), "summary"));
    }

    fn edit(&mut self, text: &str) {
        self.draw(text);
        self.noted = Some(text.into());
    }

    fn listen(&mut self, text: &str) {
        self.draw(text);
    }

    fn text(&self) -> String {
        let rows: Vec<&str> = self
            .panel
            .values()
            .map(|(_, t)| t.as_str())
            .filter(|t| !t.is_empty())
            .collect();
        rows.join(" ")
    }
}

/// CamCraftLabs#564 (review of #607): the listener cannot note what it draws. Check, then the
/// listener's `STALE` (2 rows), then the listener's `last.status` (an undo): no row of `STALE`
/// stays under the check's status, and no empty row is added by a click.
#[test]
fn a_listener_status_that_is_not_noted_leaves_no_row_behind() {
    let mut sim = Sim::check();
    assert_eq!(sim.panel.len(), 1);
    sim.listen(STALE);
    assert_eq!(sim.text(), STALE);
    // The same shape again: the listener draws the record's status.
    let back = sim.last_status.clone().unwrap_or_default();
    sim.listen(&back);
    assert_eq!(sim.text(), CHECKED);
    sim.listen(OTHER_DESIGN);
    assert_eq!(sim.text(), OTHER_DESIGN);
    sim.edit(report::CLICKED);
    assert_eq!(sim.text(), report::CLICKED);
    sim.listen(STALE);
    assert_eq!(sim.text(), STALE);
}

/// CamCraftLabs#564 (review of #607): a status of 3 rows (Make mold, an edit entry), then the
/// listener's 2 rows, then a click of 1 row, then Make mold again: each leaves no row of the
/// status before it.
#[test]
fn a_sequence_of_edit_and_listener_statuses_leaves_no_row_of_an_earlier_one() {
    let three = "Made the mold: 2 halves, 1 core. Check the faces of the cut. Undo to go back.";
    let mut sim = Sim::check();
    sim.edit(three);
    assert_eq!(sim.text(), three);
    sim.listen(STALE);
    assert_eq!(sim.text(), STALE);
    sim.edit(report::CLICKED);
    assert_eq!(sim.text(), report::CLICKED);
    sim.edit(three);
    assert_eq!(sim.text(), three);
    sim.edit(report::CLICKED);
    assert_eq!(sim.text(), report::CLICKED);
    // With no note, every status row is filled.
    assert!(report::shown_over(None, Some(CHECKED)).is_empty());
}

#[test]
fn a_row_id_names_its_finding_and_faces() {
    assert_eq!(parse_row("3|0.4,1.7").unwrap(), vec![(0, 4), (1, 7)]);
    assert_eq!(parse_row("3|0.4|2").unwrap(), vec![(0, 4)]);
    assert_eq!(parse_row("3|").unwrap(), vec![]);
    for bad in ["x", "3", "a|0.4", "3|0-4", "3|0.4|x", "3|0.4|1|2", NONE_ROW] {
        assert!(parse_row(bad).is_err(), "{bad}");
    }
    let sel = select_params("2|0.4,1.7|1", &["A".into(), "B".into()]).unwrap();
    assert_eq!(sel["items"][1]["body"], "B");
    assert_eq!(sel["items"][1]["index"], 7);
    let gone = select_params("2|3.1", &["A".into()]).unwrap_err();
    assert!(gone.contains("check it again"), "{gone}");
    let unnamed = select_params("2|", &["A".into()]).unwrap_err();
    assert!(
        unnamed.contains("none of this finding's faces"),
        "{unnamed}"
    );
}

#[test]
fn a_failed_check_leaves_no_old_rows_and_says_what_to_do() {
    let cells = failed_cells(
        "The design has no body to check.",
        "Open a design with a solid body.",
    );
    let status = table(&cells, "summary");
    assert_eq!(status.len(), 1);
    assert!(status[&STATUS_ROW].1.starts_with("Not checked"));
    let rows = table(&cells, "findings");
    let text: Vec<&str> = rows.values().map(|(_, t)| t.as_str()).collect();
    assert!(text.join(" ").contains("no body to check"));
    assert!(
        rows.values()
            .all(|(id, t)| id == NONE_ROW && t.chars().count() <= WIDTH)
    );
}

#[test]
fn the_declarations_bind_the_tables_the_cells_fill() {
    let d = panel_declarations();
    let p = &d["panels"][0];
    assert_eq!(p["id"], moldability_plugin::options::PANEL);
    // SolidCraft's header already names the plugin.
    assert_eq!(p["title"], report::PANEL_TITLE);
    assert_ne!(p["title"], moldability_plugin::manifest::NAME);
    let nodes = p["layout"]["nodes"].as_array().expect("nodes");
    let binds: Vec<&str> = nodes
        .iter()
        .filter_map(|n| n["widget"]["table"]["bind"].as_str())
        .collect();
    assert_eq!(binds, ["/summary", "/findings", "/hints"]);
    let findings = nodes
        .iter()
        .find(|n| n["widget"]["table"]["bind"] == "/findings")
        .expect("findings");
    assert_eq!(findings["widget"]["table"]["on_select"], "show");
    let buttons: Vec<&str> = nodes
        .iter()
        .filter_map(|n| n["widget"]["toolbar"].as_array())
        .flatten()
        .filter_map(|b| b["entry"].as_str())
        .collect();
    assert_eq!(buttons, report::TOP_BUTTONS.map(|(e, _)| e));
    // Every group child is a node.
    for n in nodes {
        for c in n["widget"]["group"].as_array().into_iter().flatten() {
            assert!((c.as_u64().unwrap() as usize) < nodes.len());
        }
    }
}
