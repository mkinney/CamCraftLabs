//! The slash commands the bot offers (the JSON that Discord's command registration takes),
//! and the commands that wait for a tool that is not merged. Printing this JSON is all the
//! bot does with registration: it never calls Discord. Our own code.

use serde_json::{Value, json};

use crate::cmd_help::ASK_TYPES;
use crate::cmd_support::FEATURES;

/// Commands of the issue that answer "not ready yet", and what each still lacks. Empty now:
/// every tool of the issue is merged and wired in. A tool that is added to the issue before
/// it is merged goes here, and a test fails when a registered command is on this list.
pub const NOT_READY: [(&str, &str); 0] = [];

const STRING: u8 = 3;
const BOOL: u8 = 5;
const NUMBER: u8 = 10;
const ATTACHMENT: u8 = 11;

fn opt(kind: u8, name: &str, description: &str, required: bool) -> Value {
    json!({ "type": kind, "name": name, "description": description, "required": required })
}

fn auto(name: &str, description: &str) -> Value {
    json!({ "type": STRING, "name": name, "description": description, "required": true, "autocomplete": true })
}

fn maybe_auto(name: &str, description: &str) -> Value {
    json!({ "type": STRING, "name": name, "description": description, "required": false, "autocomplete": true })
}

fn public() -> Value {
    opt(
        BOOL,
        "post_to_channel",
        "Show the answer to the channel (default: only you see it)",
        false,
    )
}

fn sub(name: &str, description: &str, mut options: Vec<Value>) -> Value {
    options.push(public());
    json!({ "type": 1, "name": name, "description": description, "options": options })
}

fn num(name: &str, description: &str) -> Value {
    opt(NUMBER, name, description, true)
}

/// The commands for registration, only those whose tool is merged.
pub fn commands() -> Value {
    let features: Vec<Value> = FEATURES
        .iter()
        .map(|f| json!({ "name": f, "value": f }))
        .collect();
    let types: Vec<Value> = ASK_TYPES
        .iter()
        .map(|t| json!({ "name": t, "value": t }))
        .collect();
    json!([
        {
            "name": "ncfact",
            "description": "Cited facts for a G or M code on a control (document and page)",
            "options": [
                auto("control", "The control"),
                {"type": STRING, "name": "code", "description": "For example G01 or M30",
                 "required": true, "max_length": 12},
                public()
            ]
        },
        {
            "name": "formula",
            "description": "Scallop height, chip thinning, spindle speed and feed, with the source",
            "options": [
                sub("scallop-height", "Cusp height between ball-end passes",
                    vec![num("radius", "Ball radius, mm"), num("stepover", "Stepover, mm")]),
                sub("scallop-stepover", "Stepover that leaves a given cusp",
                    vec![num("radius", "Ball radius, mm"), num("cusp", "Cusp height, mm")]),
                sub("chip-thinning", "Mean chip thickness for a radial width of cut",
                    vec![num("feed_per_tooth", "mm"), num("radial_width", "mm"), num("diameter", "Cutter diameter, mm")]),
                sub("rpm", "Spindle speed from surface speed",
                    vec![num("surface_speed", "m/min"), num("diameter", "mm")]),
                sub("feed", "Table feed from feed per tooth",
                    vec![num("feed_per_tooth", "mm"), num("teeth", "Number of teeth"), num("rpm", "rev/min")])
            ]
        },
        {
            "name": "nclint",
            "description": "Lint an attached G-code program (CamCraft output); the file is not kept",
            "options": [
                opt(ATTACHMENT, "file", "The program (plain text, up to 200 kB)", true),
                auto("control", "The control whose rules to use"),
                public()
            ]
        },
        {
            "name": "machinability",
            "description": "Score and findings for an attached STEP part; the file is not kept",
            "options": [
                opt(ATTACHMENT, "file", "The part (.step or .stp, up to 10 MB)", true),
                public()
            ]
        },
        {
            "name": "audit",
            "description": "Project review of an attached CamCraft project; the file is not kept",
            "options": [
                opt(ATTACHMENT, "file", "The project (.camproj, up to 8 MiB)", true),
                public()
            ]
        },
        {
            "name": "support",
            "description": "Support tier, stage, capabilities and help asks of a machine or a post",
            "options": [
                maybe_auto("vendor", "The machine's vendor"),
                maybe_auto("model", "The machine (give this or a post)"),
                maybe_auto("post", "The post (give this or a machine)"),
                {"type": STRING, "name": "feature", "description": "One feature only",
                 "required": false, "choices": features},
                public()
            ]
        },
        {
            "name": "helpwanted",
            "description": "Open help asks for a machine, control or capability, with the time each takes",
            "options": [
                {"type": STRING, "name": "type", "description": "The kind of help",
                 "required": false, "choices": types},
                maybe_auto("capability", "A machine capability"),
                maybe_auto("control", "A post or control"),
                public()
            ]
        },
        {
            "name": "report",
            "description": "The four-number LABS-TP1 support report: the tier the bands give and the filled link",
            "options": [
                auto("post", "The post"),
                auto("machine", "Your machine, from the list"),
                num("x", "Length X, as measured"),
                num("y", "Width Y, as measured"),
                num("bore", "Bore diameter, as measured"),
                num("depth", "Bore depth, as measured"),
                {"type": STRING, "name": "notes", "description": "Anything else about the cut",
                 "required": false, "max_length": 500},
                {"type": STRING, "name": "units", "description": "Set the unit when the four numbers do not say",
                 "required": false, "choices": [{"name": "inch", "value": "inch"}, {"name": "mm", "value": "mm"}]},
                public()
            ]
        },
        {
            "name": "ican-help",
            "description": "A link to the \"I can help\" form, filled in from your choices",
            "options": [
                maybe_auto("control", "Your post or control"),
                public()
            ]
        }
    ])
}
