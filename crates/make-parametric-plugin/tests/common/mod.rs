//! A synthetic design as SolidCraft 0.67.0 answers for it: a plate sketched 100 x 60, extruded
//! 10, four D6.6 holes 10 deep, two fillets of R3, a pocket cut 4 deep, a box 20 x 20 x 5 named
//! Block, and inputs that are already expressions or read-only. The replies have the fields of
//! SolidCraft's schemas (crates/engine/src/schema); values are mm and degrees.

use serde_json::{Value, json};

#[allow(dead_code)]
pub fn doc() -> Value {
    json!({"name": "plate", "units": "mm", "timeline": [
        {"id": 1, "name": "Sketch1", "type": "Sketch"},
        {"id": 2, "name": "Extrude1", "type": "ExtrudeFeature"},
        {"id": 3, "name": "Hole1", "type": "HoleFeature"},
        {"id": 4, "name": "Hole2", "type": "HoleFeature"},
        {"id": 5, "name": "Hole3", "type": "HoleFeature"},
        {"id": 6, "name": "Hole4", "type": "HoleFeature"},
        {"id": 7, "name": "Fillet1", "type": "FilletFeature"},
        {"id": 8, "name": "Fillet2", "type": "FilletFeature"},
        {"id": 9, "name": "Sketch2", "type": "Sketch"},
        {"id": 10, "name": "Pocket", "type": "ExtrudeFeature"},
        {"id": 11, "name": "Block", "type": "BoxFeature"},
        {"id": 12, "name": "Chamfer1", "type": "ChamferFeature"}
    ]})
}

#[allow(dead_code)]
pub fn details() -> Vec<Value> {
    vec![
        json!({"id": 1, "name": "Sketch1", "constraints": [
            {"id": "k1", "name": "Horizontal"},
            {"id": "k5", "name": "LinearDimension", "type": "distance_x", "param": "d1", "expression": "100"},
            {"id": "k6", "name": "LinearDimension", "type": "distance_y", "param": "d2", "expression": "60"}
        ]}),
        json!({"id": 2, "name": "Extrude1", "type": "extrude", "definition": {"operation": "new_body"}, "inputs": []}),
        json!({"id": 9, "name": "Sketch2", "constraints": [
            {"id": "k1", "name": "LinearDimension", "type": "distance_x", "param": "d20", "expression": "30"},
            {"id": "k2", "name": "LinearDimension", "type": "distance_y", "param": "d21", "expression": "wall * 2"},
            {"id": "k3", "name": "LinearDimension", "driven": true, "driven_param": "span"}
        ]}),
        json!({"id": 10, "name": "Pocket", "type": "extrude", "definition": {"operation": "cut"}, "inputs": []}),
    ]
}

fn row(name: &str, expression: &str, unit: &str, value: f64, source: &str) -> Value {
    json!({"name": name, "expression": expression, "unit": unit, "value": value,
           "display_value": value, "error": null, "comment": "", "source": source,
           "favorite": false, "uses": [], "used_by": []})
}

fn feature(name: &str, expression: &str, value: f64, owner: &str, input: &str) -> Value {
    let mut r = row(name, expression, "mm", value, "feature");
    r["feature"] = json!(owner);
    r["input"] = json!(input);
    r
}

#[allow(dead_code)]
pub fn list() -> Value {
    let mut driven = row("span", "(driven)", "mm", 50.0, "driven");
    driven["read_only"] = json!(true);
    driven["feature"] = json!("Sketch2");
    let mut angle = feature("d40", "45 deg", 45.0, "Chamfer1", "Angle");
    angle["unit"] = json!("deg");
    json!({"count": 22, "cycles": [], "parameters": [
        row("wall", "2", "mm", 2.0, "user"),
        row("d1", "100", "mm", 100.0, "sketch"),
        row("d2", "60 mm", "mm", 60.0, "sketch"),
        row("d20", "30", "mm", 30.0, "sketch"),
        row("d21", "wall * 2", "mm", 4.0, "sketch"),
        driven,
        feature("d3", "10", 10.0, "Extrude1", "Distance"),
        feature("d4", "6.6", 6.6, "Hole1", "Diameter"),
        feature("d5", "10", 10.0, "Hole1", "Depth"),
        feature("d6", "6.6", 6.6, "Hole2", "Diameter"),
        feature("d7", "10", 10.0, "Hole2", "Depth"),
        feature("d8", "6.6 mm", 6.6, "Hole3", "Diameter"),
        feature("d9", "10", 10.0, "Hole3", "Depth"),
        feature("d10", "6.6", 6.6, "Hole4", "Diameter"),
        feature("d11", "10", 10.0, "Hole4", "Depth"),
        feature("d12", "3", 3.0, "Fillet1", "Radius"),
        feature("d13", "3", 3.0, "Fillet2", "Radius"),
        feature("d30", "4", 4.0, "Pocket", "Distance"),
        feature("d31", "20", 20.0, "Block", "Length"),
        feature("d32", "20", 20.0, "Block", "Width"),
        feature("d33", "5", 5.0, "Block", "Height"),
        feature("d34", "wall", 2.0, "Chamfer1", "Distance"),
        angle
    ]})
}
