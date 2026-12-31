//! MACH-FREEFORM-FINISH (CamCraftLabs#335): the cost of 3D finishing. Freeform (B-spline) faces,
//! and cones, cylinders, spheres and tori that no stock tool cuts in one pass, are finished with a
//! ball end mill in many small steps (raster passes on shallow slopes, waterline step-downs on
//! steep ones). The finding gives their area, height, an estimate of the passes, the path and the
//! time, and is graded by that time against one facing pass over the whole part.
//! Provenance: our own rule and geometry on the B-rep mesh. The step between passes is Qu and
//! Stucker (2001) p. 307, equation (6) (data/formulas/formulas.jsonl `scallop-ball-flat`); the
//! scallop from the finish setting, the largest ball and the feeds are in
//! data/machinability/freeform.json with their printed pages.

use crate::access::Access;
use crate::brep::Brep;
use crate::edgegeo;
use crate::geom::{V, cross, dot, len, sub, unit};
use crate::rules::Rules;
use crate::settings::Settings;
use crate::text::tr;
use serde::Deserialize;

pub const RULE: &str = "MACH-FREEFORM-FINISH";
const DATA: &str = include_str!("../../../data/machinability/freeform.json");
/// A facet within this angle of a floor or a wall of its tool direction is cut flat, or by the
/// side of an end mill: no stepped passes (degrees; our own screen against mesh noise).
const FLAT_DEG: f64 = 1.0;
/// Steeper than this from the floor, the passes are waterline step-downs; else raster passes.
const STEEP_DEG: f64 = 45.0;
/// A tool up to this share larger than a catalogue row takes that row's chip load.
const ROW_SLACK: f64 = 1.1;

#[derive(Debug, Clone, Deserialize)]
pub struct Feed {
    /// Material ids of materials.json, or material groups (`N`, `P`, `plastic` ...).
    pub groups: Vec<String>,
    /// The material's word in the findings, in the user's language (`data_texts::FREEFORM`).
    pub material: String,
    /// Surface speed, feet per minute (the low end of the catalogue's range).
    pub sfm: f64,
    pub flutes: f64,
    /// (tool diameter in inches, chip load in inches per tooth), smallest first.
    pub ipt: Vec<(f64, f64)>,
    pub source: String,
}

