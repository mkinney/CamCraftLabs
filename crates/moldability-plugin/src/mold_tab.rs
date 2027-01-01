//! The tab Make mold: what is missing before a mold can be made, and the steps that the button
//! takes, one line each. A click on a line opens its full text; once a mold was planned the text has
//! its numbers. The rows are `plugin_panel::lines`, as the tab Make it of the machinability plugin.
//! Provenance: our own wording; the steps are those of `mold::make_script::script`.

use crate::make_mold::{block_mm, no_seat, settings};
use crate::text::{label, t, tf};
use mold::make::Plan;
use plugin_panel::lines::{Tab, TabLine};
use plugin_panel::mm;

/// The table that the tab fills.
pub const BIND: &str = "mold";
/// The steps: the ids of the line and of its full text.
const STEPS: [(&str, &str); 5] = [
    ("mold.step.fit", "make.about.fit"),
    ("mold.step.scale", "mold.step.scale.more"),
    ("mold.step.block", "mold.step.block.more"),
    ("mold.step.cut", "mold.step.cut.more"),
    ("mold.step.split", "mold.step.split.more"),
];

/// The lines at the end of the tab when the process has a mold: the heading, the steps and the line
/// about Undo ([`tab`]). What is missing, and why the last press made no mold, stands above them.
const STEP_LINES: usize = STEPS.len() + 2;

/// What the button needs of a design with `bodies` and does not have: the part's own places
/// that must be fixed (CamCraftLabs#1515), then what the mold itself needs.
pub fn missing(
    check: &mold::Settings,
    machine: Option<&str>,
    gate: Option<&str>,
    bodies: usize,
    must: usize,
) -> Vec<TabLine> {
    if no_mold(&check.process) {
        let why = t("mold.no_mold.more");
        return vec![TabLine::new(t("make.about.no_mold"), why)];
    }
    let mut out = Vec::new();
    if must > 0 {
        let what = tf("mold.must_fix", &[("n", &must)]);
        out.push(TabLine::new(what, t("mold.must_fix.more")));
    }
    if bodies != 1 {
        let what = tf("make.one_body", &[("n", &bodies)]);
        out.push(TabLine::new(what, t("mold.one_body.more")));
    }
    if machine.is_none() && !mold::cast::is_casting(&check.process) {
        out.push(TabLine::new(t("mold.machine"), t("error.machine")));
    } else if let Err(why) = settings(check, machine, gate, "") {
        out.push(TabLine::heading(why));
    } else if let Some(why) = no_seat(check, machine) {
        out.push(TabLine::heading(why));
    }
    out
}

fn no_mold(process: &str) -> bool {
    mold::rotational::is_rotational(process)
        || mold::rubber::is_rubber(process)
        || mold::silicone_check::is_silicone_check(process)
}

/// The tab: what is `missing`, then the steps, with the numbers of `plan`.
pub fn tab(process: &str, missing: Vec<TabLine>, plan: Option<&Plan>) -> Tab {
    let mut lines = Vec::new();
    if !missing.is_empty() {
        lines.push(TabLine::heading(t("mold.missing")));
        lines.extend(missing);
    }
    if !no_mold(process) {
        lines.push(TabLine::heading(t("make.about")));
        for (n, (line, more)) in STEPS.iter().enumerate() {
            let mut full = t(more).to_string();
            if let Some(here) = plan.and_then(|p| here(p, line)) {
                full = format!("{full} {here}");
            }
            lines.push(TabLine::new(format!("{}. {}", n + 1, t(line)), full));
        }
        lines.push(TabLine::heading(t("make.about.undo")));
    }
    Tab { lines, open: None }
}

/// What the step is in the mold of `plan`, as a sentence.
fn here(plan: &Plan, step: &str) -> Option<String> {
    let is = |what: &str| tf("mold.here", &[("what", &what)]);
    match step {
        "mold.step.scale" => Some(is(&format!("{} %", mm(plan.shrink_pct)))),
        "mold.step.block" => {
            let [x, y, z] = block_mm(plan).map(mm);
            Some(tf("mold.here.block", &[("x", &x), ("y", &y), ("z", &z)]))
        }
        "mold.step.cut" => {
            let mut pieces: Vec<&str> = Vec::new();
            for c in &plan.cuts {
                if !pieces.contains(&c.piece.as_str()) {
                    pieces.push(&c.piece);
                }
            }
            (!pieces.is_empty()).then(|| is(&pieces.join(", ")))
        }
        "mold.step.split" => Some(tf("mold.here.split", &[("z", &mm(plan.parting))])),
        _ => None,
    }
}

/// The tab before the first check: that is missing too.
pub fn first() -> Tab {
    let s = mold::Settings::default();
    let mut all = vec![TabLine::heading(t("status.not_checked_yet"))];
    all.extend(missing(&s, None, None, 1, 0));
    tab(&s.process, all, None)
}

/// The line above the tab (CamCraftLabs#1498): what is missing, or why the last press made no mold, or
/// that the button of the `ready` mold works. It is in sight whatever the list below shows. The lines are
/// taken by their place: the tab can be of another language than this run (CamCraftLabs#1504).
pub fn say(tab: &Tab, ready: bool) -> String {
    if ready {
        let named = [
            (
                "button",
                &label("button.make-mold") as &dyn std::fmt::Display,
            ),
            ("what", &t("mold.ready")),
        ];
        return tf("fix.area.named", &named);
    }
    // Without a mold for the process the tab has no steps, and is shorter than they are.
    let all = tab.lines.len();
    let above = tab
        .lines
        .iter()
        .take(all.checked_sub(STEP_LINES).unwrap_or(all));
    let texts: Vec<&str> = above.map(|l| l.text.as_str()).collect();
    texts.join(" ")
}

/// The first lines of [`first`], which say what to do. The listener draws these alone: the whole tab
/// takes too much of its fixed fuel.
pub fn top() -> Tab {
    let lines = ["mold.missing", "status.not_checked_yet"];
    Tab {
        lines: lines.map(|id| TabLine::heading(t(id))).to_vec(),
        open: None,
    }
}

/// Puts why the last press made no mold on top, open. A second press takes its place: without one the
/// first line is a heading, which has nothing to open.
pub fn told(tab: &mut Tab, why: &str) {
    if tab.lines.first().is_some_and(|l| l.why.is_some()) {
        tab.lines.remove(0);
    }
    tab.lines.insert(0, TabLine::new(t("mold.told"), why));
    tab.open = Some(0);
}
