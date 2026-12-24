//! The SolidCraft command script that draws the vise jaws (CamCraftLabs#1085): one list of
//! commands the plugin runs as one undo step. It takes the old fixture bodies out, draws each jaw
//! as a blank box with its cuts in the built (world aligned) frame, turns and moves the body onto
//! the plan's frame, and colours both jaws. The plugin resolves the real body names from the
//! `created_bodies` replies as it runs ([`named`]), so a name the design already takes cannot
//! break the run.
//! Provenance: our own code against SolidCraft's command reference (v0.60.2): `solid.box`,
//! `solid.cylinder`, `solid.combine`, `solid.move`, `solid.remove`, `appearance.assign`.

use crate::geom::V;
use crate::jaws::{JawType, Jaws, Sizes, fixed_jaw, movable_jaw, v_jaw};
use crate::jaws_geo::{Cut, Solid};
use crate::text::{t, tf};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// A command of the script: the command and its parameters, as the plugin runs them.
pub type Script = Vec<(String, Value)>;

/// The names the script asked a body by, and the names SolidCraft gave it (`created_bodies`).
pub type Names = BTreeMap<String, String>;

/// Round to a micron: the script stays readable and the geometry does not move.
fn r(x: f64) -> f64 {
    (x * 1e6).round() / 1e6
}

/// The vector `v` as rounded numbers.
fn v3(v: V) -> Value {
    json!([r(v[0]), r(v[1]), r(v[2])])
}

/// The names of the two bodies that the script leaves in the design: the fixed jaw and the other.
pub fn bodies(jaws: &Jaws) -> [&'static str; 2] {
    let movable = match jaws.kind {
        JawType::V => v_jaw(),
        _ => movable_jaw(),
    };
    [fixed_jaw(), movable]
}

/// The commands that draw `jaws` as one undo step: `old` are the jaws of an earlier
/// press, taken out first (an empty list draws the jaws beside nothing else).
pub fn commands(jaws: &Jaws, sizes: &Sizes, old: &[String]) -> Script {
    let mut out: Script = Vec::new();
    if !old.is_empty() {
        out.push((
            "solid.remove".into(),
            json!({"bodies": old, "name": t("jaws.remove_old")}),
        ));
    }
    let [fixed, movable] = bodies(jaws);
    jaw(&mut out, &jaws.fixed, fixed, jaws, sizes);
    jaw(&mut out, &jaws.movable, movable, jaws, sizes);
    out.push((
        "appearance.assign".into(),
        json!({"bodies": [fixed, movable],
         "color": sizes.color, "opacity": sizes.opacity,
         "name": t("jaws.colour")}),
    ));
    out
}

/// One jaw body: its blank, its cuts, and the move onto the plan's frame.
fn jaw(out: &mut Script, solid: &Solid, name: &str, jaws: &Jaws, sizes: &Sizes) {
    let size = [
        solid.hi[0] - solid.lo[0],
        solid.hi[1] - solid.lo[1],
        solid.hi[2] - solid.lo[2],
    ];
    out.push((
        "solid.box".into(),
        json!({"length": r(size[0]), "width": r(size[1]), "height": r(size[2]),
         "corner": v3(solid.lo), "body_name": name, "name": tf("jaws.blank", &[("name", &name)])}),
    ));
    for (i, cut) in solid.cuts.iter().enumerate() {
        cut_command(out, cut, name, i, sizes);
    }
    let (axis, angle) = jaws.frame.axis_angle();
    let mut params = json!({"bodies": [name], "translate": v3(jaws.frame.origin),
        "name": tf("jaws.place", &[("name", &name)])});
    if angle.abs() > 1e-9 {
        params["axis"] = v3(axis);
        params["angle"] = json!(r(angle.to_degrees()));
        params["origin"] = json!([0.0, 0.0, 0.0]);
    }
    out.push(("solid.move".into(), params));
}

