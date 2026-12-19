//! MOLD-RIB-TIP (CamCraftLabs#643): a rib is cut as a blind slot in the steel, so it has draft,
//! and draft makes it thinner away from its base. The thin edge of each rib of `ribs::find` is
//! compared with the material's least wall, and the rib's height with 3 x its base thickness.
//! Provenance: our own geometry; the height ratio and its sources (LANXESS p. 23, Malloy p. 226)
//! are in data/mold/rules.json, the least wall in data/mold/materials.json.

use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::material::Material;
use crate::ribs::Rib;
use crate::rules::Rules;
use crate::sample::Field;
use findings::Severity;
use machinability::brep::{Brep, Face};
use machinability::geom::{Mesh, V, add, cross, dot, scale, sub, unit};
use std::collections::BTreeSet;

/// A rounded or stepped top is measured this far (mm) below its highest point (the distance is
/// our own choice).
const BELOW_TOP_MM: f64 = 0.5;
/// Two faces are opposite when their normals are within about 25 degrees of opposite.
const OPPOSED: f64 = -0.9;
/// The ways up to a rib's top pass this far (mm) to each side of a corner over the rib, so that
/// one of them is inside a step that ends there, wherever across the rib the step stands.
const BESIDE_MM: f64 = 0.01;

/// The measures of one rib, in mm and degrees.
#[derive(Debug, Clone, PartialEq)]
pub struct Tip {
    /// The face that the rib stands on.
    pub base_face: usize,
    /// The thickness at the base, as if there were no root fillet.
    pub base: f64,
    /// The least thickness of the rib's outer half.
    pub tip: f64,
    /// From the base face to the highest point.
    pub height: f64,
    /// The mean draft of the two sides.
    pub draft_deg: f64,
    /// The faces of its top under which a section was measured.
    pub reached: BTreeSet<usize>,
}

/// A thickness across the rib, at a height above its base face.
#[derive(Debug, Clone, Copy)]
struct Section {
    height: f64,
    thickness: f64,
}

/// The height of a rib's top at one place, and the section below it with the face of the top.
type Top = (f64, Option<(Section, usize)>);

/// The face the rib stands on: of the faces that both sides meet, one with no other of them
/// opposite (a rib between two walls does not stand on either), nearest to square to the pull.
fn base_face<'a>(brep: &'a Brep, r: &Rib, pull: V) -> Option<&'a Face> {
    let all: Vec<&Face> = r.bases.iter().filter_map(|b| brep.faces.get(*b)).collect();
    let along = |f: &Face| dot(f.normal, pull).abs();
    all.iter()
        .copied()
        .filter(|f| !all.iter().any(|g| dot(f.normal, g.normal) < OPPOSED))
        .max_by(|f, g| along(f).total_cmp(&along(g)))
}

/// True when an edge joins the two faces.
fn meet(brep: &Brep, f: usize, g: usize) -> bool {
    brep.edges
        .iter()
        .any(|e| e.faces.contains(&f) && e.faces.contains(&g))
}

/// True when face `f` is the flat top of rib `r`: it meets both sides, and is no base of it.
fn is_top(brep: &Brep, f: usize, r: &Rib) -> bool {
    !r.bases.contains(&f) && r.sides.iter().all(|s| meet(brep, *s, f))
}

/// True when the measure `t` of the rib under step `step` took a section of that step.
fn took_in(brep: &Brep, t: &Tip, step: &Rib) -> bool {
    t.reached
        .iter()
        .any(|f| !step.bases.contains(f) && step.sides.iter().any(|s| meet(brep, *s, *f)))
}

/// One side of a rib, the plane of the other side, and the base that the rib stands on.
struct Side<'a> {
    face: &'a Face,
    other: &'a Face,
    /// From the other side to this one, square to the middle plane.
    across: V,
    /// A point of the base face and its normal.
    foot: V,
    up: V,
}

