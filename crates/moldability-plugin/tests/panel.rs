//! The panel: summary and finding rows within its width, every row of a finding selects that
//! finding's faces, the "no problems" row and a failed check, and the declarations.

use machinability_plugin::panel::WIDTH;
use moldability_plugin::kept::failed_cells;
use moldability_plugin::layout::{
    LIST_BUTTONS, MOLD_BUTTONS, PART_BUTTONS, STEP_BUTTONS, STEP_FIX, TOP_BUTTONS,
};
use moldability_plugin::report::{self, NONE_ROW, is_info_row, panel_declarations, parse_row};
use moldability_plugin::text::t;
use moldability_plugin::{check, select_params};
use std::collections::BTreeMap;

mod table;
use table::{all_shown, heads, table};

fn part(name: &str) -> String {
    let p = format!(
        "{}/../../data/mold/solidcraft/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"))
}

#[test]
fn the_panel_shows_each_finding_in_rows_that_fit_and_select_its_faces() {
    let bodies = ["Box".to_string()];
    let c = check(&part("undercut"), &mold::Settings::default(), &bodies, &[]).expect("check");
    // Two rows on top always: the tabs under them do not move.
    assert_eq!(table(&c.cells(), "summary").len(), 2);
    let status = table(&c.cells(), "status");
    let status: Vec<&str> = status.values().map(|(_, t)| t.as_str()).collect();
    assert_eq!(status.join(" ").trim_end(), t("step.rest.shape"));
    let details = table(&all_shown(&c.panel), "findings");
    let (summary, rows): (Vec<_>, Vec<_>) = details
        .into_iter()
        .partition(|(_, (id, _))| is_info_row(id));
    let summary: BTreeMap<usize, (String, String)> = summary.into_iter().collect();
    let last = c.check.report.findings.len();
    let of_finding = |id: &str| id.split('|').next().and_then(|n| n.parse().ok()) <= Some(last);
    let mut rows: BTreeMap<usize, (String, String)> = rows.into_iter().collect();
    rows.retain(|_, (id, _)| of_finding(id));
    let sentences: Vec<&str> = summary.values().map(|(_, t)| t.as_str()).collect();
    let sentences = sentences.join(" ");
    // The process and the material by their names, never by their ids (CamCraftLabs#1512).
    let process = moldability_plugin::choices::process_name("injection");
    let material = moldability_plugin::choices::material_name("pp").expect("material name");
    assert!(
        sentences.contains(&format!("Process {process}, material {material}.")),
        "{sentences}"
    );
    assert!(!sentences.contains("Process injection"), "{sentences}");
    assert!(sentences.contains("Pull +Z"), "{sentences}");
    assert!(
        rows.values().all(|(_, t)| t.chars().count() <= WIDTH),
        "{rows:?}"
    );
    // The first row of each finding (its id has no `|<k>` after the faces) starts with its
    // number and severity, most serious first; its later rows say where and the first fix.
    // The lines of the tab All stand in the same table, and a step's line stands under its
    // step's number (CamCraftLabs#1512): it is not a row of a finding.
    let n = c.check.report.findings.len();
    let lines: Vec<Vec<String>> = c
        .panel
        .overview
        .iter()
        .take(c.panel.steps.list.len())
        .map(|e| plugin_panel::wrap(&e.line.cells[0], plugin_panel::room(0)))
        .collect();
    let heads: Vec<&String> = heads(&rows)
        .into_iter()
        .filter(|h| {
            !lines
                .iter()
                .any(|want| want.first().is_some_and(|w| w == h.as_str()))
        })
        .collect();
    assert_eq!(heads.len(), n, "{heads:?}");
    assert!(heads[0].starts_with("1. Cannot be made as"), "{}", heads[0]);
    for (k, h) in heads.iter().enumerate() {
        assert!(h.starts_with(&format!("{}. ", k + 1)), "{h}");
    }
    // Each step of the tab Fix stands numbered on its line of the table (CamCraftLabs#1512).
    for want in &lines {
        let first = want.first().expect("a step line");
        assert!(rows.values().any(|(_, t)| t == first), "{first}");
    }
    let text: Vec<&str> = rows.values().map(|(_, t)| t.as_str()).collect();
    assert_eq!(text.iter().filter(|t| t.starts_with("Where: ")).count(), n);
    assert!(text.iter().any(|t| t.starts_with("Fix: ")));
    // Every row of a finding parses and names its finding's number.
    for (id, _) in rows.values() {
        assert!(parse_row(id).is_ok(), "{id}");
        assert!(!is_info_row(id));
    }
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
    let rows = table(&all_shown(&c.panel), "findings");
    let text: Vec<&str> = rows.values().map(|(_, t)| t.as_str()).collect();
    assert!(
        !text.join(" ").contains("Cannot be made as designed"),
        "{text:?}"
    );
    let heads = heads(&rows);
    let at = c.reply["findings"].as_array().expect("findings").iter();
    let mut at = at
        .zip(1..)
        .filter(|(f, _)| f["rule_id"] == "MOLD-SIDE-ACTION");
    let (_, number) = at.next().expect("side action");
    let head = format!("{number}. Costly");
    assert!(heads.iter().any(|h| h.starts_with(&head)), "{heads:?}");
    assert!(text.join(" ").contains("side action"), "{text:?}");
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
    let rows = table(&c.cells(), "findings");
    assert!(rows.values().any(|(_, t)| t == "No problems found."));
    // Before a click the list has the lines of the tips, and no place of one.
    let lines: Vec<&String> = c.panel.overview.iter().map(|e| &e.line.id).collect();
    assert!(
        rows.values()
            .all(|(id, _)| is_info_row(id) || lines.contains(&id))
    );
    assert!(select_params(NONE_ROW, &["Plate".into()]).is_err());
}

