//! Where a step's places are, in plain words (CamCraftLabs#1386): "4 outside walls, 1 hole of
//! 5 mm", never a face number. The tab All has the faces and the points.
//! Provenance: our own code; the holes are the machinability crate's cylinder groups.

use crate::make_mold::FIT_RULES;
use crate::text::{t, tn};
use machinability::brep::{Brep, Face};
use machinability::cyl;
use machinability::geom::{Mesh, V, add, cross, dot, len, scale, sub, unit};
use plugin_panel::mm;

/// A flat face is a wall when its normal is more than about 45 degrees from the pull (our own
/// word limit; no check uses it).
const ACROSS: f64 = 0.7;
/// How far in front of a face the look for other material starts, mm.
const OFF: f64 = 0.01;

/// What the places are made from: the part, its triangles, the pull and its holes, each as the
/// diameter and the faces.
pub struct Part<'a> {
    brep: &'a Brep,
    mesh: Mesh,
    pull: V,
    holes: Vec<(f64, Vec<usize>)>,
}

impl<'a> Part<'a> {
    pub fn new(brep: &'a Brep, pull: V) -> Part<'a> {
        let holes = cyl::groups(brep)
            .into_iter()
            .filter(|g| g.is_hole())
            .map(|g| (2.0 * g.radius, g.faces))
            .collect();
        Part {
            brep,
            mesh: Mesh::from_brep(brep),
            pull,
            holes,
        }
    }

    /// The place of a rule whose findings mark `faces`.
    pub fn place(&self, rule: &str, faces: &[usize]) -> String {
        if FIT_RULES.contains(&rule) {
            return t("step.place.mold").into();
        }
        if faces.is_empty() {
            return t("step.place.part").into();
        }
        let (mut outside, mut inside, mut flat, mut curved) = (0, 0, 0, 0);
        let mut holes: Vec<usize> = Vec::new();
        for &f in faces {
            if let Some(h) = self.holes.iter().position(|(_, all)| all.contains(&f)) {
                if !holes.contains(&h) {
                    holes.push(h);
                }
                continue;
            }
            match self.brep.faces.get(f) {
                Some(face) if face.kind != "plane" => curved += 1,
                Some(face) if dot(unit(face.normal), self.pull).abs() > ACROSS => flat += 1,
                Some(face) if self.looks_at_material(face) => inside += 1,
                Some(_) => outside += 1,
                None => {}
            }
        }
        let count = |forms, n: usize| (n > 0).then(|| tn(forms, n, &[]));
        let bores: Vec<f64> = holes.iter().map(|h| self.holes[*h].0).collect();
        let hole = (!bores.is_empty()).then(|| {
            let forms = ("step.place.hole.one", "step.place.hole.other");
            tn(forms, bores.len(), &[("d", &range(&bores))])
        });
        let parts = [
            count(
                ("step.place.outside.one", "step.place.outside.other"),
                outside,
            ),
            count(("step.place.inside.one", "step.place.inside.other"), inside),
            count(("step.place.flat.one", "step.place.flat.other"), flat),
            hole,
            count(("step.place.curved.one", "step.place.curved.other"), curved),
        ];
        let words: Vec<String> = parts.into_iter().flatten().collect();
        if words.is_empty() {
            return t("step.place.all").into();
        }
        words.join(", ")
    }

    /// Whether `face` looks at another face of the part, as the inside walls of a box do.
    fn looks_at_material(&self, face: &Face) -> bool {
        let Some(p) = on_face(face) else {
            return false;
        };
        let n = unit(face.normal);
        self.mesh.blocked(add(p, scale(n, OFF)), n)
    }
}

/// A point on `face`: the middle of its largest triangle.
fn on_face(face: &Face) -> Option<V> {
    let corner = |k: usize| face.vertices.get(k).copied();
    let all = face.triangles.iter().filter_map(|t| {
        let (a, b, c) = (corner(t[0])?, corner(t[1])?, corner(t[2])?);
        let size = len(cross(sub(b, a), sub(c, a)));
        Some((size, scale(add(add(a, b), c), 1.0 / 3.0)))
    });
    all.max_by(|x, y| x.0.total_cmp(&y.0)).map(|(_, p)| p)
}

/// `3` or `3-8`.
pub(super) fn range(all: &[f64]) -> String {
    let low = mm(all.iter().copied().fold(f64::INFINITY, f64::min));
    let high = mm(all.iter().copied().fold(0.0, f64::max));
    if low == high {
        low
    } else {
        format!("{low}-{high}")
    }
}
