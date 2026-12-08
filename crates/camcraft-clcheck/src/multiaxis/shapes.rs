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
use crate::error::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CutterKind {
    BallNose,
    /// CamCraft's tool entity calls a flat end mill `end_mill`.
    #[serde(alias = "end_mill")]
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
    pub fn new(t: &ToolSpec) -> Result<Assembly, Error> {
        let pos = |v: f64| v.is_finite() && v > 0.0;
        if !(pos(t.diameter) && pos(t.flute_len) && pos(t.shank_d) && pos(t.shank_len)) {
            return Err(Error::Shape(
                "tool: diameter, flute_len, shank_d and shank_len must be positive".into(),
            ));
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
                    probes: vec![p(0.0), p(r), p(l / 2.0)],
                });
            }
            CutterKind::FlatEnd => {
                parts.push(z("flutes", true, 0.0, l, r, vec![p(0.0), p(l / 2.0)]));
            }
            CutterKind::BullNose => {
                let c = t.corner_r;
                if !(c.is_finite() && c > 0.0 && c < r + 1e-9 && c < l) {
                    return Err(Error::Shape(
                        "tool: a bull-nose needs 0 < corner_r <= diameter / 2".into(),
                    ));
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
                return Err(Error::Shape(
                    "tool: holder_len needs a positive holder_d".into(),
                ));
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

    /// Adds the machine spindle body: a cylinder of the machine's
    /// `spindle_d` by `spindle_len`, coaxial with the tool, standing on the
    /// end of the tool assembly (the stick-out of the tool in the spindle is
    /// not stated in the project, so the body is taken to start where the
    /// tool ends). It is not a cutting piece: it is checked like the holder.
    pub fn with_spindle(mut self, diameter: f64, len: f64) -> Result<Assembly, Error> {
        if !(diameter.is_finite() && diameter > 0.0 && len.is_finite() && len > 0.0) {
            return Err(Error::Shape(
                "spindle: diameter and length must be positive".into(),
            ));
        }
        let z0 = self.reach;
        self.parts.push(Component {
            name: "spindle",
            cutting: false,
            shape: SharedShape::new(Cylinder::new((len / 2.0) as f32, (diameter / 2.0) as f32)),
            local: Pose::from_parts(
                Vector::new(0.0, 0.0, (z0 + len / 2.0) as f32),
                Rotation::from_rotation_x(FRAC_PI_2),
            ),
            probes: Vec::new(),
        });
        Ok(self)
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
    pub fn cuboid(min: [f64; 3], max: [f64; 3]) -> Result<Obstacle, Error> {
        if (0..3).any(|k| max[k].partial_cmp(&min[k]) != Some(std::cmp::Ordering::Greater)) {
            return Err(Error::Shape(
                "box: max must be above min on every axis".into(),
            ));
        }
        let h = |k: usize| ((max[k] - min[k]) / 2.0) as f32;
        let c = |k: usize| ((max[k] + min[k]) / 2.0) as f32;
        let b = SharedShape::new(Cuboid::new(Vector::new(h(0), h(1), h(2))));
        let at = Pose::from_translation(Vector::new(c(0), c(1), c(2)));
        Ok(Obstacle::Solid(b, at))
    }

    /// A cylinder about a line parallel to X: `centre` is the centre of the
    /// solid on that line, the solid runs `height` long across it.
    pub fn cylinder_x(centre: [f64; 3], radius: f64, height: f64) -> Result<Obstacle, Error> {
        if !(radius > 0.0 && height > 0.0) {
            return Err(Error::Shape(
                "cylinder: radius and height must be positive".into(),
            ));
        }
        let c = Cylinder::new((height / 2.0) as f32, radius as f32);
        let at = Pose::from_parts(
            Vector::new(centre[0] as f32, centre[1] as f32, centre[2] as f32),
            Rotation::from_rotation_arc(Vector::Z, Vector::X),
        );
        Ok(Obstacle::Solid(SharedShape::new(c), at))
    }

    /// A cylinder about a vertical line: `base` is the centre of the bottom face.
    pub fn cylinder_z(base: [f64; 3], radius: f64, height: f64) -> Result<Obstacle, Error> {
        if !(radius > 0.0 && height > 0.0) {
            return Err(Error::Shape(
                "cylinder: radius and height must be positive".into(),
            ));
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
    pub fn from_obj(text: &str) -> Result<Obstacle, Error> {
        let (mut v, mut tri) = (Vec::<Vector>::new(), Vec::<[u32; 3]>::new());
        for (i, line) in text.lines().enumerate() {
            let err = |m: &str| Error::Shape(format!("obj line {}: {m}", i + 1));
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
        let mesh = TriMesh::with_flags(v, tri, TriMeshFlags::ORIENTED)
            .map_err(|e| Error::Shape(format!("obj: {e}")))?;
        Ok(Obstacle::Mesh(Box::new(mesh)))
    }

    /// The bounds of the vertices of an OBJ text: `(min, max)`, mm.
    pub fn obj_bounds(text: &str) -> Result<([f64; 3], [f64; 3]), Error> {
        let mut min = [f64::INFINITY; 3];
        let mut max = [f64::NEG_INFINITY; 3];
        let mut n = 0;
        for (i, line) in text.lines().enumerate() {
            let mut it = line.split_whitespace();
            if it.next() != Some("v") {
                continue;
            }
            let c: Vec<f64> = it.take(3).map(|s| s.parse().unwrap_or(f64::NAN)).collect();
            if c.len() != 3 || c.iter().any(|x| !x.is_finite()) {
                return Err(Error::Shape(format!("obj line {}: bad vertex", i + 1)));
            }
            for k in 0..3 {
                min[k] = min[k].min(c[k]);
                max[k] = max[k].max(c[k]);
            }
            n += 1;
        }
        if n == 0 {
            return Err(Error::Shape("obj: no vertices".into()));
        }
        Ok((min, max))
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
    pub fn gap(&self, tool: &Pose, o: &Obstacle, within: f64) -> Result<Option<f64>, Error> {
        let at = *tool * self.local;
        let c = query::contact(
            &o.place(),
            o.shape(),
            &at,
            self.shape.as_ref(),
            within as f32,
        )
        .map_err(|e| Error::Check(format!("contact: {e}")))?;
        Ok(c.map(|c| f64::from(c.dist)))
    }

    /// A lower bound of how deep this piece is inside the solid mesh `o`: for
    /// the probe points on its axis that are inside, the distance to the
    /// surface, the largest of them. The radius is not added: a tip that only
    /// touches a floor across the axis must read about zero, not the radius.
    /// The surface contact alone stops growing once the axis crosses the
    /// surface and reads nothing for a tool wholly inside the part; this
    /// keeps growing with the depth.
    pub fn sunk(&self, tool: &Pose, o: &Obstacle) -> f64 {
        let Obstacle::Mesh(m) = o else { return 0.0 };
        let mut depth = 0.0f64;
        for p in &self.probes {
            let w = *tool * *p;
            let pr = m.project_point(&Pose::identity(), w, true);
            if pr.is_inside {
                depth = depth.max(f64::from((pr.point - w).length()));
            }
        }
        depth
    }
}

#[cfg(test)]
#[path = "shapes_tests.rs"]
pub(crate) mod tests;
