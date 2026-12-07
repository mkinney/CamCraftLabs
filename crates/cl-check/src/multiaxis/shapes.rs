//! Tool, holder and obstacle shapes for the multi-axis check, on parry3d
//! (Apache-2.0). The tool assembly is built from the fields of CamCraft's
//! tool entity (`kind`, `diameter`, `corner_r`, `flute_len`, `shank_d`,
//! `shank_len`, `holder_d`, `holder_len`); obstacles are the part mesh and
//! simple solids. Source: our own design; the shapes are the textbook ones
//! (cylinder, capsule, box) and OBJ is the public Wavefront text format.

use std::f32::consts::FRAC_PI_2;

use parry3d::math::{Pose, Rotation, Vector};
use parry3d::query::{self, PointQuery};
use parry3d::shape::{Capsule, Cuboid, Cylinder, Shape, SharedShape, TriMesh, TriMeshFlags};
use serde::Deserialize;

use super::kin::Pose as ToolPose;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CutterKind {
    BallNose,
    FlatEnd,
    BullNose,
}

/// A tool and its holder, in mm, as in the project's tool entity.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ToolSpec {
    pub kind: CutterKind,
    pub diameter: f64,
    #[serde(default)]
    pub corner_r: f64,
    pub flute_len: f64,
    pub shank_d: f64,
    pub shank_len: f64,
    #[serde(default)]
    pub holder_d: f64,
    #[serde(default)]
    pub holder_len: f64,
}

/// One convex piece of the assembly, in the tool frame (tip at the origin,
/// the axis +Z towards the spindle).
#[derive(Debug)]
pub struct Component {
    pub name: &'static str,
    /// The cutting flutes (they may touch stock, not the part).
    pub cutting: bool,
    shape: SharedShape,
    local: Pose,
    /// Radius of the piece, mm.
    radius: f64,
    /// Points on the axis that must not be inside the part solid.
    probes: Vec<Vector>,
}

#[derive(Debug)]
pub struct Assembly {
    pub parts: Vec<Component>,
    /// Distance from the tip to the end of the holder, mm.
    pub reach: f64,
}

impl Assembly {
    pub fn new(t: &ToolSpec) -> Result<Assembly, String> {
        let pos = |v: f64| v.is_finite() && v > 0.0;
        if !(pos(t.diameter) && pos(t.flute_len) && pos(t.shank_d) && pos(t.shank_len)) {
            return Err("tool: diameter, flute_len, shank_d and shank_len must be positive".into());
        }
        let r = t.diameter / 2.0;
        let mut parts = Vec::new();
        let z = |name, cutting, z0: f64, z1: f64, radius: f64, probes: Vec<Vector>| {
            let h = (z1 - z0) / 2.0;
            Component {
                name,
                cutting,
                shape: SharedShape::new(Cylinder::new(h as f32, radius as f32)),
                local: Pose::from_parts(
                    Vector::new(0.0, 0.0, ((z0 + z1) / 2.0) as f32),
                    Rotation::from_rotation_x(FRAC_PI_2),
                ),
                radius,
                probes,
            }
        };
        let p = |zz: f64| Vector::new(0.0, 0.0, zz as f32);
        let l = t.flute_len;
        match t.kind {
            CutterKind::BallNose => {
                let top = (l - r).max(r);
                parts.push(Component {
                    name: "flutes",
                    cutting: true,
                    shape: SharedShape::new(Capsule::new(p(r), p(top), r as f32)),
                    local: Pose::identity(),
                    radius: r,
                    probes: vec![p(0.0), p(r), p(l / 2.0)],
                });
            }
            CutterKind::FlatEnd => {
                parts.push(z("flutes", true, 0.0, l, r, vec![p(0.0), p(l / 2.0)]));
            }
            CutterKind::BullNose => {
                let c = t.corner_r;
                if !(c.is_finite() && c > 0.0 && c < r + 1e-9 && c < l) {
                    return Err("tool: a bull-nose needs 0 < corner_r <= diameter / 2".into());
                }
                // The corner is the core below the corner height and the
                // full body above it; the sliver between them is not modelled.
                parts.push(z(
                    "flutes",
                    true,
                    0.0,
                    l,
                    (r - c).max(1e-3),
                    vec![p(0.0), p(l / 2.0)],
                ));
                parts.push(z("flutes", true, c, l, r, vec![p(l / 2.0)]));
            }
        }
        parts.push(z(
            "shank",
            false,
            l,
            l + t.shank_len,
            t.shank_d / 2.0,
            Vec::new(),
        ));
        let mut reach = l + t.shank_len;
        if t.holder_len > 0.0 {
            if !pos(t.holder_d) {
                return Err("tool: holder_len needs a positive holder_d".into());
            }
            parts.push(z(
                "holder",
                false,
                reach,
                reach + t.holder_len,
                t.holder_d / 2.0,
                Vec::new(),
            ));
            reach += t.holder_len;
        }
        Ok(Assembly { parts, reach })
    }
}

/// The tool frame in the part frame: the tip, and +Z turned to the axis.
pub fn world(p: &ToolPose) -> Pose {
    let a = Vector::new(p.axis[0] as f32, p.axis[1] as f32, p.axis[2] as f32);
    Pose::from_parts(
        Vector::new(p.tip[0] as f32, p.tip[1] as f32, p.tip[2] as f32),
        Rotation::from_rotation_arc(Vector::Z, a.normalize()),
    )
}