impl Feed {
    /// Spindle speed (rpm) and feed (mm/min) for a ball of diameter `d_mm`: the chip load of the
    /// largest listed diameter that the tool reaches (within 10 %); none for a smaller tool.
    pub fn rate(&self, d_mm: f64) -> Option<(f64, f64)> {
        let d_in = d_mm / 25.4;
        if d_in.is_nan() || d_in <= 0.0 {
            return None;
        }
        let ipt = self
            .ipt
            .iter()
            .filter(|(dia, _)| *dia <= d_in * ROW_SLACK)
            .map(|(_, c)| *c)
            .next_back()?;
        let rpm = self.sfm * 12.0 / (std::f64::consts::PI * d_in);
        Some((rpm, rpm * self.flutes * ipt * 25.4))
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Table {
    pub rz_per_ra: f64,
    pub rz_source: String,
    pub largest_ball_in: f64,
    pub ball_source: String,
    pub feeds: Vec<Feed>,
}

impl Table {
    /// The feed row of a material: by its id, else by its group.
    pub fn feed(&self, id: &str, group: &str) -> Option<&Feed> {
        let by = |k: &str| self.feeds.iter().find(|f| f.groups.iter().any(|g| g == k));
        by(id).or_else(|| by(group))
    }

    /// The scallop height (mm) of a required finish Ra (µm): Rz, about `rz_per_ra` times Ra.
    pub fn scallop(&self, ra_um: f64) -> f64 {
        self.rz_per_ra * ra_um / 1000.0
    }

    pub fn largest_ball_mm(&self) -> f64 {
        self.largest_ball_in * 25.4 / 2.0
    }
}

pub fn table() -> Result<Table, String> {
    crate::data_texts::parse(&crate::data_texts::FREEFORM, "", DATA)
        .map_err(|e| tr!("data.freeform", error = e))
}

/// The step between two ball passes along the surface for a scallop `h` and a ball radius `r`:
/// `2 sqrt(h (2r - h))` (Qu and Stucker p. 307, equation (6), measured along the face).
pub fn stepover(r: f64, h: f64) -> Option<f64> {
    (r > 0.0 && h > 0.0 && h < r).then(|| 2.0 * (h * (2.0 * r - h)).sqrt())
}

/// The finishing estimate of a set of faces.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Estimate {
    /// Area of the sloped facets, mm².
    pub area: f64,
    /// Height range of those facets along their tool direction, mm.
    pub height: f64,
    /// Passes: raster passes across the shallow facets plus waterline levels on the steep ones.
    pub passes: u64,
    /// Length of cut on the faces, mm (area / step).
    pub path: f64,
}

/// Two unit vectors square to `d` and to each other, along the part's own sides rather than the
/// axes of the file, so the pass count does not depend on how the part is turned in the file
/// (CamCraftLabs#1212). They come back to the file's axes, where the mesh and the rays are.
fn basis(d: V, frame: Option<V>) -> (V, V) {
    let (c, s) = match frame {
        Some([c, s, _]) => (c, s),
        None => (1.0, 0.0),
    };
    // `d` seen in the part's own frame.
    let ds = [c * d[0] + s * d[1], c * d[1] - s * d[0], d[2]];
    let a = if ds[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u = unit(cross(ds, a));
    let v = cross(ds, u);
    let back = |w: V| [c * w[0] - s * w[1], s * w[0] + c * w[1], w[2]];
    (back(u), back(v))
}

#[derive(Default)]
struct Span {
    lo: [f64; 3],
    hi: [f64; 3],
    any: bool,
}

impl Span {
    fn take(&mut self, p: [f64; 3]) {
        if !self.any {
            (self.lo, self.hi, self.any) = (p, p, true);
        }
        for (k, x) in p.into_iter().enumerate() {
            self.lo[k] = self.lo[k].min(x);
            self.hi[k] = self.hi[k].max(x);
        }
    }
    fn size(&self, k: usize) -> f64 {
        if self.any {
            self.hi[k] - self.lo[k]
        } else {
            0.0
        }
    }
}

/// The steps of `size` that cover `span` (a rounding error does not add one).
fn steps(span: f64, size: f64) -> u64 {
    if size > 0.0 {
        (span / size - 1e-9).ceil().max(0.0) as u64
    } else {
        0
    }
}

/// The estimate for faces, each with its tool direction, at a step `step` along the surface.
/// Facets that are floors or walls of their direction are left out.
pub fn estimate(brep: &Brep, faces: &[(usize, V)], step: f64) -> Estimate {
    let flat = FLAT_DEG.to_radians();
    let frame = brep.frame();
    let steep = STEEP_DEG.to_radians();
    let mut e = Estimate::default();
    let mut height = Span::default();
    // per direction: (shallow span, shallow area, area x cos), (steep span, area, area x sin)
    let mut groups: Vec<(V, Span, f64, f64, Span, f64, f64)> = Vec::new();
    for &(id, d) in faces {
        let Some(f) = brep.faces.get(id) else {
            continue;
        };
        let (u, v) = basis(d, frame);
        let gi = match groups.iter().position(|g| dot(g.0, d) > 0.9999) {
            Some(i) => i,
            None => {
                groups.push((d, Span::default(), 0.0, 0.0, Span::default(), 0.0, 0.0));
                groups.len() - 1
            }
        };
        for t in &f.triangles {
            let (Some(a), Some(b), Some(c)) = (
                f.vertices.get(t[0]),
                f.vertices.get(t[1]),
                f.vertices.get(t[2]),
            ) else {
                continue;
            };
            let n = cross(sub(*b, *a), sub(*c, *a));
            let area = len(n) / 2.0;
            if area <= 1e-12 {
                continue;
            }
            let slope = dot(unit(n), d).abs().clamp(0.0, 1.0).acos();
            if slope < flat || slope > std::f64::consts::FRAC_PI_2 - flat {
                continue;
            }
            e.area += area;
            let g = &mut groups[gi];
            for p in [a, b, c] {
                let q = [dot(*p, u), dot(*p, v), dot(*p, d)];
                height.take([0.0, 0.0, q[2]]);
                if slope > steep {
                    g.4.take(q);
                } else {
                    g.1.take(q);
                }
            }
            if slope > steep {
                g.5 += area;
                g.6 += area * slope.sin();
            } else {
                g.2 += area;
                g.3 += area * slope.cos();
            }
        }
    }
    if e.area <= 0.0 || step <= 0.0 {
        return Estimate::default();
    }
    e.height = height.size(2);
    e.path = e.area / step;
    for (_, sh, sh_area, sh_cos, st, st_area, st_sin) in groups {
        if sh_area > 0.0 {
            // raster passes run along the longer side, spaced `step cos(slope)` across the shorter
            let across = sh.size(0).min(sh.size(1));
            e.passes += steps(across, step * sh_cos / sh_area) + 1;
        }
        if st_area > 0.0 {
            // waterline levels, a step-down of `step sin(slope)` apart
            e.passes += steps(st.size(2), step * st_sin / st_area) + 1;
        }
    }
    e
}

/// The tool direction of a face: the setup direction that reaches most of it, else any direction
/// that reaches half of it, else the first direction.
pub fn direction(acc: &Access, set: &[usize], s: &Settings, face: usize) -> V {
    let best = |ks: &mut dyn Iterator<Item = usize>| {
        ks.map(|k| (k, acc.face_reach(face, k)))
            .filter(|(_, r)| *r > 0.0)
            .max_by(|a, b| a.1.total_cmp(&b.1))
    };
    let k = best(&mut set.iter().copied())
        .filter(|(_, r)| *r >= 0.5)
        .or_else(|| best(&mut (0..s.directions.len())))
        .map(|(k, _)| k)
        .unwrap_or(0);
    s.directions.get(k).copied().unwrap_or([0.0, 0.0, 1.0])
}

/// Facet normals of a face all keep one angle to `d` (a cone round that direction).
fn round_about(brep: &Brep, face: usize, d: V) -> bool {
    let Some(f) = brep.faces.get(face) else {
        return false;
    };
    let m: Vec<f64> = f
        .triangles
        .iter()
        .filter_map(|t| {
            let (a, b, c) = (
                f.vertices.get(t[0])?,
                f.vertices.get(t[1])?,
                f.vertices.get(t[2])?,
            );
            let n = cross(sub(*b, *a), sub(*c, *a));
            (len(n) > 1e-12).then(|| dot(unit(n), d))
        })
        .collect();
    let lo = m.iter().copied().fold(f64::MAX, f64::min);
    let hi = m.iter().copied().fold(f64::MIN, f64::max);
    !m.is_empty() && hi - lo < 0.04
}

/// The faces finished in 3D. Left out: planes (a sloped plane is MACH-ODD-ANGLE's, a chamfer
/// MACH-EDGE-CHAMFER's); cylinders and cones round a tool direction (the side of an end mill, a
/// chamfer or countersink tool); convex rounds (MACH-EDGE-ROUND's); and concave fillets no larger
/// than the largest stock ball, which that ball cuts in one pass along the edge.
pub fn faces(brep: &Brep, s: &Settings, largest_ball: f64) -> Vec<usize> {
    let rounds: Vec<usize> = edgegeo::rounds(brep).iter().map(|r| r.face).collect();
    let along = |a: V| s.directions.iter().any(|d| dot(unit(a), *d).abs() > 0.9999);
    let fillet = |r: f64| r < 0.0 && -r <= largest_ball + 1e-6;
    brep.faces
        .iter()
        .filter(|f| !rounds.contains(&f.id))
        .filter(|f| match f.kind.as_str() {
            "plane" => false,
            "cylinder" => {
                let axial = f.axis.is_some_and(along);
                let small_fillet =
                    f.concave == Some(true) && f.radius.is_some_and(|r| r <= largest_ball + 1e-6);
                !axial && !small_fillet
            }
            "cone" => !s.directions.iter().any(|d| round_about(brep, f.id, *d)),
            "sphere" | "torus" => !edgegeo::radius(brep, f).0.is_some_and(fillet),
            _ => true,
        })
        .map(|f| f.id)
        .collect()
}

/// The plan area of the part square to `d`, mm²: the part's own footprint, however it is
/// turned in the file (CamCraftLabs#1212).
fn plan_area(brep: &Brep, d: V, frame: Option<V>) -> f64 {
    let (u, v) = basis(d, frame);
    let mut span = Span::default();
    for p in brep.faces.iter().flat_map(|f| f.vertices.iter()) {
        span.take([dot(*p, u), dot(*p, v), 0.0]);
    }
    span.size(0) * span.size(1)
}

/// Whole points off for a ratio of finishing time to one facing pass: half the costly weight
/// for each facing pass of time, at most the rule cap. Whole points, so that two readers whose
/// meshes differ a little give the same score.
pub fn points(rules: &Rules, ratio: f64) -> f64 {
    let w = &rules.weights;
    (w.costly * ratio / 2.0)
        .min(w.costly * w.repeat_cap)
        .round()
}

#[path = "freeform_text.rs"]
mod text;
pub use text::{check, odd_angle_note};

#[cfg(test)]
#[path = "freeform_tests.rs"]
mod tests;
