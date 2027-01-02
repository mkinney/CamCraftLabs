//! machinability as a SolidCraft plugin (CamCraftLabs#220): rates the design that is open in
//! SolidCraft with the checks of the CLI, MCP server and web page (CamCraftLabs#33), and shows
//! the score, setups, deductions and findings in a docked panel. No AI, no network.
//!
//! How it reads the design (docs/decisions/220-machinability-plugin.md): the `rate` entry has
//! SolidCraft export the open design to STEP in the folder the user approved at install
//! (`file.export_step`), reads the file back (`files.read-file`) and gives it to the web page's
//! STEP reader (machinability-web, monstertruck-io), so the analysis is the same code as the
//! page's. The faces are then matched to SolidCraft's `model.faces`, so a finding names its faces
//! and a click on it selects them (`select.set`).
//!
//! Everything but the host calls is plain Rust here and tested natively; `component` (built for
//! wasm32 only) is the glue to SolidCraft's WIT contract (wit/).
//! Provenance: our own code; the SolidCraft plugin API is SolidCraft's `docs/plugins.md` and
//! `crates/craft-plugin/wit/plugin.wit` (Apache-2.0), v0.60.2.

pub mod agent;
pub mod call;
pub mod clean;
pub mod copies;
pub mod driven;
pub mod faces;
pub mod failure;
pub mod fix;
pub mod fixarea;
pub mod fixmore;
pub mod frame;
pub mod growroom;
pub mod intent;
pub mod jaws;
pub mod jaws_line;
pub mod language;
pub mod lengths;
pub mod list;
pub mod listen;
pub mod lists;
pub mod made_from;
pub mod make_it;
pub mod manifest;
pub mod on;
pub mod onbody;
pub mod options;
pub mod other_sides;
pub mod overview;
pub mod page;
pub mod panel;
pub mod partial;
pub mod placed;
pub mod rated;
pub mod relieve;
pub mod report;
pub mod requirement;
pub mod room;
pub mod runlog;
pub mod saved;
pub mod steps;
pub mod tapped;
pub mod text;
pub mod unrated;
pub mod update;
pub mod ways;

#[cfg(all(target_arch = "wasm32", feature = "component"))]
mod component;

use machinability::Analysis;
use machinability::brep::{Brep, UNREAD};
use machinability_web::step::{ReadError, read_to_rate};
use serde_json::Value;
use text::{t, tf};

/// The file the design is exported to, in the approved folder ([`WORK_GRANT`]).
pub const STEP_FILE: &str = "machinability-plugin.step";
/// The name of the approved folder in the manifest. SolidCraft 0.60.2's install dialog shows only
/// this name and the access beside the folder box (a grant has no description field), so the
/// name says what the folder is for (CamCraftLabs#307). Builds before #307 named it `work`.
pub const WORK_GRANT: &str = "work-folder-for-step-export";
/// The most bodies whose faces are named (one `model.faces` call each).
pub const MAX_NAMED_BODIES: usize = 64;
/// The shop report **Export report** writes, in the approved folder
/// (CamCraftLabs#574, a web page since #1415; SolidCraft 0.60.2 gives a plugin no save dialog and
/// no clipboard).
pub const REPORT_FILE: &str = "machinability-report.html";

/// One rating: the analysis, the reply of `rate`, the panel's cells, the findings list's
/// model (list.rs), which the panel's clicks draw again, and the shop report.
pub struct Rated {
    pub analysis: Analysis,
    pub reply: Value,
    pub cells: Vec<(String, report::Cell)>,
    pub model: list::Model,
    /// The shop report, with the faces named as the panel names them (page.rs makes the page).
    pub report: findings::ShopReport,
    /// The part, for the picture of the page.
    pub brep: Brep,
    /// The settings of the analysis, with the threads that the design names.
    pub settings: machinability::Settings,
}

