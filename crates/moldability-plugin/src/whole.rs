//! A part whose mesh SolidCraft gives in another order than its faces (an imported solid can be
//! such a one), for the check of a silicone mold (CamCraftLabs#961): direct.rs cannot say which
//! triangles are whose, and the trapped air, the amounts and the thinnest wall need only the one
//! closed mesh. So each such body is read as one face without a surface. No finding names a face
//! then, and what needs the faces themselves (the stretch at a level face) is not measured.
//! Provenance: our own code.

use crate::direct::{self, Listed, v3};
use crate::text::t;
use machinability::brep::{Brep, Face};
use machinability::geom::{V, cross, dot, len, sub};
use serde_json::Value;
use std::collections::BTreeMap;

/// The corners and triangles of a `model.mesh` reply.
fn mesh_of(reply: &Value) -> Option<(Vec<V>, Vec<[usize; 3]>)> {
    let corners: Vec<V> = reply["positions"]
        .as_array()?
        .iter()
        .map(v3)
        .collect::<Option<_>>()?;
    let index = |v: &Value| {
        usize::try_from(v.as_u64()?)
            .ok()
            .filter(|i| *i < corners.len())
    };
    let triangles = reply["triangles"]
        .as_array()?
        .iter()
        .map(|t| Some([index(&t[0])?, index(&t[1])?, index(&t[2])?]))
        .collect::<Option<_>>()?;
    Some((corners, triangles))
}

/// True when every side of the mesh is the side of two triangles, once each way: one closed skin.
fn closed(triangles: &[[usize; 3]]) -> bool {
    let mut sides: BTreeMap<(usize, usize), i32> = BTreeMap::new();
    for t in triangles {
        for (p, q) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            if p == q {
                return false;
            }
            *sides.entry((p.min(q), p.max(q))).or_default() += if p < q { 1 } else { -1 };
        }
    }
    !triangles.is_empty() && sides.values().all(|n| *n == 0)
}

/// One body as one face. None: the mesh is not closed, or not where the body's edges are.
fn one(id: usize, body: &Listed) -> Option<(Face, f64)> {
    let (vertices, triangles) = mesh_of(&body.mesh)?;
    let reach = vertices.iter().map(|c| len(*c)).fold(1.0, f64::max);
    let edges = body.edges["edges"].as_array()?;
    if !closed(&triangles) || !crate::in_place::in_place(edges, &vertices, 0.05 + 5e-6 * reach) {
        return None;
    }
    let (mut six, mut area) = (0.0, 0.0);
    for t in &triangles {
        let [a, b, c] = t.map(|i| vertices[i]);
        six += dot(a, cross(b, c));
        area += len(cross(sub(b, a), sub(c, a))) / 2.0;
    }
    let face = Face {
        id,
        kind: "other".into(),
        area,
        normal: [0.0, 0.0, 1.0],
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        tolerance: 0.0,
        vertices,
        triangles,
    };
    Some((face, six))
}

/// The bodies, each as one face: for bodies that [`direct::brep`] does not take.
pub fn brep(bodies: &[(Listed, f64)]) -> Result<Brep, String> {
    let mut b = Brep {
        volume: 0.0,
        faces: Vec::new(),
        edges: Vec::new(),
    };
    let mut six = 0.0;
    for (id, (body, _)) in bodies.iter().enumerate() {
        let (face, own) = one(id, body)
            .filter(|(_, own)| *own > 0.0)
            .ok_or(t("error.direct.unfit"))?;
        six += own;
        b.faces.push(face);
    }
    b.volume = six / 6.0;
    Ok(b)
}

/// Triangles that meet at a side flatter than this belong to one patch: the cosine of 25 degrees.
const SMOOTH: f64 = 0.906;

