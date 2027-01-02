//! Moldability as a SolidCraft plugin (CamCraftLabs#371): runs the mold part checks of the
//! `mold` crate (draft, undercuts, wall thickness, corners, ribs and bosses for injection
//! molding; the CAST-* checks for gravity casting) on the design that is open in SolidCraft and
//! shows the findings in a docked panel. Two buttons add missing draft and round sharp inside
//! corners (CamCraftLabs#565), and **Make mold** writes the mold of `mold make` into the design
//! (CamCraftLabs#576, `make_mold`). No AI, no network.
//!
//! How it reads the design: as the machinability plugin does (docs/decisions/220-machinability-plugin.md),
//! the `check` entry has SolidCraft export the open design to STEP in the folder the user
//! approved at install (`file.export_step`), reads the file back (`files.read-file`) and gives it
//! to the web page's STEP reader (machinability-web). The faces are matched to SolidCraft's
//! `model.faces` with the machinability plugin's matcher, so a finding names its faces and a
//! click on it selects them (`select.set`).
//!
//! Everything but the host calls is plain Rust here and tested natively; `component` (built for
//! wasm32 only) is the glue to SolidCraft's WIT contract (wit/).
//! Provenance: our own code; the SolidCraft plugin API is SolidCraft's `docs/plugins.md` and
//! `crates/craft-plugin/wit/plugin.wit` (Apache-2.0), v0.60.2.

pub mod built;
pub mod call;
pub mod check_mold;
pub mod check_part;
pub mod choices;
mod dialog;
pub mod direct;
pub mod failure;
pub mod fix;
mod fix_out;
pub mod hinge;
pub mod hints;
pub mod in_place;
pub mod kept;
pub mod language;
pub mod layout;
pub mod lists;
pub mod make_mold;
pub mod manifest;
pub mod memory;
pub mod mesh_size;
pub mod mold_rows;
pub mod mold_tab;
pub mod options;
pub mod overview;
pub mod page;
pub mod pick;
pub mod pour;
pub mod reply;
pub mod report;
pub mod row_id;
pub mod silicone;
pub mod stale;
pub mod steps;
pub mod text;
pub mod whole;

#[cfg(target_arch = "wasm32")]
mod component;

use kept::Kept;
use machinability::brep::Brep;
pub use machinability_plugin::frame;
use machinability_plugin::{Memory, faces};
use machinability_web::step::{DEFLECTION, MAX_TRIANGLES, ReadError, read_capped};
use plugin_panel::Cell;
use serde_json::Value;
use text::{t, tf};

/// The file the design is exported to, in the approved folder ([`WORK_GRANT`]).
pub const STEP_FILE: &str = "moldability-plugin.step";
/// The name of the approved folder in the manifest. SolidCraft 0.60.2's install dialog shows only
/// this name beside the folder box, so the name says what the folder is for (as CamCraftLabs#307
/// chose for the machinability plugin).
pub const WORK_GRANT: &str = "work-folder-for-step-export";
/// The most bodies whose faces are named (one `model.faces` call each).
pub const MAX_NAMED_BODIES: usize = 64;
/// The shop report the panel's Export report button writes, in the approved folder
/// (CamCraftLabs#574, a web page since #1415; SolidCraft 0.60.2 gives a plugin no save dialog and
/// no clipboard).
pub const REPORT_FILE: &str = "moldability-report.html";

/// Reads the STEP text SolidCraft exported, up to the size the plugin takes.
pub fn read_step(step_text: &str) -> Result<Brep, String> {
    read_capped(step_text, DEFLECTION, MAX_TRIANGLES).map_err(|e| match e {
        ReadError::TooLarge { most } => tf("error.too_large", &[("most", &most)]),
        ReadError::Other(e) => e,
    })
}

/// The SolidCraft faces of the `model.faces` replies, and the one each face of `brep` matches.
pub fn named_faces(brep: &Brep, model_faces: &[Value]) -> (Vec<faces::ScFace>, Vec<Option<usize>>) {
    let sc: Vec<faces::ScFace> = model_faces
        .iter()
        .enumerate()
        .flat_map(|(b, reply)| faces::parse_model_faces(b, reply))
        .collect();
    let matched = faces::match_faces(brep, &sc);
    (sc, matched)
}

/// One check: the mold check, the reply of `check`, the panel and the shop report.
pub struct Checked {
    pub check: mold::Check,
    pub reply: Value,
    /// The panel; its steps are only made for a check that the panel shows ([`check_within`]).
    pub panel: Kept,
    /// The shop report, with the faces named as the panel names them (page.rs makes the page).
    pub report: findings::ShopReport,
    /// The findings' row ids and faces, and the hints'.
    pub rows: Vec<report::Row>,
    pub hint_rows: Vec<report::Row>,
    /// The part of a check that the panel shows, for the picture of the page.
    pub brep: Option<Brep>,
}

/// Reads the STEP text SolidCraft exported, checks it with `s`, and names the faces from the
/// `model.faces` replies (one per body, in the order of `bodies`; fewer when not every body was
/// asked).
pub fn check(
    step_text: &str,
    s: &mold::Settings,
    bodies: &[String],
    model_faces: &[Value],
) -> Result<Checked, String> {
    check_marked(step_text, s, &[], bodies, model_faces)
}

