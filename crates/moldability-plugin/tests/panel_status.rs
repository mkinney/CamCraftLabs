//! The status rows of the panel: a later status replaces every row of the one before it and adds
//! no empty row, also after the `design.changed` listener, which cannot note what it draws.

use moldability_plugin::report;
use plugin_panel::STATUS_LEAST;
use std::collections::BTreeMap;

mod table;
use table::table;

/// The English status texts, as a user reads them (locales/en.json).
const CHECKED: &str = "Checked. Click a finding to see its faces.";
const CLICKED: &str = "Selected the faces of the finding. Click another one, or press Check part.";
const STALE: &str = "The design has changed since this check: press Check part.";
const OTHER_DESIGN: &str = "This panel is not of this design: press Check part.";

#[test]
fn the_status_after_a_click_is_whole() {
    let rows = table(&report::later_status(CLICKED), "status");
    assert_eq!(rows.len(), report::LATER_STATUS_ROWS);
    // Each sentence starts its own row.
    assert!(
        rows.values()
            .any(|(_, t)| t.starts_with("Click another one"))
    );
    let text: Vec<&str> = rows.values().map(|(_, t)| t.as_str()).collect();
    assert_eq!(text.join(" ").trim_end(), CLICKED);
}

/// A status drawn later goes over the panel without clearing it (SolidCraft's `set-data`
/// cannot take a row away), so a shorter one must leave no row of the one before it.
#[test]
fn a_later_status_replaces_every_row_of_the_one_before() {
    let later = [CHECKED, CLICKED, STALE, OTHER_DESIGN];
    for before in later {
        for after in later {
            let mut panel = table(&report::later_status(before), "status");
            panel.extend(table(&report::later_status(after), "status"));
            let text: Vec<&str> = panel
                .values()
                .map(|(_, t)| t.as_str())
                .filter(|t| !t.is_empty())
                .collect();
            assert_eq!(text.join(" "), after, "{before} then {after}");
        }
    }
    // A check's own status, drawn after a clear, has no empty row.
    let own = table(&report::status(&[CHECKED]), "status");
    assert!(own.values().all(|(_, t)| !t.is_empty()), "{own:?}");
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
        let rows = table(&report::status_after_fix(text), "status");
        let shown: Vec<&str> = rows.values().map(|(_, t)| t.as_str()).collect();
        assert_eq!(shown.join(" ").trim_end(), text);
        let empty = shown.iter().filter(|t| t.is_empty()).count();
        assert!(empty == 0 || shown.len() == STATUS_LEAST, "{shown:?}");
    }
}

/// CamCraftLabs#564: a click or a listener message over a check's status leaves nothing of it.
#[test]
fn a_status_after_a_check_replaces_it() {
    let shown = [CHECKED, STALE, OTHER_DESIGN];
    for text in [CLICKED, STALE, OTHER_DESIGN] {
        let mut panel = table(&report::status(&[CHECKED]), "status");
        panel.extend(table(&report::later_status_over(text, &shown), "status"));
        let rows: Vec<&str> = panel.values().map(|(_, t)| t.as_str()).collect();
        assert_eq!(rows.join(" ").trim_end(), text);
    }
    // A fix's longer status is replaced whole, with no row left of it.
    let fixed = "Added draft for 3 findings. 1 left: no automatic fix. Undo to go back.";
    let mut panel = table(&report::status_after_fix(fixed), "status");
    panel.extend(table(
        &report::later_status_over(CLICKED, &[fixed, STALE, OTHER_DESIGN]),
        "status",
    ));
    let rows: Vec<&str> = panel
        .values()
        .map(|(_, t)| t.as_str())
        .filter(|t| !t.is_empty())
        .collect();
    assert_eq!(rows.join(" "), CLICKED);
    // With no check on record the panel's status is not known: every status row is filled.
    assert_eq!(
        table(&report::later_status_over(CLICKED, &[]), "status").len(),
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
            panel: table(&report::status(&[CHECKED]), "status"),
            noted: Some(CHECKED.into()),
            last_status: Some(CHECKED.into()),
        }
    }

    fn draw(&mut self, text: &str) {
        let shown = report::shown_over(self.noted.as_deref(), self.last_status.as_deref());
        self.panel
            .extend(table(&report::later_status_over(text, &shown), "status"));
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
/// stays under the check's status.
#[test]
fn a_listener_status_that_is_not_noted_leaves_no_row_behind() {
    let mut sim = Sim::check();
    sim.listen(STALE);
    assert_eq!(sim.text(), STALE);
    // The same shape again: the listener draws the record's status.
    let back = sim.last_status.clone().unwrap_or_default();
    sim.listen(&back);
    assert_eq!(sim.text(), CHECKED);
    sim.listen(OTHER_DESIGN);
    assert_eq!(sim.text(), OTHER_DESIGN);
    sim.edit(CLICKED);
    assert_eq!(sim.text(), CLICKED);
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
    sim.edit(CLICKED);
    assert_eq!(sim.text(), CLICKED);
    sim.edit(three);
    assert_eq!(sim.text(), three);
    sim.edit(CLICKED);
    assert_eq!(sim.text(), CLICKED);
    // With no note, every status row is filled.
    assert!(report::shown_over(None, Some(CHECKED)).is_empty());
}
