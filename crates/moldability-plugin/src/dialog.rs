//! The `check` dialog as the input schema SolidCraft draws it from: the fields, choices and
//! headings, with their texts from the catalog (text.rs). What a value means is in options.rs.
//! Provenance: our own form; the `x-solidcraft-` keys are SolidCraft's documented dialog schema
//! (Apache-2.0), v0.60.2.

use crate::options::{GATES, PARTING_LOWEST, PULLS, machines, materials, process_title};
use crate::text::{LANGUAGES, REVIEWED, language_choices, t};
use crate::{hinge, pick};
use serde_json::{Map, Value, json};

/// One choice of a list in the dialog: its value and its title.
fn choice(id: &str, title: &str) -> Value {
    json!({"const": id, "title": title})
}

/// The choices of `list`, given as `(value, text id of the title)`.
fn choices(list: &[(&str, &'static str)]) -> Vec<Value> {
    list.iter().map(|(id, text)| choice(id, t(text))).collect()
}

/// The choices of `list`, given as `(value, title)`.
fn named(list: Vec<(String, String)>) -> impl Iterator<Item = Value> {
    list.into_iter().map(|(id, title)| choice(&id, &title))
}

/// Adds the field `key` to the dialog: its title, the heading it is under, if any (text ids),
/// and the rest of its schema.
fn add(
    props: &mut Map<String, Value>,
    (key, title): (&str, &'static str),
    section: Option<&'static str>,
    mut schema: Value,
) {
    schema["title"] = json!(t(title));
    if let Some(s) = section {
        schema["x-solidcraft-section"] = json!(t(s));
    }
    props.insert(key.into(), schema);
}

/// The `check` entry's input schema: the dialog. `additionalProperties` lets the panel's
/// **Check part** button send its click event to the same entry.
pub fn check_schema() -> Result<Value, String> {
    let mut ids = vec!["injection"];
    ids.extend(mold::cast::CASTING);
    ids.extend([mold::rotational::PROCESS, mold::rubber::PROCESS]);
    let titled = |id: &str| Ok(choice(id, &process_title(id)?));
    let processes: Vec<Value> = ids.into_iter().map(titled).collect::<Result<_, String>>()?;
    let materials: Vec<Value> = named(materials()?).collect();
    let mut pulls = choices(&PULLS);
    pulls.extend(choices(&[
        (pick::PICK, "choice.pull.pick"),
        (pick::XYZ, "choice.pull.xyz"),
    ]));
    let mut machine_list = choices(&[("", "choice.machine.none")]);
    machine_list.extend(named(machines()?));
    let hinges = choices(&[
        (hinge::NONE, "choice.hinge.none"),
        (hinge::PICK, "choice.hinge.pick"),
    ]);
    let faces = |accept: &[&str]| json!({"version": 1, "accept": accept});
    let when = |field: &str, eq: &str| json!({"field": field, "eq": eq});
    let text = || json!({"type": "string", "default": ""});

    let mut props = Map::new();
    // The fields stand in the order of the work (CamCraftLabs#1505): the process first, the way to
    // pull it, then one section after another, each heading once. SolidCraft draws a heading above
    // every field that has `x-solidcraft-section`, so only the first field of a section, which
    // always shows, has it. The root's `x-solidcraft-field-order` keeps that order in SolidCraft's
    // dialog, and the serde_json `preserve_order` feature keeps it in the manifest.
    let p = &mut props;
    add(
        p,
        ("process", "field.process"),
        None,
        json!({"type": "string", "default": "injection", "oneOf": processes}),
    );
    add(
        p,
        ("material", "field.material"),
        None,
        json!({"type": "string", "default": mold::material::DEFAULT, "oneOf": materials}),
    );
    add(
        p,
        ("pull", "field.pull"),
        None,
        json!({"type": "string", "default": "+z", "oneOf": pulls}),
    );
    add(
        p,
        ("pull_pick", "field.pull_pick"),
        None,
        json!({"type": "array", "maxItems": 1,
               "x-solidcraft-selection": faces(&["face", "edge"]),
               "x-solidcraft-visible-when": when("pull", pick::PICK)}),
    );
    add(
        p,
        ("pull_xyz", "field.pull_xyz"),
        None,
        json!({"type": "string", "default": "",
               "x-solidcraft-visible-when": when("pull", pick::XYZ)}),
    );
    // The user's language (CamCraftLabs#1504): the panel, the refusals and the findings in it
    // after the next press. The labels of plugin.json (the ribbon, the menu, the dialog titles)
    // stay English: they are made when the package is built. The Settings say that the languages
    // beside English are machine translated and no native speaker has reviewed them, and drop the
    // sentence when every language was reviewed (CamCraftLabs#1633).
    let offered: Vec<&str> = LANGUAGES.iter().map(|(tag, _)| *tag).collect();
    let mut language = json!({"type": "string", "default": "en", "oneOf": language_choices()});
    if let Some(notice) = plugin_panel::notice::field_notice(&offered, REVIEWED) {
        language["description"] = json!(notice);
    }
    add(p, ("language", "field.language"), None, language);
    add(
        p,
        ("parting", "field.parting"),
        Some("section.parting"),
        json!({"type": "number", "default": PARTING_LOWEST, "unit": "mm"}),
    );
    add(p, ("shutoff_faces", "field.shutoff_faces"), None, text());
    add(
        p,
        ("machine", "field.machine"),
        Some("section.mold"),
        json!({"type": "string", "default": "", "oneOf": machine_list}),
    );
    add(
        p,
        ("gate", "field.gate"),
        None,
        json!({"type": "string", "default": "edge", "oneOf": choices(&GATES)}),
    );
    add(
        p,
        ("measured_ratio", "field.measured_ratio"),
        None,
        json!({"type": "number", "default": 0, "minimum": 0}),
    );
    add(
        p,
        ("gate_at", "field.gate_at"),
        Some("section.hinge"),
        text(),
    );
    add(
        p,
        ("hinge", "field.hinge"),
        None,
        json!({"type": "string", "default": hinge::NONE, "oneOf": hinges}),
    );
    add(
        p,
        ("hinge_faces", "field.hinge_faces"),
        None,
        json!({"type": "array", "x-solidcraft-selection": faces(&["face"]),
               "x-solidcraft-visible-when": when("hinge", hinge::PICK)}),
    );
    add(
        p,
        ("hardness", "field.hardness"),
        Some("section.rubber"),
        json!({"type": "number", "default": 0, "minimum": 0, "maximum": 100}),
    );
    add(
        p,
        ("side_actions", "field.side_actions"),
        Some("section.side_actions"),
        text(),
    );
    add(
        p,
        ("snap_arms", "field.snap_arms"),
        Some("section.snap_arms"),
        text(),
    );
    add(
        p,
        ("flow_leaders", "field.flow_leaders"),
        Some("section.walls"),
        text(),
    );
    add(
        p,
        ("texture_faces", "field.texture_faces"),
        Some("section.texture"),
        text(),
    );
    add(
        p,
        ("texture_depth", "field.texture_depth"),
        None,
        json!({"type": "number", "default": 0, "minimum": 0, "unit": "mm"}),
    );
    add(
        p,
        ("cosmetic_faces", "field.cosmetic_faces"),
        Some("section.finish"),
        text(),
    );
    add(
        p,
        ("threads", "field.threads"),
        Some("section.threads"),
        text(),
    );
    Ok(json!({"type": "object", "additionalProperties": true,
             "x-solidcraft-field-order": "declared", "properties": props}))
}
