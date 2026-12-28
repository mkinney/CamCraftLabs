//! The vise jaws the plugin draws round a part (CamCraftLabs#1085): the **Show jaws** entry
//! ([`ENTRY`]) picks the setup and the jaw kind the ways to hold suggest, places the jaws round
//! the part and refuses with a reason when they cannot be placed or would cut into the part. The
//! commands that draw them are `machinability::jaws_script`; the host calls are in
//! component/show_jaws.rs. Plain Rust, tested natively.
//! Provenance: our own code against SolidCraft's plugin contract (wit/plugin.wit, world
//! `machinability`), v0.60.2.

use crate::text::{field_error, t, tf};
use machinability::Analysis;
use machinability::brep::Brep;
use machinability::jaws::{self, JawType, Refusal, Sizes};
use machinability::jaws_script::{self, Names};
use machinability::settings::Settings;
use serde_json::{Value, json};

/// The entry of **Show jaws**: a ribbon button and an entry a script or an agent calls.
pub const ENTRY: &str = "show-jaws";

/// The entry's input schema, also the dialog of its ribbon button: both fields may stay empty, then
/// the ways to hold suggest them.
pub fn schema() -> Result<Value, String> {
    let kind = |id: &str, title: &'static str| json!({"const": id, "title": t(title)});
    Ok(
        json!({"type": "object", "additionalProperties": true, "properties": {
        "setup": {"type": "string", "title": t("field.jaws.setup"), "default": "",
                  "description": t("field.jaws.setup.help")},
        "jaws": {"type": "string", "title": t("field.jaws.kind"), "default": "",
                 "description": t("field.jaws.kind.help"), "oneOf": [
                    kind("", "choice.jaws.suggested"),
                    kind("plain", "choice.jaws.plain"),
                    kind("step", "choice.jaws.step"),
                    kind("v", "choice.jaws.v"),
                    kind("soft", "choice.jaws.soft")]}}}),
    )
}

/// The setup and the jaw kind the call asks for: the `setup` field names a setup by its side, the
/// `jaws` field names the kind (`plain`, `step`, `v` or `soft`). Without a `jaws` field the kind
/// is the one the first way to hold that is a jaw suggests, the soft jaws last of all (they are
/// the blocks the shop mills to the part, CamCraftLabs#1294); without a `setup` field the setup
/// is the first whose ways hold the part with jaws.
pub fn pick(analysis: &Analysis, params: &Value) -> Result<(usize, JawType), String> {
    let kind = match params.get("jaws") {
        None | Some(Value::Null) => None,
        // The dialog sends an empty text for a field that is not filled in.
        Some(Value::String(s)) if s.trim().is_empty() => None,
        Some(Value::String(s)) => Some(match s.trim().to_ascii_lowercase().as_str() {
            "plain" => JawType::Plain,
            "step" => JawType::Step,
            "v" => JawType::V,
            "soft" => JawType::Soft,
            _ => return Err(field_error("jaws", t("error.jaws.badtype"))),
        }),
        Some(_) => return Err(field_error("jaws", t("error.jaws.badtype"))),
    };
    let side = match params.get("setup") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) if s.trim().is_empty() => None,
        Some(Value::String(s)) => Some(s.trim().to_string()),
        Some(_) => return Err(field_error("setup", t("error.jaws.badsetup_text"))),
    };
    let candidates: Vec<usize> = analysis
        .setup_plan
        .iter()
        .enumerate()
        .filter(|(_, p)| side.as_ref().is_none_or(|s| p.side.eq_ignore_ascii_case(s)))
        .map(|(i, _)| i)
        .collect();
    if candidates.is_empty() {
        let side = side.unwrap_or_default();
        return Err(field_error(
            "setup",
            &tf("error.jaws.badsetup", &[("setup", &side)]),
        ));
    }
    match kind {
        Some(kind) => Ok((candidates[0], kind)),
        None => {
            // The kinds that close on a pair of faces come first, in the order of the plan; the
            // soft jaws are suggested only when no other kind of jaw fits the part (CamCraftLabs#1294).
            for &i in &candidates {
                if let Some(kind) = jaw_way(&analysis.hold_ways[i], false) {
                    return Ok((i, kind));
                }
            }
            for &i in &candidates {
                if let Some(kind) = jaw_way(&analysis.hold_ways[i], true) {
                    return Ok((i, kind));
                }
            }
            Err(t("error.jaws.noway").to_string())
        }
    }
}

/// The kind of jaw the first way to hold that is a jaws suggests, the soft jaws or not as `soft`
/// says: `false` takes the kinds that close on a pair of faces, `true` the soft jaws.
fn jaw_way(ways: &[machinability::holdways::Way], soft: bool) -> Option<JawType> {
    ways.iter().find_map(|w| {
        let kind = JawType::of_way(&w.id)?;
        ((kind == JawType::Soft) == soft).then_some(kind)
    })
}