/// One cut out of the jaw `name`: a box or a cylinder cuts it directly; a V wedge is first the
/// intersection of two big boxes turned onto the groove's sides, then the cut.
fn cut_command(out: &mut Script, cut: &Cut, name: &str, i: usize, sizes: &Sizes) {
    match cut {
        Cut::Box { lo, hi } => {
            let size = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
            out.push((
                "solid.box".into(),
                json!({"length": r(size[0]), "width": r(size[1]), "height": r(size[2]),
                 "corner": v3(*lo), "operation": "cut", "targets": [name],
                 "name": tf("jaws.cut", &[("name", &name), ("n", &(i + 1).to_string())])}),
            ));
        }
        Cut::Cyl {
            base,
            axis,
            radius,
            height,
        } => {
            out.push((
                "solid.cylinder".into(),
                json!({"radius": r(*radius), "height": r(*height), "base": v3(*base),
                 "axis": v3(*axis), "operation": "cut", "targets": [name],
                 "name": tf("jaws.relief", &[("name", &name), ("n", &(i + 1).to_string())])}),
            ));
        }
        Cut::Wedge { apex, axis, half } => wedge(out, *apex, *axis, *half, name, sizes),
    }
}

/// The V groove: two boxes, each a slab on one side plane of the groove, turned onto the plane and
/// moved to the apex, intersected into the wedge, then cut out of the jaw.
fn wedge(out: &mut Script, apex: V, axis: V, half: f64, name: &str, sizes: &Sizes) {
    // The boxes must cover the whole jaw blank around the apex: no corner of the blank lies more
    // than half the jaw wide, the jaw thick and the jaw high from the apex line.
    let reach = sizes.jaw_w / 2.0 + sizes.jaw_t + sizes.jaw_h;
    let side = 2.0 * (reach + 5.0);
    let turn = 90.0 - half.to_degrees();
    for (i, angle) in [turn, -turn].into_iter().enumerate() {
        let body = tf(
            "jaws.wedge",
            &[("name", &name), ("n", &(i + 1).to_string())],
        );
        out.push((
            "solid.box".into(),
            json!({"length": r(side), "width": r(side), "height": r(side),
             "corner": [-side / 2.0, 0.0, -side / 2.0], "body_name": body,
             "name": tf("jaws.box", &[("body", &body)])}),
        ));
        out.push((
            "solid.move".into(),
            json!({"bodies": [body], "axis": v3(axis), "angle": r(angle),
             "origin": [0.0, 0.0, 0.0], "translate": v3(apex),
             "name": tf("jaws.turn", &[("body", &body)])}),
        ));
    }
    out.push((
        "solid.combine".into(),
        json!({"target": tf("jaws.wedge", &[("name", &name), ("n", &"1")]),
         "tools": [tf("jaws.wedge", &[("name", &name), ("n", &"2")])],
         "operation": "intersect", "name": tf("jaws.wedge_join", &[("name", &name)])}),
    ));
    out.push((
        "solid.combine".into(),
        json!({"target": name, "tools": [tf("jaws.wedge", &[("name", &name), ("n", &"1")])],
         "operation": "cut", "name": tf("jaws.v_cut", &[("name", &name)])}),
    ));
}

/// The command with every asked body name in its parameters replaced by the name SolidCraft gave
/// the body ([`Names`]); the parameters that name nothing (feature names, numbers) stay as they
/// are.
pub fn named(command: &str, params: &Value, names: &Names) -> (String, Value) {
    fn swap(value: &Value, names: &Names) -> Value {
        match value {
            Value::String(s) => match names.get(s.as_str()) {
                Some(given) => Value::String(given.clone()),
                None => value.clone(),
            },
            Value::Array(items) => Value::Array(items.iter().map(|i| swap(i, names)).collect()),
            other => other.clone(),
        }
    }
    let params = params.as_object().map_or_else(
        || swap(params, names),
        |obj| {
            Value::Object(
                obj.iter()
                    .map(|(k, v)| {
                        // `name` is the feature's own name, not a body's: it stays as asked.
                        let v = if k == "name" {
                            v.clone()
                        } else {
                            swap(v, names)
                        };
                        (k.clone(), v)
                    })
                    .collect(),
            )
        },
    );
    (command.to_string(), params)
}

#[cfg(test)]
#[path = "jaws_script_tests.rs"]
mod tests;
