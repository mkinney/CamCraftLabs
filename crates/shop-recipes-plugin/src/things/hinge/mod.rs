//! A hinge of two leaves and a pin: rolled from strip, bent and welded or riveted, or milled from a
//! block (CamCraftLabs#1297).
//! Provenance: our own geometry and words; the sources are in `sources.json`, named on the page.

pub mod bends;
pub mod draw;
pub mod pictures;
pub mod recipe;
pub mod sizes;
pub mod sweep;

use crate::text::t;
use crate::thing::{Plan, Refusal, Thing};
use serde_json::{Map, Value, json};
use sizes::{HOLES, KNUCKLES, OPENING, Sizes, Way};

pub const THING: Thing = Thing {
    id: "hinge",
    title: "hinge.form.title",
    text: "hinge.form.text",
    button: "hinge.form.button",
    prefix: "hinge_",
    texts: include_str!("en.json"),
    sources: include_str!("sources.json"),
    form,
    plan,
};

fn plan(params: &Value) -> Result<Plan, Refusal> {
    let s = Sizes::read(params)?;
    Ok(Plan {
        script: draw::script(&s),
        volumes: draw::volumes(&s),
        motion: Some(draw::motion(&s)),
        unit: s.unit,
        recipe: recipe::recipe(&s),
    })
}

/// The form: the sizes first, then what has a good default. SolidCraft shows the fields in the
/// order of their names, so the names are chosen to give this order and to keep each section
/// together (a test looks at it).
fn form() -> Value {
    let mut props = Map::new();
    let mut add = |name: &str, section: Option<&str>, mut schema: Value| {
        schema["title"] = json!(t(&format!("hinge.field.{name}")));
        if let Some(s) = section {
            schema["x-solidcraft-section"] = json!(t(s));
        }
        props.insert(name.into(), schema);
    };
    let choice = |id: &str, key: &str| json!({"const": id, "title": t(key)});
    let ways: Vec<Value> = Way::ALL
        .iter()
        .map(|w| choice(w.id(), &format!("hinge.way.{}", w.id())))
        .collect();
    let materials: Vec<Value> = bends::MATERIALS
        .iter()
        .map(|m| choice(m.id, m.text))
        .collect();
    let text = |default: &str| json!({"type": "string", "default": default});
    let whole = |default: u32, max: u32| {
        json!({"type": "integer", "default": default, "minimum": 0, "maximum": max})
    };
    add(
        "how",
        None,
        json!({"type": "string", "default": Way::Rolled.id(), "oneOf": ways}),
    );
    add(
        "material",
        None,
        json!({"type": "string", "default": bends::MATERIALS[0].id, "oneOf": materials}),
    );
    add("length", None, text("60 mm"));
    add("width", None, text("30 mm"));
    add("thickness", None, text("2 mm"));
    add("pin", None, text("5 mm"));
    add(
        "opening",
        None,
        json!({"type": "number", "default": 180, "minimum": OPENING.0, "maximum": OPENING.1}),
    );
    let holes = Some("hinge.section.holes");
    add("with_holes", holes, whole(2, HOLES));
    add("with_holes_size", holes, text("4.5 mm"));
    let more = Some("hinge.section.more");
    add("with_own_knuckles", more, whole(0, KNUCKLES.1));
    add("with_own_play", more, text(""));
    add("with_own_gap", more, text("0.5 mm"));
    Value::Object(props)
}
