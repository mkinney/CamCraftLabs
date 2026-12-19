//! Living hinges marked in the dialog (MOLD-HINGE, CamCraftLabs#626): `hinge` = `pick` with the
//! flat face of each web in `hinge_faces`, one face for each hinge. A pick names a face by its
//! place in a list, which an edit can renumber, so the check keeps a *mark*: where the face is,
//! which way it faces and its area. **Check again** and the fixes find the face by its mark; a
//! mark whose face is gone is refused, so another face is never taken for the hinge.
//! Provenance: our own code; the selection reference and the `model.faces` reply are SolidCraft's
//! documented plugin API and command schema (Apache-2.0), v0.60.2.

use crate::pick::Pick;
use crate::text::{t, tf};
use machinability::brep::Brep;
use machinability::geom::{dot, len, sub, unit};
use machinability_plugin::faces::{ScFace, centroid, parse_model_faces};
use serde_json::{Value, json};

/// The `hinge` value that takes the hinges from `hinge_faces`.
pub const PICK: &str = "pick";
/// The `hinge` value of a part without a living hinge.
pub const NONE: &str = "none";
/// The user-storage key of the marks of the saved settings.
pub const KEY: &str = "hinge_marks";

/// How far the middle of a marked face may move in an edit and still be that face, in mm, and
/// how far its plane may move (a web is about 0.4 mm thick).
const MOVED: f64 = 0.5;
const PLANE_MOVED: f64 = 0.05;
/// A fix that rounds the shoulders makes the web's flat face smaller: its area may change by
/// this factor (our own choice).
const AREA_FACTOR: f64 = 4.0;

const WHICH: &str = "error.hinge_faces.which";

/// The faces `params` marks: `hinge` is `pick`, or a script gave `hinge_faces` without `hinge`.
/// Faces beside `hinge` = `none` are refused, so they are never silently ignored.
pub fn wanted(params: &Value) -> Result<Vec<Pick>, String> {
    let items = params.get("hinge_faces").and_then(Value::as_array);
    let items = items.map(Vec::as_slice).unwrap_or_default();
    match params.get("hinge").filter(|v| !v.is_null()) {
        None if items.is_empty() => return Ok(Vec::new()),
        None => {}
        Some(v) if v == PICK => {}
        Some(v) if v == NONE && items.is_empty() => return Ok(Vec::new()),
        Some(v) if v == NONE => {
            return Err(t("error.hinge_faces.unused").into());
        }
        Some(v) => return Err(tf("error.hinge.unknown", &[("value", v)])),
    }
    if items.is_empty() {
        return Err(t(WHICH).into());
    }
    items
        .iter()
        .map(|i| Pick::read(i).filter(|p| p.face).ok_or(t(WHICH).to_string()))
        .collect()
}

/// The mark of a picked face, from the `model.faces` reply of its body.
pub fn mark(pick: &Pick, reply: &Value) -> Result<Value, String> {
    let face = parse_model_faces(0, reply)
        .into_iter()
        .find(|f| f.index == pick.index)
        .ok_or_else(|| {
            let args: [(&str, &dyn std::fmt::Display); 2] =
                [("body", &pick.body), ("index", &pick.index)];
            tf("error.hinge_faces.no_face", &args)
        })?;
    let normal = face
        .normal
        .filter(|n| face.kind == "plane" && len(*n) > 1e-9)
        .ok_or(t("error.hinge_faces.not_flat"))?;
    Ok(
        json!({"index": face.index, "surface_type": face.kind, "area": face.area,
              "centroid": face.centroid, "plane_normal": normal}),
    )
}

/// The face of `brep` that a mark is on.
fn find(brep: &Brep, mark: &ScFace) -> Option<usize> {
    let n = unit(mark.normal?);
    let areas = mark.area / AREA_FACTOR..=mark.area * AREA_FACTOR;
    brep.faces
        .iter()
        .filter(|f| f.kind == "plane" && len(f.normal) > 1e-9 && areas.contains(&f.area))
        .filter(|f| dot(unit(f.normal), n) > 0.999)
        .map(|f| (f.id, sub(centroid(f), mark.centroid)))
        .filter(|(_, d)| dot(*d, n).abs() <= PLANE_MOVED && len(*d) <= MOVED)
        .min_by(|a, b| len(a.1).total_cmp(&len(b.1)))
        .map(|(id, _)| id)
}

/// `s` with the marked hinges as face ids of `brep`, one hinge for each mark.
pub fn with_marks(
    s: &mold::Settings,
    brep: &Brep,
    marks: &[Value],
) -> Result<mold::Settings, String> {
    let mut out = s.clone();
    for m in marks {
        let id = parse_model_faces(0, &json!({"faces": [m]}))
            .first()
            .and_then(|f| find(brep, f))
            .ok_or(t("error.hinge_faces.gone"))?;
        out.hinges.push(vec![id]);
    }
    Ok(out)
}

/// What was measured on each marked hinge against its limits, as sentences for the summary.
pub fn sentences(c: &mold::Check) -> Vec<String> {
    let mut out = Vec::new();
    for (n, h) in c.hinges.iter().enumerate() {
        out.push(if c.hinges.len() == 1 {
            t("hinge.one").to_string()
        } else {
            tf("hinge.many", &[("n", &(n + 1))])
        });
        for r in &h.readings {
            let mut what = r.what.clone();
            if let Some(first) = what.get_mut(..1) {
                first.make_ascii_uppercase();
            }
            out.push(tf(
                "hinge.reading",
                &[
                    ("what", &what),
                    ("measured", &r.measured),
                    ("limit", &r.limit),
                ],
            ));
        }
    }
    out
}