#[test]
fn the_summary_and_findings_are_whole_sentences_with_no_empty_row() {
    for name in ["undercut", "draft", "boss", "clean"] {
        let bodies = ["Box".to_string()];
        let c = check(&part(name), &mold::Settings::default(), &bodies, &[]).expect("check");
        for bind in ["summary", "step", "findings", "pour"] {
            for (_, t) in table(&all_shown(&c.panel), bind).values() {
                assert!(!t.trim().is_empty(), "{name} {bind}: empty row");
                assert!(!t.ends_with("..."), "{name} {bind}: {t}");
            }
        }
        // The draft step's JSON is for the reply, not the panel.
        let findings = table(&all_shown(&c.panel), "findings");
        assert!(
            findings.values().all(|(_, t)| !t.contains("\"params\"")),
            "{name}"
        );
        for t in &c.panel.details {
            let mut rows = plugin_panel::wrap(t, WIDTH).into_iter();
            assert!(rows.all(|r| findings.values().any(|(_, shown)| *shown == r)));
        }
    }
}

#[test]
fn a_failed_check_leaves_no_old_rows_and_says_what_to_do() {
    let cells = failed_cells(
        "The design has no body to check.",
        "Open a design with a solid body.",
    );
    let status = table(&cells, "summary");
    assert_eq!(status[&0].1, "Not checked yet");
    assert_eq!(status[&1].1, "");
    assert_eq!(status.len(), 2);
    let step: Vec<String> = table(&cells, "step")
        .into_values()
        .map(|(_, t)| t)
        .collect();
    assert_eq!(
        step.join(" "),
        "The design has no body to check. Open a design with a solid body."
    );
    assert!(table(&cells, "status")[&0].1.starts_with("Not checked"));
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
    assert_eq!(p["title"], t(report::PANEL_TITLE));
    assert_ne!(p["title"], moldability_plugin::manifest::NAME);
    let nodes = p["layout"]["nodes"].as_array().expect("nodes");
    let binds: Vec<&str> = nodes
        .iter()
        .filter_map(|n| n["widget"]["table"]["bind"].as_str())
        .collect();
    assert_eq!(binds, ["/step", "/findings", "/mold", "/pour"]);
    // What the last press did stands under the buttons of every tab, above the long table
    // (CamCraftLabs#1498): SolidCraft squeezes the last one to two rows.
    for tab in nodes[3]["widget"]["tabs"].as_array().expect("tabs") {
        let group = &nodes[tab["child"].as_u64().expect("child") as usize];
        let kinds: Vec<&str> = group["widget"]["group"]
            .as_array()
            .expect("group")
            .iter()
            .map(|c| &nodes[c.as_u64().expect("node") as usize]["widget"])
            .map(|w| w.as_object().expect("widget").keys().next().expect("kind"))
            .map(String::as_str)
            .collect();
        assert!(kinds.ends_with(&["item-list", "table"]), "{tab}: {kinds:?}");
    }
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
    let all = [
        &TOP_BUTTONS[..],
        &STEP_FIX,
        &STEP_BUTTONS,
        &PART_BUTTONS,
        &LIST_BUTTONS,
        &MOLD_BUTTONS,
    ];
    let all: Vec<&str> = all.concat().iter().map(|(e, _)| *e).collect();
    assert_eq!(buttons, all);
    // Nothing that a button did before the tabs is lost (CamCraftLabs#1386): the report is in the
    // ribbon of the workspace.
    assert!(d["workspaces"].to_string().contains("export-report"));
    for old in [
        "check",
        "fix-draft",
        "fix-corners",
        "make-mold",
        "settings",
        "show-all",
    ] {
        assert!(buttons.contains(&old), "{old}");
    }
    // Every node but the root hangs in one group or tab.
    let mut children: Vec<u64> = Vec::new();
    for n in nodes {
        let group = n["widget"]["group"].as_array().into_iter().flatten();
        let tabs = n["widget"]["tabs"].as_array().into_iter().flatten();
        children.extend(
            group
                .chain(tabs.map(|t| &t["child"]))
                .filter_map(|c| c.as_u64()),
        );
    }
    children.sort_unstable();
    assert_eq!(children, (1..nodes.len() as u64).collect::<Vec<_>>());
}