/// The text of an exported STEP file. STEP text is ASCII by the standard; a file that is not
/// UTF-8 is read as ISO-8859-1.
pub fn step_from_bytes(bytes: Vec<u8>) -> String {
    match String::from_utf8(bytes) {
        Ok(s) => s,
        Err(e) => e.into_bytes().iter().map(|&c| c as char).collect(),
    }
}

/// The body names in the reply of `inspect.measure {"names_only": true}`.
pub fn body_names(reply: &Value) -> Vec<String> {
    reply
        .get("bodies")
        .and_then(Value::as_array)
        .map(|bodies| {
            bodies
                .iter()
                .filter_map(|b| b.get("name").and_then(Value::as_str).map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

/// Refuses a part with a face that could not be read: it is rated without that face, but nothing is
/// changed or planned on a part that is not wholly known (CamCraftLabs#1630).
pub fn whole(brep: &Brep) -> Result<(), String> {
    match brep.faces.iter().find(|f| f.kind == UNREAD) {
        Some(f) => Err(tf("error.unread_face", &[("face", &f.id)])),
        None => Ok(()),
    }
}

/// The solids of the STEP text that SolidCraft exported. A face that cannot be read has a stand-in.
pub(crate) fn read(step_text: &str) -> Result<Brep, String> {
    read_to_rate(step_text).map_err(|e| match e {
        ReadError::TooLarge { most } => tf("error.too_large", &[("most", &most)]),
        ReadError::Other(e) => e,
    })
}

/// Reads the STEP text SolidCraft exported, analyzes it, and names the faces from the
/// `model.faces` replies (one per body, in the order of `bodies`; fewer when not every body
/// was asked).
pub fn rate(
    step_text: &str,
    s: &machinability::Settings,
    bodies: &[String],
    model_faces: &[Value],
) -> Result<Rated, String> {
    rate_within(step_text, s, bodies, model_faces, None)
}

/// The memory a rating may still take: the bytes left and the plugin's whole limit.
#[derive(Debug, Clone, Copy)]
pub struct Memory {
    pub free: usize,
    pub limit: usize,
}

/// [`rate`], refused before the analysis when it would need more than `memory` has left
/// (CamCraftLabs#315): running out of memory stops the plugin with no word in its panel.
pub fn rate_within(
    step_text: &str,
    s: &machinability::Settings,
    bodies: &[String],
    model_faces: &[Value],
    memory: Option<Memory>,
) -> Result<Rated, String> {
    rate_part(
        placed::Part::still(read(step_text)?),
        s,
        bodies,
        model_faces,
        memory,
    )
}

/// [`rate_within`] for a part that is read: it is rated in its own axes, and its faces are named and
/// its findings have their points where it stands in the design (CamCraftLabs#1446).
pub fn rate_part(
    part: placed::Part,
    s: &machinability::Settings,
    bodies: &[String],
    model_faces: &[Value],
    memory: Option<Memory>,
) -> Result<Rated, String> {
    let brep = &part.brep;
    if let Some(m) = memory {
        failure::check_memory(failure::memory_need(brep, s), m.free, m.limit)?;
    }
    let name = match bodies {
        [one] => one.clone(),
        _ => t("report.design").to_string(),
    };
    let sc: Vec<faces::ScFace> = model_faces
        .iter()
        .enumerate()
        .flat_map(|(b, reply)| faces::parse_model_faces(b, reply))
        .collect();
    let matched = faces::match_part(&part, &sc);
    // A hole whose face names a thread is checked as that thread (CamCraftLabs#616).
    let mut s = s.clone();
    s.hole_threads.extend(tapped::named(brep, &sc, &matched));
    // No corner relief on a face whose name says that it seals (CamCraftLabs#1285).
    s.seal_faces.extend(relieve::sealing(brep, &sc, &matched));
    let s = &s;
    let analysis = machinability::analyze(&name, brep, s)?;
    let (names, ids) = report::rows(&analysis, &sc, &matched, bodies);
    let mut reply = report::reply(&analysis, &names, bodies);
    // Each finding's panel row id, so a caller can click it (`show`, the fix buttons) as the
    // panel does, and its point in mm, so a caller can tell which corner a row is (CamCraftLabs#310).
    if let Some(list) = reply.get_mut("findings").and_then(Value::as_array_mut) {
        for (i, (f, id)) in list.iter_mut().zip(&ids).enumerate() {
            f["row"] = Value::String(id.clone());
            if let Some(m) = analysis.marks.get(i) {
                f["at"] = serde_json::json!(part.out(m.faces.first().copied(), m.at));
            }
        }
    }
    // The verdict against the design's pass/fail requirement (CamCraftLabs#398): none until
    // `requirement::add` gives the design's line.
    reply[requirement::KEY] = Value::Null;
    // The settings used and the design's intent (CamCraftLabs#395): none until `intent::add`.
    reply[intent::KEY] = Value::Null;
    reply["faces_named"] = matched.iter().filter(|m| m.is_some()).count().into();
    reply["faces"] = brep.faces.len().into();
    // The hole and radius fixes of each finding (CamCraftLabs#312), so a caller sees what
    // each would do before it asks for one, and the panel's fix area says it on a row click.
    let offers = machinability::holefix::offers(brep, &analysis, s);
    // The reply format and each finding's fix calls, for agents (CamCraftLabs#395).
    agent::add(&mut reply, &offers);
    reply["fixes"] = serde_json::json!(offers);
    let radius = machinability::fix::default_radius(s);
    let (_, mut model) = report::cells(&analysis, brep, bodies, &ids, radius);
    model.fixes = fixmore::fix_lines(&offers);
    let rating = steps::make::Rating {
        analysis: &analysis,
        brep,
        ids: &ids,
        offers: &offers,
        settings: s,
        radius,
    };
    // What each button does on each row: the tabs Fix and All both tell it from here.
    let on = on::of(&rating, &model, bodies.len());
    let mut todo = steps::make::steps(&rating, &model, &on);
    model.on = Some(on);
    let unread = steps::open::unread(bodies.len(), model_faces);
    todo.open = steps::open::open(&analysis, s, &sc, unread)?;
    model.overview = overview::lines(&rating, &model, &todo);
    model.steps = Some(todo);
    model.sides = other_sides::sides(&analysis, s);
    model.sides.from = made_from::made_from(brep, s);
    reply["groups"] = report::groups(&model);
    let saved = list::Saved::new(model, t("status.rated"));
    // What the panel's list shows first, for a caller and the CI cases (CamCraftLabs#309).
    reply["list"] = serde_json::json!({
        "rule_rows": saved.model.rules.len(),
        "first_rule": saved.model.rules.first().map(|r| r.rule_id.clone()),
        "rows": overview::rows(&saved).len() / 3,
    });
    let report = machinability::shop::report(&analysis, &names);
    let cells = report::screen(&saved);
    let model = saved.model;
    let mut rated = Rated {
        analysis,
        reply,
        cells,
        model,
        report,
        brep: part.brep,
        settings: s.clone(),
    };
    // The tap drill proposals and the checked threads (CamCraftLabs#616).
    tapped::add(&mut rated);
    Ok(rated)
}

/// The `select.set` parameters for a finding's row, with the body names of the design.
pub fn select_params(row: &str, bodies: &[String]) -> Result<Value, String> {
    let picks = report::parse_row(row)?;
    if picks.is_empty() {
        return Err(t("error.no_faces").into());
    }
    let items: Result<Vec<Value>, String> = picks
        .iter()
        .map(|(b, i)| {
            let body = bodies.get(*b).ok_or(t("error.design_changed"))?;
            Ok(serde_json::json!({"type": "face", "body": body, "index": i}))
        })
        .collect();
    Ok(serde_json::json!({"items": items?}))
}
