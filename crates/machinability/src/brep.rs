//! The B-rep facts that the STEP reader container writes (tools/step-reader).
//! Provenance: our own JSON form; the reader is OpenCascade run as a separate program.

use crate::geom::{V, add, dot, len, scale, sub, unit};
use crate::text::tr;
use serde::{Deserialize, Serialize};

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

    /// A planar face that lies on the part's bounding box with its normal along an axis:
    /// a face of the stock block that the part is cut from.
    pub fn is_stock_face(&self, f: &Face) -> bool {
        let (lo, hi) = self.bbox();
        let (Some(o), "plane") = (f.origin, f.kind.as_str()) else {
            return false;
        };
        (0..3).any(|k| {
            f.normal[k].abs() > 0.9999
                && ((o[k] - lo[k]).abs() < 1e-3 || (o[k] - hi[k]).abs() < 1e-3)
        })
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