impl Side<'_> {
    fn height(&self, p: V) -> f64 {
        dot(sub(p, self.foot), self.up)
    }

    /// The thickness at point `p` of this side: the way across the rib to the other plane.
    fn thickness(&self, p: V) -> f64 {
        self.other.vertices.first().map_or(f64::NAN, |q| {
            dot(sub(p, *q), self.other.normal) / dot(self.across, self.other.normal)
        })
    }

    fn corners(&self) -> impl Iterator<Item = Section> + '_ {
        self.face.vertices.iter().map(|v| Section {
            height: self.height(*v),
            thickness: self.thickness(*v),
        })
    }

    /// The thickness where the side comes down to the base face: the most along the rib.
    fn base(&self) -> f64 {
        let n = self.face.normal;
        let rise = unit(sub(self.up, scale(n, dot(self.up, n))));
        self.face
            .vertices
            .iter()
            .map(|v| sub(*v, scale(rise, self.height(*v) / dot(rise, self.up))))
            .map(|p| self.thickness(p))
            .fold(f64::MIN, f64::max)
    }

    /// Where the corners of the part that lie over the rib are, across it: in order, each once.
    fn places(&self, brep: &Brep) -> Vec<f64> {
        let along = cross(self.up, self.across);
        let (lo, hi) = self
            .face
            .vertices
            .iter()
            .map(|v| dot(*v, along))
            .fold((f64::MAX, f64::MIN), |(l, h), x| (l.min(x), h.max(x)));
        let mut out: Vec<f64> = brep
            .faces
            .iter()
            .flat_map(|f| &f.vertices)
            .filter(|v| self.height(**v) > 1e-6 && (lo..=hi).contains(&dot(**v, along)))
            .map(|v| dot(*v, self.across))
            .collect();
        out.sort_by(f64::total_cmp);
        out.dedup_by(|x, y| (*x - *y).abs() < 1e-3);
        out
    }

    /// The rib's top over the point `p` of this side, by each way up: its height, and the section
    /// just below it with the face of the top. No section for a flat top that meets both sides:
    /// their corners give it.
    fn tops(&self, brep: &Brep, mesh: &Mesh, places: &[f64], p: V) -> Vec<Top> {
        let t = self.thickness(p);
        let rise = unit(sub(self.up, scale(self.across, dot(self.up, self.across))));
        let at = dot(p, self.across);
        let beside = places
            .iter()
            .flat_map(|x| [at - x - BESIDE_MM, at - x + BESIDE_MM])
            .filter(|depth| *depth > 1e-3 && *depth < t - 1e-3);
        [0.2 * t, 0.5 * t, 0.8 * t]
            .into_iter()
            .chain(beside)
            .filter_map(|depth| {
                let from = sub(p, scale(self.across, depth));
                let (d, k) = mesh.hit(from, rise)?;
                let exit = mesh.tris.get(k)?.face;
                let height = self.height(add(from, scale(rise, d)));
                let flat = meet(brep, self.face.id, exit) && meet(brep, self.other.id, exit);
                if d <= BELOW_TOP_MM || flat {
                    return Some((height, None));
                }
                let c = add(from, scale(rise, d - BELOW_TOP_MM));
                let one = mesh.hit(c, self.across);
                let two = mesh.hit(c, scale(self.across, -1.0));
                let section = one.zip(two).map(|((a, _), (b, _))| Section {
                    height: self.height(c),
                    thickness: a + b,
                });
                Some((height, section.map(|s| (s, exit))))
            })
            .collect()
    }
}

/// Measures one rib; None when it stands between two faces, or has no side to measure.
pub fn measure(brep: &Brep, mesh: &Mesh, field: &Field, r: &Rib, pull: V) -> Option<Tip> {
    let foot_face = base_face(brep, r, pull)?;
    let (foot, up) = (*foot_face.vertices.first()?, foot_face.normal);
    let (a, b) = (brep.faces.get(r.sides[0])?, brep.faces.get(r.sides[1])?);
    let across = unit(sub(a.normal, b.normal));
    let side = |face, other, across| Side {
        face,
        other,
        across,
        foot,
        up,
    };
    let (one, two) = (side(a, b, across), side(b, a, scale(across, -1.0)));
    let base = one.base();
    let places = one.places(brep);
    let tops: Vec<Top> = field
        .of_face(a.id)
        .into_iter()
        .flat_map(|i| one.tops(brep, mesh, &places, field.samples[i].p))
        .collect();
    let mut sections: Vec<Section> = one.corners().chain(two.corners()).collect();
    let height = sections
        .iter()
        .map(|s| s.height)
        .chain(tops.iter().map(|t| t.0))
        .fold(f64::MIN, f64::max);
    sections.extend(tops.iter().filter_map(|t| t.1).map(|(s, _)| s));
    let tip = sections
        .iter()
        .filter(|s| s.height > height / 2.0)
        .map(|s| s.thickness)
        .fold(f64::INFINITY, f64::min);
    let cos = -dot(a.normal, b.normal);
    let ok = [base, tip, height]
        .iter()
        .all(|x| x.is_finite() && *x > 0.0);
    ok.then(|| Tip {
        base_face: foot_face.id,
        base,
        tip,
        height,
        draft_deg: cos.clamp(-1.0, 1.0).acos().to_degrees() / 2.0,
        reached: tops.iter().filter_map(|t| t.1).map(|(_, f)| f).collect(),
    })
}

