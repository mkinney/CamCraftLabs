//! The shape of a simple SolidCraft command script (`tools/solidcraft-parts/plugin-examples/`,
//! CamCraftLabs#1643), written as STEP with our own writer (`stepgen`), so that a computer without
//! SolidCraft can rate the examples. It knows only what those scripts use: a plate with rounded
//! corners or a stack of discs, and round or rounded-rectangle cuts along one axis. Anything else
//! is an error, never a guess. It stands in for SolidCraft's own STEP file and does not replace it.
//! Provenance: our own code on our own writer.

use crate::stepgen::{P, Step};
use serde_json::Value;

type Res<T> = Result<T, String>;

/// An outline in the plane across the axis.
#[derive(Clone, Copy, Debug)]
enum Outline {
    /// Two opposite corners and the corner radius (0: sharp).
    Rect([f64; 2], [f64; 2], f64),
    /// Middle and radius.
    Circle([f64; 2], f64),
}

impl Outline {
    fn middle(&self) -> [f64; 2] {
        match self {
            Outline::Rect(a, b, _) => [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0],
            Outline::Circle(c, _) => *c,
        }
    }
    fn holds(&self, p: [f64; 2]) -> bool {
        match self {
            Outline::Rect(a, b, _) => (0..2).all(|i| a[i] < p[i] && p[i] < b[i]),
            Outline::Circle(c, r) => (p[0] - c[0]).hypot(p[1] - c[1]) < *r,
        }
    }
}

/// An upright wall ring from `low` to `high`; `outer`: the material is inside it.
struct Tube {
    outline: Outline,
    low: f64,
    high: f64,
    outer: bool,
}

/// A flat face across the axis: its outer ring and the rings of its holes, each a tube and
/// whether its high end lies here.
struct Flat {
    z: f64,
    up: bool,
    outer: (usize, bool),
    holes: Vec<(usize, bool)>,
}

#[derive(Default)]
pub struct Shape {
    tubes: Vec<Tube>,
    flats: Vec<Flat>,
    /// The axis is Y, the plane is SolidCraft's XZ (its second coordinate is -Z).
    along_y: bool,
}

fn num(v: &Value, key: &str) -> Res<f64> {
    let x = v.get(key).ok_or(format!("no {key} in {v}"))?;
    let text = x.as_str().and_then(|s| s.parse().ok());
    x.as_f64().or(text).ok_or(format!("{key} is no number"))
}

fn nums<const N: usize>(v: &Value) -> Res<[f64; N]> {
    let a = v.as_array().ok_or(format!("{v} is no list"))?;
    let a: Vec<f64> = a.iter().filter_map(Value::as_f64).collect();
    a.try_into().map_err(|_| format!("{v}: not {N} numbers"))
}

impl Shape {
    /// The shape of a script: `{"commands": [{"command", "params"}]}`.
    pub fn from_script(text: &str) -> Res<Shape> {
        let script: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let mut shape = Shape::default();
        let (mut offset, mut drawn) = (0.0, None);
        for c in script["commands"].as_array().ok_or("no commands")? {
            let (name, p) = (c["command"].as_str().unwrap_or_default(), &c["params"]);
            match name {
                "solid.box" => {
                    let [x, y, z] = nums(&p["corner"])?;
                    let far = [x + num(p, "length")?, y + num(p, "width")?];
                    let o = Outline::Rect([x, y], far, 0.0);
                    shape.body(o, z, z + num(p, "height")?, p, false)?;
                }
                "solid.cylinder" => {
                    let [x, y, z] = nums(&p["base"])?;
                    let o = Outline::Circle([x, y], num(p, "diameter")? / 2.0);
                    shape.body(o, z, z + num(p, "height")?, p, false)?;
                }
                "sketch.create" => offset = num(p, "offset")?,
                "sketch.rectangle.rounded" => {
                    let (a, b) = (nums(&p["p0"])?, nums(&p["p1"])?);
                    drawn = Some(Outline::Rect(a, b, num(p, "radius")?));
                }
                "sketch.circle.center" => {
                    let r = num(p, "diameter")? / 2.0;
                    drawn = Some(Outline::Circle(nums(&p["center"])?, r));
                }
                "sketch.slot.overall" => {
                    let ([x0, y0], [x1, y1]) = (nums(&p["p0"])?, nums(&p["p1"])?);
                    let r = num(p, "width")? / 2.0;
                    if y0 != y1 || x0 >= x1 {
                        return Err("a slot must run along +X".into());
                    }
                    drawn = Some(Outline::Rect([x0, y0 - r], [x1, y1 + r], r));
                }
                // The colour does not change the shape.
                "sketch.finish" | "appearance.assign" => {}
                "solid.extrude" => {
                    let far = match p["direction"].as_str() {
                        Some("positive") => offset + num(p, "distance")?,
                        Some("negative") => offset - num(p, "distance")?,
                        d => return Err(format!("extrude direction {d:?}")),
                    };
                    let o = drawn.take().ok_or("extrude without a sketch")?;
                    let side = on_xz(&script)?;
                    shape.body(o, offset.min(far), offset.max(far), p, side)?;
                }
                "solid.fillet" => {
                    for e in p["edges"].as_array().ok_or("no edges")? {
                        shape.round(nums(e)?, num(p, "radius")?)?;
                    }
                }
                other => return Err(format!("{other}: not known here")),
            }
        }
        Ok(shape)
    }

