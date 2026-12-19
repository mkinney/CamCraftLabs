//! Which SolidCraft face (`model.faces`: body, index and name) each face of the analysis is.
//! The analysis reads the STEP file that SolidCraft exports, and a STEP file keeps no face names,
//! so the faces are matched by their geometry: the kind of surface, the area and the centroid.
//! Provenance: our own matching; the `model.faces` reply is SolidCraft's documented command
//! (its `docs/plugins.md` and the command's schema).

use crate::text::{t, tf};
use machinability::brep::{Brep, Face};
use machinability::geom::{V, add, cross, dot, len, scale, sub};
use serde_json::Value;

/// A face as `model.faces` gives it, with the body it belongs to.
#[derive(Debug, Clone, PartialEq)]
pub struct ScFace {
    /// Index of the body in the list of bodies of the design.
    pub body: usize,
    /// The face's index in `model.faces` of that body (what `select.set` takes).
    pub index: usize,
    pub name: Option<String>,
    pub kind: String,
    pub area: f64,
    pub centroid: V,
    pub normal: Option<V>,
    pub radius: Option<f64>,
}

fn v3(v: &Value) -> Option<V> {
    let a = v.as_array()?;
    if a.len() != 3 {
        return None;
    }
    Some([a[0].as_f64()?, a[1].as_f64()?, a[2].as_f64()?])
}

/// Reads one `model.faces` reply. Faces without an index, area or centroid are left out.
pub fn parse_model_faces(body: usize, reply: &Value) -> Vec<ScFace> {
    let Some(faces) = reply.get("faces").and_then(Value::as_array) else {
        return Vec::new();
    };
    faces
        .iter()
        .filter_map(|f| {
            Some(ScFace {
                body,
                index: usize::try_from(f.get("index")?.as_u64()?).ok()?,
                name: f.get("name").and_then(Value::as_str).map(String::from),
                kind: f.get("surface_type")?.as_str()?.to_string(),
                area: f.get("area")?.as_f64()?,
                centroid: v3(f.get("centroid")?)?,
                normal: f.get("plane_normal").and_then(v3),
                radius: f
                    .get("cylinder")
                    .and_then(|c| c.get("radius"))
                    .and_then(Value::as_f64),
            })
        })
        .collect()
}

/// The area centroid of a face of the analysis, from its mesh.
pub fn centroid(f: &Face) -> V {
    let (mut sum, mut total) = ([0.0; 3], 0.0);
    for t in &f.triangles {
        let (Some(a), Some(b), Some(c)) = (
            f.vertices.get(t[0]),
            f.vertices.get(t[1]),
            f.vertices.get(t[2]),
        ) else {
            continue;
        };
        let w = len(cross(sub(*b, *a), sub(*c, *a))) / 2.0;
        sum = add(sum, scale(add(add(*a, *b), *c), w / 3.0));
        total += w;
    }
    if total > 0.0 {
        scale(sum, 1.0 / total)
    } else {
        f.origin.unwrap_or([0.0; 3])
    }
}

/// SolidCraft's surface kinds that a face of each kind of the reader can be.
fn kinds_agree(ours: &str, theirs: &str) -> bool {
    match ours {
        "plane" | "cylinder" | "cone" | "sphere" | "torus" => ours == theirs,
        _ => !matches!(theirs, "plane" | "cylinder" | "cone" | "sphere" | "torus"),
    }
}

/// How far apart two faces are, or none when they cannot be the same face: the distance of the
/// centroids in mm, when the kind agrees, the areas agree to 2 % (and 0.01 mm²), a plane's normal
/// agrees and a cylinder's radius agrees.
fn cost(ours: &Face, c: V, sc: &ScFace, size: f64) -> Option<f64> {
    if !kinds_agree(&ours.kind, &sc.kind) {
        return None;
    }
    if (ours.area - sc.area).abs() > 0.02 * ours.area.max(sc.area) + 0.01 {
        return None;
    }
    if ours.kind == "plane"
        && let Some(n) = sc.normal
        && dot(n, ours.normal) < 0.999
    {
        return None;
    }
    if let (Some(a), Some(b)) = (ours.radius, sc.radius)
        && (a - b).abs() > 1e-3 * a.max(1.0)
    {
        return None;
    }
    let d = len(sub(c, sc.centroid));
    // A centroid further than a tenth of the part size is another face.
    (d <= 0.1 * size + 0.01).then_some(d)
}

/// For each face of the analysis (`brep.faces`, in order), the SolidCraft face it is (an index
/// into `sc`), or none. One to one: the closest pairs are taken first.
pub fn match_faces(brep: &Brep, sc: &[ScFace]) -> Vec<Option<usize>> {
    let (lo, hi) = brep.bbox();
    let size = len(sub(hi, lo)).max(1.0);
    let mut pairs: Vec<(f64, usize, usize)> = Vec::new();
    for (i, f) in brep.faces.iter().enumerate() {
        let c = centroid(f);
        for (j, s) in sc.iter().enumerate() {
            if let Some(d) = cost(f, c, s, size) {
                pairs.push((d, i, j));
            }
        }
    }
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    let mut ours: Vec<Option<usize>> = vec![None; brep.faces.len()];
    let mut taken = vec![false; sc.len()];
    for (_, i, j) in pairs {
        if ours[i].is_none() && !taken[j] {
            ours[i] = Some(j);
            taken[j] = true;
        }
    }
    ours
}

/// The name a row shows for a face: SolidCraft's name, else `<body> face <index>`; a face with
/// no SolidCraft match is `face <n>` of the exported STEP.
pub fn label(sc: &[ScFace], bodies: &[String], matched: Option<usize>, ours: usize) -> String {
    match matched.and_then(|j| sc.get(j)) {
        Some(f) => {
            let body = bodies
                .get(f.body)
                .map(String::as_str)
                .unwrap_or(t("face.body"));
            match &f.name {
                Some(n) if bodies.len() > 1 => format!("{body} {n}"),
                Some(n) => n.clone(),
                None => tf("face.of_body", &[("body", &body), ("n", &f.index)]),
            }
        }
        None => tf("face.numbered", &[("n", &ours)]),
    }
}