/// MOLD-RIB-TIP for each rib: costly when its thin edge is under the material's least wall, a
/// note when it is only taller than the ratio of its base. One finding for each rib.
pub fn check(
    rules: &Rules,
    (brep, mesh, field): (&Brep, &Mesh, &Field),
    pull: V,
    (id, mat): (&str, &Material),
) -> Result<Vec<Hit>, String> {
    let ratio = rules.limit("MOLD-RIB-TIP", "height_base_ratio")?;
    let mut out = Vec::new();
    let ribs = crate::ribs::find(brep, field, pull);
    let measured: Vec<(&Rib, Tip)> = ribs
        .iter()
        .filter_map(|r| measure(brep, mesh, field, r, pull).map(|t| (r, t)))
        .collect();
    for (r, t) in &measured {
        // a step on a rib's top that was measured with the rib under it
        if measured
            .iter()
            .any(|(o, under)| is_top(brep, t.base_face, o) && took_in(brep, under, r))
        {
            continue;
        }
        let tall = t.height > ratio * t.base + 1e-6;
        let thin = mat.wall_mm.map(|[lo, _]| lo).filter(|lo| t.tip < lo - 1e-6);
        let faces = r.sides.to_vec();
        let names = face_list(&faces);
        let times = t.height / t.base;
        let (severity, what, measure) = if let Some(lo) = thin {
            (
                Severity::Costly,
                format!("rib {names} thins to {:.2} mm", t.tip),
                (
                    format!("thin edge {:.2} mm", t.tip),
                    format!("at least {lo} mm, the least wall of {id}"),
                ),
            )
        } else if tall {
            (
                Severity::Note,
                format!("rib {names} is {times:.1} x its base thickness high"),
                (
                    format!("height {:.1} mm", t.height),
                    format!("at most {:.1} mm ({ratio} x the base)", ratio * t.base),
                ),
            )
        } else {
            continue;
        };
        let mut extra = format!(
            "The rib is {:.2} mm thick at its base, {:.2} mm at its thin edge and {:.1} mm high, with {:.1} deg of draft per side.",
            t.base, t.tip, t.height, t.draft_deg
        );
        if tall {
            extra.push_str(&format!(
                " It is {times:.1} x its base thickness high (rule of thumb: at most {ratio} x): consider two shorter ribs."
            ));
        }
        if thin.is_some() {
            extra.push_str(
                " No source gives a least tip; taking the material's least wall is our own choice.",
            );
        } else if mat.wall_mm.is_none() {
            extra.push_str(&format!(
                " Its thin edge is not checked: no wall range is known for {id}."
            ));
        }
        out.push(hit(
            rules,
            HitSpec {
                rule: "MOLD-RIB-TIP",
                severity: Some(severity),
                what,
                detail: format!(
                    "rib faces {names} on face F{} near {}",
                    t.base_face,
                    p3(r.at)
                ),
                measure: Some(measure),
                extra,
                first_fix: None,
                faces,
                at: r.at,
            },
        ));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A plane face from the corners of a quad, with its outward normal.
    fn quad(id: usize, normal: V, vertices: Vec<V>) -> Face {
        Face {
            id,
            kind: "plane".into(),
            area: 1.0,
            normal: unit(normal),
            origin: None,
            axis: None,
            radius: None,
            concave: None,
            vertices,
            triangles: vec![[0, 1, 2], [0, 2, 3]],
        }
    }

    /// A rib 30 long, 1.2 mm at its base (z 0) with 1 deg per side, whose sides begin at z 0.5
    /// (above a root fillet) and end at z 9, under a ridge that comes to z 10.
    #[test]
    fn a_root_fillet_and_a_top_that_is_not_flat_are_measured_as_the_docs_say() {
        let slope = 1.0f64.to_radians().tan();
        let y = |z: f64| 0.6 - z * slope;
        let side = |k: f64| {
            vec![
                [-15.0, k * y(0.5), 0.5],
                [15.0, k * y(0.5), 0.5],
                [15.0, k * y(9.0), 9.0],
                [-15.0, k * y(9.0), 9.0],
            ]
        };
        let roof = |k: f64| {
            vec![
                [-15.0, k * y(9.0), 9.0],
                [15.0, k * y(9.0), 9.0],
                [15.0, 0.0, 10.0],
                [-15.0, 0.0, 10.0],
            ]
        };
        let floor = vec![
            [-30.0, -20.0, 0.0],
            [30.0, -20.0, 0.0],
            [30.0, 20.0, 0.0],
            [-30.0, 20.0, 0.0],
        ];
        let brep = Brep {
            volume: 1.0,
            faces: vec![
                quad(0, [0.0, 0.0, 1.0], floor),
                quad(1, [0.0, 1.0, slope], side(1.0)),
                quad(2, [0.0, -1.0, slope], side(-1.0)),
                quad(3, [0.0, 1.0, y(9.0)], roof(1.0)),
                quad(4, [0.0, -1.0, y(9.0)], roof(-1.0)),
            ],
            edges: vec![],
        };
        let mesh = Mesh::from_brep(&brep);
        let field = Field::compute(&mesh, 1.0);
        let rib = Rib {
            sides: [1, 2],
            base: 0,
            bases: vec![0],
            thickness: 1.0,
            height: 8.5,
            length: 30.0,
            at: [0.0, 0.0, 5.0],
            normal: [0.0, 1.0, 0.0],
            along: [1.0, 0.0, 0.0],
        };
        let t = measure(&brep, &mesh, &field, &rib, [0.0, 0.0, 1.0]).expect("measures");
        assert!((t.base - 1.2).abs() < 1e-6, "{t:?}");
        assert!((t.height - 10.0).abs() < 1e-6, "{t:?}");
        // half way up the ridge, 0.5 mm below its top
        assert!((t.tip - y(9.0)).abs() < 1e-6, "{t:?}");
        assert!((t.draft_deg - 1.0).abs() < 1e-6, "{t:?}");
    }
}