    fn body(&mut self, o: Outline, low: f64, high: f64, p: &Value, along_y: bool) -> Res<()> {
        if !self.tubes.is_empty() && along_y != self.along_y {
            return Err("two axes in one part".into());
        }
        self.along_y = along_y;
        match p["operation"].as_str() {
            None if self.tubes.is_empty() => {
                self.add(o, low, high, true);
                self.flat(low, false, (0, false));
                self.flat(high, true, (0, true));
                Ok(())
            }
            Some("join") => self.stack(o, low, high),
            Some("cut") => self.cut(o, low, high),
            op => Err(format!("operation {op:?}")),
        }
    }

    fn add(&mut self, outline: Outline, low: f64, high: f64, outer: bool) -> usize {
        self.tubes.push(Tube {
            outline,
            low,
            high,
            outer,
        });
        self.tubes.len() - 1
    }

    fn flat(&mut self, z: f64, up: bool, outer: (usize, bool)) {
        let holes = Vec::new();
        self.flats.push(Flat {
            z,
            up,
            outer,
            holes,
        });
    }

    /// A smaller body that stands on the top face.
    fn stack(&mut self, o: Outline, low: f64, high: f64) -> Res<()> {
        let top = self.host(o.middle(), true).ok_or("nothing to stand on")?;
        if self.flats[top].z != low {
            return Err("a joined body must stand on the top face".into());
        }
        let t = self.add(o, low, high, true);
        self.flats[top].holes.push((t, false));
        self.flat(high, true, (t, true));
        Ok(())
    }

    /// The outermost face towards the top (or the bottom) at a point of the plane.
    fn host(&self, at: [f64; 2], up: bool) -> Option<usize> {
        let open = |f: &Flat| {
            self.tubes[f.outer.0].outline.holds(at)
                && !f.holes.iter().any(|h| self.tubes[h.0].outline.holds(at))
        };
        let found =
            (0..self.flats.len()).filter(|&i| self.flats[i].up == up && open(&self.flats[i]));
        found.max_by(|&a, &b| {
            let d = self.flats[a].z.total_cmp(&self.flats[b].z);
            if up { d } else { d.reverse() }
        })
    }

    fn cut(&mut self, o: Outline, low: f64, high: f64) -> Res<()> {
        let (top, bottom) = (self.host(o.middle(), true), self.host(o.middle(), false));
        let (top, bottom) = (top.ok_or("a cut in air")?, bottom.ok_or("a cut in air")?);
        let (zt, zb) = (self.flats[top].z, self.flats[bottom].z);
        let (from_top, from_bottom) = (high > zt && low < zt, low < zb && high > zb);
        if !from_top && !from_bottom {
            return Err("a cut that opens nowhere".into());
        }
        let (z0, z1) = (
            if from_bottom { zb } else { low },
            if from_top { zt } else { high },
        );
        let t = self.add(o, z0, z1, false);
        if from_top {
            self.flats[top].holes.push((t, true));
        } else {
            self.flat(z1, false, (t, true));
        }
        if from_bottom {
            self.flats[bottom].holes.push((t, false));
        } else {
            self.flat(z0, true, (t, false));
        }
        Ok(())
    }

    /// Rounds the sharp upright corner through a point.
    fn round(&mut self, at: P, radius: f64) -> Res<()> {
        for t in &mut self.tubes {
            if let Outline::Rect(a, b, r) = &mut t.outline {
                let corner = (at[0] == a[0] || at[0] == b[0]) && (at[1] == a[1] || at[1] == b[1]);
                if corner && t.low < at[2] && at[2] < t.high {
                    *r = radius; // the scripts round all four corners alike
                    return Ok(());
                }
            }
        }
        Err(format!("no upright corner at {at:?}"))
    }

    fn world(&self, p: [f64; 2], z: f64) -> P {
        if self.along_y {
            [p[0], z, -p[1]]
        } else {
            [p[0], p[1], z]
        }
    }

