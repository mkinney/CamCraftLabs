//! The turned profile of a part: the meridian polyline (r, z) of a solid of
//! revolution about Z, read from an inline list or from a revolved OBJ mesh.
//! Source: our own design; a meridian is the half section of a solid of
//! revolution (elementary geometry).

use super::tool::P2;

/// An open polyline in the (r, z) half plane. The part is on the side of the
/// axis; the segment along the axis is not part of the surface.
#[derive(Debug, Clone, PartialEq)]
pub struct Profile {
    pub pts: Vec<P2>,
}

impl Profile {
    pub fn new(pts: Vec<P2>) -> Result<Profile, String> {
        if pts.len() < 2 {
            return Err("profile needs at least 2 points".into());
        }
        if let Some(p) = pts
            .iter()
            .find(|p| !p[0].is_finite() || !p[1].is_finite() || p[0] < 0.0)
        {
            return Err(format!(
                "profile point {p:?} must be finite with a radius of 0 or more"
            ));
        }
        Ok(Profile { pts })
    }

    /// The meridian of an OBJ mesh made by revolving it about Z: the
    /// vertices on the half plane y = 0, x >= 0, in file order. Every
    /// vertex must lie on a circle of one of those points; otherwise the
    /// mesh is not a solid of revolution that this reader knows, and it is
    /// refused.
    pub fn from_revolved_obj(text: &str) -> Result<Profile, String> {
        let mut verts: Vec<[f64; 3]> = Vec::new();
        for (i, l) in text.lines().enumerate() {
            let mut w = l.split_whitespace();
            if w.next() != Some("v") {
                continue;
            }
            let v: Vec<f64> = w
                .take(3)
                .map(str::parse)
                .collect::<Result<_, _>>()
                .map_err(|e| format!("obj line {}: {e}", i + 1))?;
            let v: [f64; 3] = v
                .try_into()
                .map_err(|_| format!("obj line {}: a vertex needs 3 numbers", i + 1))?;
            if v.iter().any(|x| !x.is_finite()) {
                return Err(format!("obj line {}: vertex is not finite", i + 1));
            }
            verts.push(v);
        }
        const EPS: f64 = 1e-4;
        let pts: Vec<P2> = verts
            .iter()
            .filter(|v| v[1].abs() < EPS && v[0] > -EPS)
            .map(|v| [v[0].max(0.0), v[2]])
            .collect();
        for v in &verts {
            let r = v[0].hypot(v[1]);
            if !pts
                .iter()
                .any(|p| (p[0] - r).abs() < EPS && (p[1] - v[2]).abs() < EPS)
            {
                return Err(format!(
                    "obj is not a solid of revolution about Z: vertex {v:?} is on no meridian point"
                ));
            }
        }
        Profile::new(pts)
    }

    /// Whether `p` is in the material: inside the polygon that the polyline
    /// makes with the straight line from its last point back to its first
    /// (the axis, for a meridian that starts and ends on it). Even-odd rule.
    pub fn contains(&self, p: P2) -> bool {
        let n = self.pts.len();
        let mut inside = false;
        for i in 0..n {
            let (a, b) = (self.pts[i], self.pts[(i + 1) % n]);
            if (a[1] > p[1]) != (b[1] > p[1]) {
                let r = a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
                if p[0] < r {
                    inside = !inside;
                }
            }
        }
        inside
    }

    /// The length of the polyline, mm.
    pub fn length(&self) -> f64 {
        self.pts
            .windows(2)
            .map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]))
            .sum()
    }

    /// Points on the polyline, at most `pitch` apart, with every vertex.
    pub fn sample(&self, pitch: f64) -> Vec<P2> {
        let mut out = vec![self.pts[0]];
        for w in self.pts.windows(2) {
            let (a, b) = (w[0], w[1]);
            let len = (b[0] - a[0]).hypot(b[1] - a[1]);
            let n = (len / pitch).ceil().max(1.0) as usize;
            for k in 1..=n {
                let t = k as f64 / n as f64;
                out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
            }
        }
        out
    }
}

#[cfg(test)]
#[path = "profile_tests.rs"]
mod tests;