/// The triangles in patches that are smooth within themselves, for a piece of a built mold: the
/// check of the mold asks of each face whether it lies on the master, and one face for the whole
/// piece never does. A patch ends at each sharp side, as a face does.
fn patches(vertices: &[V], triangles: &[[usize; 3]]) -> Vec<Vec<usize>> {
    let normal = |t: &[usize; 3]| {
        let [a, b, c] = t.map(|i| vertices[i]);
        let n = cross(sub(b, a), sub(c, a));
        let l = len(n);
        if l > 0.0 {
            [n[0] / l, n[1] / l, n[2] / l]
        } else {
            n
        }
    };
    let normals: Vec<V> = triangles.iter().map(normal).collect();
    let mut sides: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
    for (i, t) in triangles.iter().enumerate() {
        for (p, q) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            sides.entry((p.min(q), p.max(q))).or_default().push(i);
        }
    }
    let mut patch = vec![usize::MAX; triangles.len()];
    let mut out: Vec<Vec<usize>> = Vec::new();
    for start in 0..triangles.len() {
        if patch[start] != usize::MAX {
            continue;
        }
        let (id, mut open, mut own) = (out.len(), vec![start], Vec::new());
        patch[start] = id;
        while let Some(i) = open.pop() {
            own.push(i);
            let t = triangles[i];
            for (p, q) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                for &j in sides.get(&(p.min(q), p.max(q))).into_iter().flatten() {
                    if patch[j] == usize::MAX && dot(normals[i], normals[j]) >= SMOOTH {
                        patch[j] = id;
                        open.push(j);
                    }
                }
            }
        }
        own.sort_unstable();
        out.push(own);
    }
    out
}

/// One piece of a built mold as its smooth patches, each a face without a surface. The same
/// refusals as [`brep`].
pub fn in_patches(body: &Listed) -> Result<Brep, String> {
    let (whole, six) = one(0, body)
        .filter(|(_, six)| *six > 0.0)
        .ok_or(t("error.direct.unfit"))?;
    let mut b = Brep {
        volume: six / 6.0,
        faces: Vec::new(),
        edges: Vec::new(),
    };
    for own in patches(&whole.vertices, &whole.triangles) {
        let (mut local, mut vertices, mut triangles) = (BTreeMap::new(), Vec::new(), Vec::new());
        let (mut area, mut normal) = (0.0, [0.0; 3]);
        for i in own {
            let t = whole.triangles[i];
            let [a, b, c] = t.map(|k| whole.vertices[k]);
            let n = cross(sub(b, a), sub(c, a));
            area += len(n) / 2.0;
            normal = [normal[0] + n[0], normal[1] + n[1], normal[2] + n[2]];
            triangles.push(t.map(|k| {
                *local.entry(k).or_insert_with(|| {
                    vertices.push(whole.vertices[k]);
                    vertices.len() - 1
                })
            }));
        }
        let l = len(normal).max(f64::MIN_POSITIVE);
        b.faces.push(Face {
            id: b.faces.len(),
            area,
            normal: [normal[0] / l, normal[1] / l, normal[2] / l],
            vertices,
            triangles,
            ..whole.clone()
        });
    }
    Ok(b)
}

/// The bodies as direct.rs reads them, or else each as one face; true for the second.
pub fn or_whole(bodies: &[(Listed, f64)]) -> Result<(Brep, bool), String> {
    match direct::brep(bodies) {
        Ok(b) => Ok((b, false)),
        Err(first) => brep(bodies).map(|b| (b, true)).map_err(|_| first),
    }
}

/// Says in `checked` that the part was read as one face: a line of the reply, and a sentence that
/// keeps the part from "Ready to make", because its stretch is not measured (steps/open.rs).
pub fn tell(checked: &mut crate::Checked) {
    let line = t("silicone.whole").to_string();
    checked.reply["whole_mesh"] = Value::Bool(true);
    if let Some(lines) = checked.reply["silicone"]["lines"].as_array_mut() {
        lines.insert(lines.len().min(1), Value::String(line.clone()));
    }
    // The one face is no face of the design: a finding names none.
    for f in checked.reply["findings"]
        .as_array_mut()
        .into_iter()
        .flatten()
    {
        f["faces"] = Value::Array(Vec::new());
    }
    // The line says that the stretch is not measured. The two sentences of steps/open.rs for that
    // speak of the faces of the design, which were not read.
    let n = checked.reply["silicone"]["stretch_held"].as_u64();
    let held = crate::steps::open::held(n.unwrap_or(0) as usize);
    let open = &mut checked.panel.steps.open;
    open.retain(|x| *x != held && x != t("step.open.stretch_unmeasured"));
    open.push(line);
}