/// The jaws of the kind `kind` round the part, on the setup `setup` of the plan: the placement
/// ([`machinability::jaws::place`]) and the check that they clear the part
/// ([`machinability::jaws::overlap`]), refused with a reason in words when either refuses.
pub fn draw(
    brep: &Brep,
    setup: usize,
    kind: JawType,
    s: &Settings,
    sizes: &Sizes,
    analysis: &Analysis,
) -> Result<jaws::Jaws, String> {
    let from = analysis.setup_plan.get(setup..).unwrap_or_default();
    let (p, later) = from
        .split_first()
        .ok_or_else(|| tf("error.jaws.nosetup", &[("setup", &setup.to_string())]))?;
    let jaws = jaws::place(brep, (p, later), kind, s, sizes).map_err(|r| refusal(r, sizes))?;
    if let Some((depth, count)) = jaws::overlap(brep, &jaws) {
        return Err(tf(
            "error.jaws.overlap",
            &[("depth", &format_mm(depth)), ("count", &count.to_string())],
        ));
    }
    Ok(jaws)
}

/// The refusal in words.
fn refusal(r: Refusal, sizes: &Sizes) -> String {
    match r {
        Refusal::NoPair => t("error.jaws.nopair").to_string(),
        Refusal::NoRound => t("error.jaws.noround").to_string(),
        Refusal::NoOutline => t("error.jaws.nooutline").to_string(),
        Refusal::Apart { min } => tf("error.jaws.apart", &[("min", &format_mm(min))]),
        Refusal::Bends => t("error.jaws.bends").to_string(),
        Refusal::NarrowStep { gap } => tf(
            "error.jaws.narrowstep",
            &[
                ("min", &format_mm(2.0 * sizes.step_d)),
                ("gap", &format_mm(gap)),
            ],
        ),
        Refusal::Wide { gap, vise } => tf(
            "error.jaws.wide",
            &[("gap", &format_mm(gap)), ("vise", &format_mm(vise))],
        ),
        Refusal::LowGrip { grip, min } => tf(
            "error.jaws.lowgrip",
            &[("grip", &format_mm(grip)), ("min", &format_mm(min))],
        ),
        Refusal::RoundSize { size, min, max } => tf(
            "error.jaws.roundsize",
            &[
                ("size", &format_mm(size)),
                ("min", &format_mm(min)),
                ("max", &format_mm(max)),
            ],
        ),
    }
}

/// A distance in mm as a number in words, at a micron.
fn format_mm(x: f64) -> String {
    let s = format!("{x:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// The two jaws as SolidCraft named them (`names`: asked name to given name). The boxes that the V
/// groove was cut with are used up by then, so they are not in the design.
pub fn drawn(jaws: &jaws::Jaws, names: &Names) -> Vec<String> {
    jaws_script::bodies(jaws)
        .iter()
        .filter_map(|asked| names.get(*asked).cloned())
        .collect()
}

/// The jaw kind in words, for the status line.
pub fn kind_word(kind: JawType) -> &'static str {
    match kind {
        JawType::Plain => "plain",
        JawType::Step => "step",
        JawType::V => "V",
        JawType::Soft => "soft",
    }
}

/// The status line after the jaws are drawn: what they are, what they cover and how far they
/// grip. Of the soft jaws it says that they are blanks which the shop still has to mill; their
/// faces are in the reply only, because the panel shows three rows.
pub fn status(jaws: &jaws::Jaws) -> String {
    let faces = jaws
        .faces
        .iter()
        .map(|f| f.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    let height = format_mm(jaws.grip_height);
    let length = format_mm(jaws.grip_length);
    if jaws.kind == JawType::Soft {
        return tf(
            "status.jaws.soft",
            &[
                ("side", &jaws.side),
                ("height", &height),
                ("length", &length),
            ],
        );
    }
    tf(
        "status.jaws",
        &[
            ("kind", &kind_word(jaws.kind)),
            ("side", &jaws.side),
            ("faces", &faces),
            ("height", &height),
            ("length", &length),
        ],
    )
}

/// The reply of a run that drew the jaws: the kind, the setup, the faces covered, the grip and
/// the bodies drawn (`names`, the two jaws as SolidCraft named them).
pub fn reply(jaws: &jaws::Jaws, names: &[String], status: &str) -> Value {
    json!({
        "jaws": {
            "kind": kind_word(jaws.kind),
            "side": jaws.side,
            "faces": jaws.faces,
            "grip_height": jaws.grip_height,
            "grip_length": jaws.grip_length,
            "bodies": names,
        },
        "status": status,
    })
}
