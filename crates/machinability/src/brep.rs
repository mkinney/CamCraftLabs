//! The B-rep facts that the STEP reader container writes (tools/step-reader).
//! Provenance: our own JSON form; the reader is OpenCascade run as a separate program.

use crate::geom::{V, add, dot, len, scale, sub, unit};
use crate::text::tr;
use serde::{Deserialize, Serialize};

/// Normals within about 0.8 degrees count as the same direction, as the old axis check.
const STOCK_ALIGN: f64 = 0.9999;
/// A side of the stock block along the part's own frame: the normal within about 0.08 degrees
/// of the part's own horizontal direction. Tighter than [`STOCK_ALIGN`] on purpose: a wall
/// drafted at the smallest stock angle (0.5 degrees) is a wall the tool's side cuts, not a face
/// of the block, so it must not count as one (CamCraftLabs#1212). A face square to the part's
/// own sides is within a rounding error of 1.0, far above this.
const SIDE_ALIGN: f64 = 0.999999;
/// Positions within this (mm) count as the same, as the old box check.
const STOCK_TOL: f64 = 1e-3;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Face {
    pub id: usize,
    /// `plane`, `cylinder`, `cone`, `sphere`, `torus` or `other`.
    pub kind: String,
    pub area: f64,
    pub normal: V,
    pub origin: Option<V>,
    pub axis: Option<V>,
    /// Cylinders: the radius. Tori: the radius of the tube, which is the radius of the round that
    /// the torus is (CamCraftLabs#1081); None in the output of an older reader.
    pub radius: Option<f64>,
    /// Cylinders: true for the wall of a hole or pocket (the material is outside). Tori with a
    /// radius: true for an inside round (the material is outside the tube).
    pub concave: Option<bool>,
    /// The face's own geometric tolerance from the model, in mm: how far the face may lie off
    /// its ideal surface. 0 when the file carries none (an older reader, a mesh-only source).
    #[serde(default)]
    pub tolerance: f64,
    pub vertices: Vec<V>,
    pub triangles: Vec<[usize; 3]>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Edge {
    pub faces: Vec<usize>,
    pub line: bool,
    pub a: V,
    pub b: V,
    pub mid: V,
    /// The outward surface normals of the two faces (in `faces` order) at `mid`, from the
    /// reader's exact surface, when the file gives the surfaces (CamCraftLabs#1081). None on a
    /// file that has none, or a reader that wrote none.
    #[serde(default)]
    pub normals: Option<[V; 2]>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Brep {
    pub volume: f64,
    pub faces: Vec<Face>,
    pub edges: Vec<Edge>,
}

impl Brep {
    pub fn from_json(text: &str) -> Result<Brep, String> {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(text)
            && let Some(e) = v.get("error").and_then(|e| e.as_str())
        {
            return Err(tr!("reader.error", error = e));
        }
        serde_json::from_str(text).map_err(|e| tr!("data.brep", error = e))
    }

    /// Part size from the mesh vertices (the reader's own box is padded).
    pub fn bbox(&self) -> (V, V) {
        let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
        for v in self.faces.iter().flat_map(|f| f.vertices.iter()) {
            for k in 0..3 {
                lo[k] = lo[k].min(v[k]);
                hi[k] = hi[k].max(v[k]);
            }
        }
        if lo[0] > hi[0] {
            ([0.0; 3], [0.0; 3])
        } else {
            (lo, hi)
        }
    }

    /// A planar face on the boundary of the part's own stock box: a face of the stock block
    /// that the part is cut from. The box follows the part, not the axes of the file: the face's
    /// normal lies along a direction of the part itself (its own horizontal direction, or
    /// vertical) and the plane of the face bounds the part (CamCraftLabs#1212). A part turned
    /// about the vertical axis of its setup gets the same stock faces as the same part lying
    /// straight, so the rating does not depend on how the part is turned in the file.
    pub fn is_stock_face(&self, f: &Face) -> bool {
        let (Some(o), "plane") = (f.origin, f.kind.as_str()) else {
            return false;
        };
        if f.normal[2].abs() > STOCK_ALIGN {
            let (lo, hi) = self.bbox();
            return (o[2] - lo[2]).abs() < STOCK_TOL || (o[2] - hi[2]).abs() < STOCK_TOL;
        }
        match self.frame() {
            Some(frame) => {
                let square = [-frame[1], frame[0], 0.0];
                (dot(f.normal, frame).abs() > SIDE_ALIGN
                    || dot(f.normal, square).abs() > SIDE_ALIGN)
                    && self.bounds(f)
            }
            None => false,
        }
    }

    /// The part's own horizontal direction: the dominant azimuth of the horizontal normals of
    /// its planar faces, folded into the first quadrant (a direction and its square count as
    /// the same, as the faces of a stock box do). None when the part has no flat vertical
    /// face; then no plane face can be a face of the stock either.
    pub fn frame(&self) -> Option<V> {
        const BINS: usize = 90;
        const STEP: f64 = std::f64::consts::PI / 180.0;
        const QUARTER: f64 = std::f64::consts::PI / 2.0;
        let mut bins = [0.0; BINS];
        let mut sides: Vec<(f64, f64)> = Vec::new();
        for f in &self.faces {
            if f.kind != "plane" || f.normal[2].abs() > STOCK_ALIGN {
                continue;
            }
            let phi = f.normal[1].atan2(f.normal[0]).rem_euclid(QUARTER);
            bins[((phi / STEP) as usize).min(BINS - 1)] += f.area;
            sides.push((phi, f.area));
        }
        let peak = bins
            .iter()
            .enumerate()
            .max_by(|(i, a), (j, b)| a.total_cmp(b).then(i.cmp(j).reverse()))?
            .0;
        if bins[peak] <= 0.0 {
            return None;
        }
        // The dominant cluster, refined in shrinking windows so that small faces a few degrees
        // off do not pull the direction away from the part's own sides (CamCraftLabs#1212).
        let mut theta = (peak as f64 + 0.5) * STEP;
        for window in [3.0 * STEP, STEP, STEP / 2.0] {
            let (mut sum, mut weight) = (0.0, 0.0);
            for &(phi, area) in &sides {
                let mut d = phi - theta;
                while d > QUARTER / 2.0 {
                    d -= QUARTER;
                }
                while d < -QUARTER / 2.0 {
                    d += QUARTER;
                }
                if d.abs() <= window {
                    sum += area * d;
                    weight += area;
                }
            }
            if weight > 0.0 {
                theta += sum / weight;
            }
        }
        Some([theta.cos(), theta.sin(), 0.0])
    }

    /// A direction seen in the part's own frame: turned by the part's own horizontal direction,
    /// so that a measurement of it does not depend on how the part is turned in the file
    /// (CamCraftLabs#1212). The direction itself when the part has no flat face of its own.
    pub(crate) fn in_frame(&self, d: V) -> V {
        match self.frame() {
            Some([c, s, _]) => [c * d[0] + s * d[1], c * d[1] - s * d[0], d[2]],
            None => d,
        }
    }

    /// True when every point of the part lies on one side of the plane of `f`, within
    /// `STOCK_TOL`: the plane of the face bounds the part, as a face of the stock box does.
    fn bounds(&self, f: &Face) -> bool {
        let Some(o) = f.origin else {
            return false;
        };
        let t = dot(o, f.normal);
        self.faces
            .iter()
            .flat_map(|g| g.vertices.iter())
            .all(|v| dot(*v, f.normal) <= t + STOCK_TOL)
    }

    /// Extent of a face's vertices along a direction.
    pub fn extent(&self, f: &Face, d: V) -> f64 {
        let (mut a, mut b) = (f64::MAX, f64::MIN);
        for v in &f.vertices {
            let t = dot(*v, d);
            a = a.min(t);
            b = b.max(t);
        }
        if a > b { 0.0 } else { b - a }
    }

    /// A point on the face, for the report.
    pub fn centre(&self, f: &Face) -> V {
        if f.vertices.is_empty() {
            return f.origin.unwrap_or([0.0; 3]);
        }
        let s = f.vertices.iter().fold([0.0; 3], |s, v| add(s, *v));
        scale(s, 1.0 / f.vertices.len() as f64)
    }
}

/// Edge direction as a unit vector.
pub fn edge_dir(e: &Edge) -> V {
    unit(sub(e.b, e.a))
}

pub fn edge_len(e: &Edge) -> f64 {
    len(sub(e.b, e.a))
}
