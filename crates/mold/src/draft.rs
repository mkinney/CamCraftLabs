//! Draft along the pull (MOLD-DRAFT, MOLD-DRAFT-TEXTURE): the angle of each face against its
//! way out, per face (the median of its samples), against the limit for an outside (cavity)
//! face or an inside (core) face, raised to the material's own least draft where its row gives
//! one (CamCraftLabs#609), plus the texture's share on textured faces. Each finding
//! offers the added draft as a SolidCraft `solid.draft` step (neutral plane: the parting plane).
//! Provenance: our own geometry; the limits are in data/mold/rules.json; the step uses the
//! parameters of SolidCraft's `solid.draft` command (faces as points, angle, neutral, pull).

use crate::catalog::{draft_fix, f2, faces_near, sentences, sure, tr};
use crate::hit::{Hit, HitSpec, face_list, hit};
use crate::material::Material;
use crate::rules::Rules;
use crate::sample::Field;
use crate::settings::{Settings, label, plane_origin};
use crate::topo::{face_point, middle};
use crate::undercut::draft_way;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, add, dot, len, scale, sub, unit};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// Texture depth that the per-depth draft of the rule table is given for, in mm (0.001 in).
const TEXTURE_STEP_MM: f64 = 0.025;
/// At most this many samples of a face decide whether it is an inside face.
const SIDE_PROBES: usize = 25;

/// Draft of a face in degrees: the median over its samples of the angle against the way out.
pub fn face_draft(brep: &Brep, field: &Field, idx: &[usize], pull: V, parting: f64) -> Option<f64> {
    median_draft(field, idx, |i| {
        draft_way(brep, &field.samples[i], pull, parting)
    })
}

/// The way out of each sample as its draft is measured, when no core goes through the parting plane.
pub fn plain_ways(brep: &Brep, field: &Field, pull: V, parting: f64) -> Vec<V> {
    let way = |sm| draft_way(brep, sm, pull, parting);
    field.samples.iter().map(way).collect()
}

/// [`face_draft`] with the way out of each sample by its number.
fn median_draft(field: &Field, idx: &[usize], way: impl Fn(usize) -> V) -> Option<f64> {
    let mut a: Vec<f64> = idx
        .iter()
        .map(|&i| {
            dot(field.samples[i].n, way(i))
                .clamp(-1.0, 1.0)
                .asin()
                .to_degrees()
        })
        .collect();
    if a.is_empty() {
        return None;
    }
    a.sort_by(f64::total_cmp);
    Some(a[a.len() / 2])
}

/// True when the face looks at other material sideways: a core (inside) face.
pub fn is_inside(mesh: &Mesh, field: &Field, idx: &[usize], pull: V) -> bool {
    let step = idx.len().div_ceil(SIDE_PROBES).max(1);
    let (mut inside, mut all) = (0, 0);
    for &i in idx.iter().step_by(step) {
        let sm = &field.samples[i];
        let side = sub(sm.n, scale(pull, dot(sm.n, pull)));
        if len(side) < 1e-6 {
            continue;
        }
        all += 1;
        if mesh.blocked(add(sm.p, scale(sm.n, 1e-3)), unit(side)) {
            inside += 1;
        }
    }
    all > 0 && inside * 2 > all
}

/// The draft in degrees that a face along the pull needs.
#[derive(Debug, Clone, Copy)]
pub struct Needs {
    pub outside: f64,
    pub inside: f64,
    /// Added on a textured face.
    pub texture: f64,
}

impl Needs {
    /// The limits of the rules, raised to the material's own least draft (CamCraftLabs#609:
    /// glass-filled grades at least 1 deg), and the share of the texture.
    pub fn of(rules: &Rules, s: &Settings, mat: &Material) -> Result<Needs, String> {
        let least = least(mat);
        let per_step = rules.limit("MOLD-DRAFT-TEXTURE", "deg_per_0_025_mm")?;
        let outside = rules.limit("MOLD-DRAFT", "outside_deg")?.max(least);
        let inside = rules.limit("MOLD-DRAFT", "inside_deg")?.max(least);
        Ok(Needs {
            outside,
            inside,
            texture: s.texture_draft(outside.max(inside), per_step / TEXTURE_STEP_MM)?,
        })
    }

    /// What a face needs: a core (inside) face or a cavity one, textured or not.
    pub fn face(&self, core: bool, textured: bool) -> f64 {
        let base = if core { self.inside } else { self.outside };
        base + if textured { self.texture } else { 0.0 }
    }
}

/// The least draft of the material's row, 0 when it gives none.
fn least(mat: &Material) -> f64 {
    mat.draft_min.as_ref().and_then(|d| d.value).unwrap_or(0.0)
}