/// [`check`] with the living hinges that `marks` name (hinge.rs).
pub fn check_marked(
    step_text: &str,
    s: &mold::Settings,
    marks: &[Value],
    bodies: &[String],
    model_faces: &[Value],
) -> Result<Checked, String> {
    check_within(step_text, s, marks, (bodies, &[]), model_faces, None)
}

/// [`check_marked`], refused before the check when it would need more than `memory` has left
/// (CamCraftLabs#760): running out of memory stops the plugin with no word in its panel. The reply
/// and the panel name the `copies` of the bodies, which the STEP text does not have
/// (CamCraftLabs#1382).
pub fn check_within(
    step_text: &str,
    s: &mold::Settings,
    marks: &[Value],
    (bodies, copies): (&[String], &[String]),
    model_faces: &[Value],
    memory: Option<Memory>,
) -> Result<Checked, String> {
    let brep = read_step(step_text)?;
    check_read(brep, s, marks, (bodies, copies), model_faces, memory)
}

/// [`check_within`] of a part that is read already: from the STEP text, or from SolidCraft's own
/// lists (direct.rs), as the check for a silicone mold needs it (CamCraftLabs#961): the trapped air
/// is found on one closed mesh, and the faces of a STEP file are meshed each alone.
pub fn check_read(
    brep: Brep,
    s: &mold::Settings,
    marks: &[Value],
    (bodies, copies): (&[String], &[String]),
    model_faces: &[Value],
    memory: Option<Memory>,
) -> Result<Checked, String> {
    let mut out = check_brep(&brep, s, marks, bodies, model_faces, memory)?;
    let of = steps::make::Checked {
        part: &out.check,
        shown: &out.check,
        settings: s,
        brep: &brep,
        rows: &out.rows,
        // The fixes and Make mold count the copies too: they take a design with one body.
        bodies: bodies.len() + copies.len(),
        shot_under: false,
    };
    out.panel.steps = steps::make::steps(&of)?;
    out.panel.status = out.panel.steps.resting();
    overview::fill(&mut out.panel, &of, &out.hint_rows)?;
    report::left_out(&mut out, copies);
    out.brep = Some(brep);
    Ok(out)
}

impl Checked {
    /// The panel's cells, for a panel that was cleared.
    pub fn cells(&self) -> Vec<(String, Cell)> {
        self.panel.cells()
    }

    /// Completes the panel ([`Kept::complete`]) of the check with `s` and the hinge `marks` of the part
    /// `bodies`; `all` counts the copies too. When nothing else is missing the mold is planned here, so that
    /// a mold that **Make mold** would refuse is said before the press (CamCraftLabs#1546).
    pub fn complete(
        &mut self,
        values: Value,
        s: &mold::Settings,
        marks: &[Value],
        bodies: &[String],
        all: usize,
    ) {
        self.panel.complete(values, s, all, None);
        if !self.panel.mold_ready {
            return;
        }
        if let ([body], Some(brep)) = (bodies, &self.brep) {
            let part = (body.as_str(), brep, &self.check);
            if let Some(why) = make_mold::refused_before(part, s, marks, &self.panel.values) {
                self.panel.no_mold(s, why);
            }
        }
    }
}

/// [`check_within`] of a part that is read already, from STEP or from SolidCraft's lists (direct.rs).
pub fn check_brep(
    brep: &Brep,
    s: &mold::Settings,
    marks: &[Value],
    bodies: &[String],
    model_faces: &[Value],
    memory: Option<Memory>,
) -> Result<Checked, String> {
    memory::check(brep, s, memory)?;
    let s = &hinge::with_marks(s, brep, marks)?;
    let name = match bodies {
        [one] => one.clone(),
        _ => t("report.design").to_string(),
    };
    let check = mold::check(&name, brep, s)?;
    let (sc, matched) = named_faces(brep, model_faces);
    let rows = report::rows(&check, &sc, &matched, bodies);
    let named = matched.iter().filter(|m| m.is_some()).count();
    let hint_rows = hints::rows(&check, &sc, &matched, bodies);
    let mut reply = report::reply(&check, &rows, brep.faces.len(), named);
    reply["hints"] = hints::reply(&check, &hint_rows);
    let mut panel = report::panel(&check, &rows, bodies, brep.faces.len());
    panel.pour = pour::Shown::of(&check.process)?;
    if let Some(advice) = &panel.pour.advice {
        reply["pour"] = serde_json::json!(advice);
    }
    let names: Vec<Vec<String>> = rows.iter().map(|r| r.faces.clone()).collect();
    let report = mold::shop::report(&check, &names);
    Ok(Checked {
        check,
        reply,
        panel,
        report,
        rows,
        hint_rows,
        brep: None,
    })
}

/// The `select.set` parameters for a finding's row. The row names its bodies; `bodies` are those
/// that the design has now, in any order and with the copies or not: a body that is gone is refused
/// here, because a command that SolidCraft refuses fails the whole call.
pub fn select_params(row: &str, bodies: &[String]) -> Result<Value, String> {
    let picks = report::parse_row(row)?;
    if picks.is_empty() {
        return Err(t("error.no_faces").into());
    }
    let items: Result<Vec<Value>, String> = picks
        .iter()
        .map(|(body, i)| {
            if !bodies.contains(body) {
                return Err(t("error.design_changed").into());
            }
            Ok(serde_json::json!({"type": "face", "body": body, "index": i}))
        })
        .collect();
    Ok(serde_json::json!({"items": items?}))
}