/// A fixed solid in the part frame.
pub enum Obstacle {
    Mesh(Box<TriMesh>),
    /// A convex solid with its place in the part frame.
    Solid(SharedShape, Pose),
}

impl Obstacle {
    pub fn cuboid(min: [f64; 3], max: [f64; 3]) -> Result<Obstacle, String> {
        if (0..3).any(|k| max[k].partial_cmp(&min[k]) != Some(std::cmp::Ordering::Greater)) {
            return Err("box: max must be above min on every axis".into());
        }
        let h = |k: usize| ((max[k] - min[k]) / 2.0) as f32;
        let c = |k: usize| ((max[k] + min[k]) / 2.0) as f32;
        let b = SharedShape::new(Cuboid::new(Vector::new(h(0), h(1), h(2))));
        let at = Pose::from_translation(Vector::new(c(0), c(1), c(2)));
        Ok(Obstacle::Solid(b, at))
    }

    /// A cylinder about a vertical line: `base` is the centre of the bottom face.
    pub fn cylinder_z(base: [f64; 3], radius: f64, height: f64) -> Result<Obstacle, String> {
        if !(radius > 0.0 && height > 0.0) {
            return Err("cylinder: radius and height must be positive".into());
        }
        let c = Cylinder::new((height / 2.0) as f32, radius as f32);
        let at = Pose::from_parts(
            Vector::new(
                base[0] as f32,
                base[1] as f32,
                (base[2] + height / 2.0) as f32,
            ),
            Rotation::from_rotation_x(FRAC_PI_2),
        );
        Ok(Obstacle::Solid(SharedShape::new(c), at))
    }

    /// A closed triangle mesh from the text of an OBJ file (vertices `v`,
    /// faces `f`, any polygon fanned into triangles; other lines are ignored).
    pub fn from_obj(text: &str) -> Result<Obstacle, String> {
        let (mut v, mut tri) = (Vec::<Vector>::new(), Vec::<[u32; 3]>::new());
        for (i, line) in text.lines().enumerate() {
            let err = |m: &str| format!("obj line {}: {m}", i + 1);
            let mut it = line.split_whitespace();
            match it.next() {
                Some("v") => {
                    let c: Vec<f32> = it.take(3).map(|s| s.parse().unwrap_or(f32::NAN)).collect();
                    if c.len() != 3 || c.iter().any(|x| !x.is_finite()) {
                        return Err(err("bad vertex"));
                    }
                    v.push(Vector::new(c[0], c[1], c[2]));
                }
                Some("f") => {
                    let idx: Vec<u32> = it
                        .map(|s| {
                            let n: i64 = s.split('/').next().unwrap_or("").parse().unwrap_or(0);
                            let k = if n < 0 { v.len() as i64 + n } else { n - 1 };
                            if k >= 0 && (k as usize) < v.len() {
                                k as u32
                            } else {
                                u32::MAX
                            }
                        })
                        .collect();
                    if idx.len() < 3 || idx.contains(&u32::MAX) {
                        return Err(err("bad face"));
                    }
                    for k in 1..idx.len() - 1 {
                        tri.push([idx[0], idx[k], idx[k + 1]]);
                    }
                }
                _ => {}
            }
        }
        let mesh =
            TriMesh::with_flags(v, tri, TriMeshFlags::ORIENTED).map_err(|e| format!("obj: {e}"))?;
        Ok(Obstacle::Mesh(Box::new(mesh)))
    }

    fn shape(&self) -> &dyn Shape {
        match self {
            Obstacle::Mesh(m) => m.as_ref(),
            Obstacle::Solid(s, _) => s.as_ref(),
        }
    }

    fn place(&self) -> Pose {
        match self {
            Obstacle::Mesh(_) => Pose::identity(),
            Obstacle::Solid(_, at) => *at,
        }
    }
}

impl Component {
    /// The signed gap to `o`: positive apart, negative when they overlap
    /// (the overlap depth); none when they are farther apart than `within`.
    pub fn gap(&self, tool: &Pose, o: &Obstacle, within: f64) -> Result<Option<f64>, String> {
        let at = *tool * self.local;
        let c = query::contact(
            &o.place(),
            o.shape(),
            &at,
            self.shape.as_ref(),
            within as f32,
        )
        .map_err(|e| format!("contact: {e}"))?;
        Ok(c.map(|c| f64::from(c.dist)))
    }

    /// How deep the outline of this piece is inside the solid mesh `o`: for
    /// the probe points on its axis that are inside, the distance to the
    /// surface plus the radius, the largest of them. The surface contact
    /// alone stops growing once the axis crosses the surface (it reads the
    /// radius) and reads nothing for a tool wholly inside the part; this
    /// grows steadily with the depth.
    pub fn sunk(&self, tool: &Pose, o: &Obstacle) -> f64 {
        let Obstacle::Mesh(m) = o else { return 0.0 };
        let mut depth = 0.0f64;
        for p in &self.probes {
            let w = *tool * *p;
            let pr = m.project_point(&Pose::identity(), w, true);
            if pr.is_inside {
                depth = depth.max(f64::from((pr.point - w).length()) + self.radius);
            }
        }
        depth
    }
}

#[cfg(test)]
#[path = "shapes_tests.rs"]
mod tests;