/// The SolidCraft step that drafts `faces` to `angle` degrees about the parting plane.
/// The keys are inserted in sorted order: the step's JSON goes into the fix text, and the
/// text must be the same whether serde_json keeps the file's key order or sorts its keys.
pub fn draft_step(brep: &Brep, faces: &[usize], angle: f64, pull: V, parting: f64) -> Value {
    let points: Vec<V> = faces
        .iter()
        .filter_map(|f| brep.faces.get(*f))
        .map(face_point)
        .map(|p| p.map(round3))
        .collect();
    json!({
        "command": "solid.draft",
        "params": {
            "angle": format!("{} deg", round3(angle)),
            "faces": points,
            "neutral": { "normal": pull.map(round3), "origin": plane_origin(pull, parting).map(round3) },
            "pull": pull.map(round3)
        }
    })
}

fn round3(x: f64) -> f64 {
    let r = (x * 1000.0).round() / 1000.0;
    if r == 0.0 { 0.0 } else { r }
}

/// Per (rule, inside, leaves against the pull): the faces, the smallest draft, and a point on each face.
type Group = (Vec<usize>, f64, Vec<V>);

/// The draft findings and their steps. `ways` is the way out of each sample of `field`, with the
/// parting plane at the height before it ([`plain_ways`], or with the cores of `core_way`).
#[allow(clippy::too_many_arguments)]
pub fn check(
    rules: &Rules,
    brep: &Brep,
    mesh: &Mesh,
    field: &Field,
    held_faces: &[usize],
    s: &Settings,
    (parting, ways): (f64, &[V]),
    mat: &Material,
) -> Result<(Vec<Hit>, Vec<Value>), String> {
    let needs = Needs::of(rules, s, mat)?;
    let least = least(mat);
    let raised = mat
        .draft_min
        .as_ref()
        .map(|d| {
            tr!(
                "draft.material",
                material = mat.name,
                deg = least,
                source = d.cite(rules)
            )
        })
        .unwrap_or_default();
    let per_step = rules.limit("MOLD-DRAFT-TEXTURE", "deg_per_0_025_mm")?;
    let mut groups: BTreeMap<(&str, bool, bool), Group> = BTreeMap::new();
    for f in &brep.faces {
        if held_faces.contains(&f.id) {
            continue;
        }
        let idx = field.of_face(f.id);
        let Some(a) = median_draft(field, &idx, |i| ways[i]) else {
            continue;
        };
        // A face that leaves against the pull narrows that way, so its step pulls that way.
        // One that crosses the parting plane leaves both ways, and keeps the pull.
        let down = idx.iter().all(|i| dot(ways[*i], s.pull) < 0.0);
        let textured = s.textured(f.id);
        let core = is_inside(mesh, field, &idx, s.pull);
        let need = needs.face(core, textured);
        if a >= need - 1e-6 {
            continue;
        }
        let rule = if textured {
            "MOLD-DRAFT-TEXTURE"
        } else {
            "MOLD-DRAFT"
        };
        let g = groups
            .entry((rule, core, down))
            .or_insert((Vec::new(), f64::MAX, Vec::new()));
        g.0.push(f.id);
        g.1 = g.1.min(a);
        g.2.push(brep.centre(f));
    }
    let (mut hits, mut steps) = (Vec::new(), Vec::new());
    for ((rule, core, down), (faces, least, points)) in groups {
        let way = if down { scale(s.pull, -1.0) } else { s.pull };
        let base = needs.face(core, false);
        let need = needs.face(core, rule != "MOLD-DRAFT");
        let step = draft_step(
            brep,
            &faces,
            need,
            way,
            if down { -parting } else { parting },
        );
        let at = middle(&points);
        let why = if rule == "MOLD-DRAFT" {
            let id = if core {
                "draft.core.why"
            } else {
                "draft.cavity.why"
            };
            tr!(id, base = base)
        } else {
            let id = if core {
                "draft.core.texture.why"
            } else {
                "draft.cavity.texture.why"
            };
            tr!(
                id,
                depth = s.texture_depth.unwrap_or(0.0),
                base = base,
                deg = per_step,
                step = TEXTURE_STEP_MM
            )
        };
        let what = if core {
            "draft.core.what"
        } else {
            "draft.cavity.what"
        };
        let need = round3(need);
        hits.push(hit(
            rules,
            HitSpec {
                rule,
                severity: None,
                what: tr!(
                    what,
                    faces = face_list(&faces),
                    deg = f2(least),
                    pull = label(way)
                ),
                detail: faces_near(&faces, at),
                measure: Some((
                    tr!("draft.measure", deg = f2(least)),
                    tr!("draft.limit", deg = need),
                )),
                extra: sentences(&[why, raised.clone()]),
                first_fix: Some(sure(draft_fix(need, &step), tr!("draft.cost"))),
                faces,
                at,
            },
        ));
        steps.push(step);
    }
    Ok((hits, steps))
}