    /// The STEP file.
    pub fn step(&self) -> String {
        let mut s = Step::new();
        let up = self.world([0.0; 2], 1.0);
        let x = self.world([1.0, 0.0], 0.0);
        let mut faces = Vec::new();
        // The low and the high ring of each tube, counter-clockwise seen from the top.
        let mut rings: Vec<[Vec<usize>; 2]> = Vec::new();
        for t in &self.tubes {
            let corners = corners(&t.outline);
            let n = corners.len();
            let v = [t.low, t.high].map(|z| {
                let at = corners.iter().map(|c| s.vertex(self.world(c.0, z)));
                at.collect::<Vec<_>>()
            });
            let ring = [0, 1].map(|k| {
                let z = [t.low, t.high][k];
                let edge = |i: usize| match corners[i].1 {
                    None => s.line(v[k][i], v[k][(i + 1) % n]),
                    Some((c, r)) => s.arc(v[k][i], v[k][(i + 1) % n], self.world(c, z), up, x, r),
                };
                (0..n).map(edge).collect::<Vec<_>>()
            });
            let rise: Vec<usize> = (0..n).map(|i| s.line(v[0][i], v[1][i])).collect();
            for i in 0..n {
                let j = (i + 1) % n;
                // Counter-clockwise seen from outside the outline; the other way for a hole.
                let mut lp = [
                    (ring[0][i], true),
                    (rise[j], true),
                    (ring[1][i], false),
                    (rise[i], false),
                ];
                if !t.outer {
                    lp.reverse();
                    lp.iter_mut().for_each(|e| e.1 = !e.1);
                }
                let (p, q) = (corners[i].0, corners[j].0);
                faces.push(match corners[i].1 {
                    Some((c, r)) => {
                        let wall = s.cylinder(self.world(c, t.low), up, x, r);
                        s.face(wall, t.outer, &lp)
                    }
                    None => {
                        let l = (q[0] - p[0]).hypot(q[1] - p[1]) * if t.outer { 1.0 } else { -1.0 };
                        let normal = self.world([(q[1] - p[1]) / l, (p[0] - q[0]) / l], 0.0);
                        let wall = s.plane(self.world(p, t.low), normal, up);
                        s.face(wall, true, &lp)
                    }
                });
            }
            rings.push(ring);
        }
        for f in &self.flats {
            let ring = |(t, high): (usize, bool), ccw: bool| -> Vec<(usize, bool)> {
                let mut e: Vec<_> = rings[t][usize::from(high)]
                    .iter()
                    .map(|&e| (e, ccw))
                    .collect();
                if !ccw {
                    e.reverse();
                }
                e
            };
            let mut loops = vec![ring(f.outer, f.up)];
            loops.extend(f.holes.iter().map(|&h| ring(h, !f.up)));
            let loops: Vec<&[(usize, bool)]> = loops.iter().map(Vec::as_slice).collect();
            let normal = if f.up { up } else { up.map(|c| -c) };
            let plane = s.plane(self.world([0.0; 2], f.z), normal, x);
            faces.push(s.face_with_holes(plane, true, &loops));
        }
        s.text(&faces)
    }
}

/// The scripts draw all their sketches on one plane: is it XZ?
fn on_xz(script: &Value) -> Res<bool> {
    let all = script["commands"].as_array().ok_or("no commands")?;
    let mut planes = all.iter().filter_map(|c| c["params"]["plane"].as_str());
    let first = planes.next().ok_or("no sketch plane")?;
    match (first, planes.all(|p| p == first)) {
        ("XY", true) => Ok(false),
        ("XZ", true) => Ok(true),
        _ => Err("sketches on other planes".into()),
    }
}

/// The corner points counter-clockwise; with each the arc (middle, radius) to the next, or none
/// for a straight side.
type Corner = ([f64; 2], Option<([f64; 2], f64)>);
fn corners(o: &Outline) -> Vec<Corner> {
    let (a, b, r) = match *o {
        Outline::Circle(c, r) => return vec![([c[0] + r, c[1]], Some((c, r)))],
        Outline::Rect(a, b, r) => (a, b, r),
    };
    if r == 0.0 {
        let p = [a, [b[0], a[1]], b, [a[0], b[1]]];
        return p.into_iter().map(|p| (p, None)).collect();
    }
    let (x0, x1, y0, y1) = (a[0] + r, b[0] - r, a[1] + r, b[1] - r);
    let mut out: Vec<Corner> = Vec::new();
    // Each round corner: where it starts, its middle; the straight side after it starts at its end.
    for (start, mid, end) in [
        ([b[0], y1], [x1, y1], [x1, b[1]]),
        ([x0, b[1]], [x0, y1], [a[0], y1]),
        ([a[0], y0], [x0, y0], [x0, a[1]]),
        ([x1, a[1]], [x1, y0], [b[0], y0]),
    ] {
        out.push((start, Some((mid, r))));
        out.push((end, None));
    }
    // A side of no length (a slot's round end) is left out.
    let n = out.len();
    let same = |i: usize| {
        let (p, q) = (out[i].0, out[(i + 1) % n].0);
        (p[0] - q[0]).hypot(p[1] - q[1]) < 1e-9
    };
    let keep: Vec<bool> = (0..n).map(|i| out[i].1.is_some() || !same(i)).collect();
    let mut k = keep.iter();
    out.retain(|_| *k.next().unwrap_or(&true));
    out
}
