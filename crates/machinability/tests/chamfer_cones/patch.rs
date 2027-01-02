//! Made-up cones for the tests of CamCraftLabs#1651: bands of cones that are split by seams and touch
//! each other along straight lines, as a B-rep of bare faces.
//! Provenance: our own geometry. On a cone, the straight line through the tip and the normal there
//! give the axis of each other cone that touches it along that line.

use machinability::brep::{Brep, Edge, Face};
use machinability::geom::{V, add, cross, dot, scale, sub, unit};

/// A band of a cone, in `rings` by `sectors` faces.
#[derive(Clone)]
pub struct Cone {
    pub tip: V,
    /// Along the axis, towards the tool.
    pub axis: V,
    /// The radial direction at the angle 0, and the one a quarter turn on.
    pub e: V,
    pub t: V,
    /// Half the included angle, in degrees.
    pub half: f64,
    /// An outside chamfer; else a countersink.
    pub outside: bool,
    /// The radii of the circles that bound the rings, from the smallest.
    pub rings: Vec<f64>,
    /// The angles of the straight seams, in degrees, from 0.
    pub sectors: Vec<f64>,
}

/// How a second cone touches the first along a straight line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Touch {
    /// The case of the review: the half angles make 90 degrees, and so do the axes.
    Square,
    /// The rounds of a tapered pocket: the same angle and direction, and another radius.
    Wider(f64),
    /// An inside round that goes on as an outside one, of the same angle and direction.
    Outside(f64),
}

impl Cone {
    /// A countersink about `axis` with the seam at the angle 0 in the direction `e`.
    pub fn sink(tip: V, axis: V, e: V, half: f64, rings: Vec<f64>, sectors: Vec<f64>) -> Cone {
        let (t, outside) = (cross(axis, e), false);
        Cone {
            tip,
            axis,
            e,
            t,
            half,
            outside,
            rings,
            sectors,
        }
    }

    fn trig(&self) -> (f64, f64) {
        self.half.to_radians().sin_cos()
    }

    fn radial(&self, deg: f64) -> V {
        let (s, c) = deg.to_radians().sin_cos();
        add(scale(self.e, c), scale(self.t, s))
    }

    /// From the tip along the surface.
    fn along(&self, deg: f64) -> V {
        let (s, c) = self.trig();
        let up = if self.outside { -c } else { c };
        add(scale(self.axis, up), scale(self.radial(deg), s))
    }

    pub fn at(&self, r: f64, deg: f64) -> V {
        add(self.tip, scale(self.along(deg), r / self.trig().0))
    }

    /// The outward normal.
    pub fn normal(&self, deg: f64) -> V {
        let (s, c) = self.trig();
        let out = if self.outside { c } else { -c };
        add(scale(self.axis, s), scale(self.radial(deg), out))
    }

    /// A cone that touches this one along its first straight edge (or its last), over the whole of it,
    /// and goes on to the other side.
    pub fn touching(&self, last: bool, how: Touch, sectors: Vec<f64>, rings: usize) -> Cone {
        let deg = if last { self.turn() } else { 0.0 };
        let (g, n) = (self.along(deg), self.normal(deg));
        let ahead = self.radial(deg + if last { 90.0 } else { -90.0 });
        let sin = self.trig().0;
        let [near, far] = [self.rings[0], self.rings[self.rings.len() - 1]].map(|r| r / sin);
        // The distance of the new tip along the line, the direction of the line from that tip, and
        // the new half angle.
        let (place, down, half, outside) = match how {
            Touch::Square => (0.25 * near, g, 90.0 - self.half, true),
            Touch::Wider(more) => (-more / sin, g, self.half, false),
            Touch::Outside(least) => (far + least / sin, scale(g, -1.0), self.half, true),
        };
        let (s, c) = half.to_radians().sin_cos();
        let (up, out) = if outside { (-c, c) } else { (c, -c) };
        let axis = add(scale(down, up), scale(n, s));
        let e = add(scale(down, s), scale(n, out));
        let mut ends = [near, far].map(|l| (l - place).abs() * s);
        ends.sort_by(f64::total_cmp);
        Cone {
            tip: add(self.tip, scale(g, place)),
            axis,
            e,
            t: ahead,
            half,
            outside,
            rings: evenly(ends[0], ends[1], rings),
            sectors,
        }
    }

    pub fn turn(&self) -> f64 {
        self.sectors[self.sectors.len() - 1]
    }

    /// The number of its faces.
    pub fn count(&self) -> usize {
        (self.rings.len() - 1) * (self.sectors.len() - 1)
    }

    /// The ring `i` and the sector `k`, a corner every 3 degrees or less.
    fn face(&self, i: usize, k: usize) -> Face {
        let (r0, r1) = (self.rings[i], self.rings[i + 1]);
        let (from, to) = (self.sectors[k], self.sectors[k + 1]);
        let n = ((to - from) / 3.0).ceil() as usize;
        let deg = |j: usize| from + (to - from) * j as f64 / n as f64;
        let vertices: Vec<V> = (0..=n)
            .flat_map(|j| [self.at(r0, deg(j)), self.at(r1, deg(j))])
            .collect();
        let [a, b, c] = [0, 1, 3].map(|j| vertices[j]);
        let out = dot(cross(sub(b, a), sub(c, a)), self.normal(deg(0))) > 0.0;
        let turned = |[a, b, c]: [usize; 3]| if out { [a, b, c] } else { [a, c, b] };
        let triangles = (0..n).flat_map(|j| {
            let k = 2 * j;
            [[k, k + 1, k + 3], [k, k + 3, k + 2]].map(turned)
        });
        let radii = (r1 * r1 - r0 * r0) / 2.0;
        Face {
            id: 0,
            kind: "cone".into(),
            area: radii * (to - from).to_radians() / self.trig().0,
            normal: self.normal((from + to) / 2.0),
            origin: None,
            axis: None,
            radius: None,
            concave: None,
            tolerance: 0.0,
            triangles: triangles.collect(),
            vertices,
        }
    }

    /// The edge of `faces` along the line at an angle, or along the circle of a radius.
    fn edge(&self, faces: &[usize], (r0, r1): (f64, f64), (from, to): (f64, f64)) -> Edge {
        let middle = (from + to) / 2.0;
        let n = self.normal(middle);
        Edge {
            faces: faces.to_vec(),
            line: from == to,
            a: self.at(r0, from),
            b: self.at(r1, to),
            mid: self.at((r0 + r1) / 2.0, middle),
            normals: Some([n, n]),
        }
    }
}

/// `n` steps from `a` to `b`.
pub fn evenly(a: f64, b: f64, n: usize) -> Vec<f64> {
    (0..=n).map(|i| a + (b - a) * i as f64 / n as f64).collect()
}

/// A part, and the cone that each face is a piece of with its ring there.
pub struct Part {
    pub brep: Brep,
    pub of: Vec<(usize, usize)>,
}

/// The cones as one part. The face that is made at the place `i` gets the number `order[i]`. `touch`
/// are pairs of cones and whether the second touches the first at its last line.
pub fn part(cones: &[Cone], touch: &[(usize, usize, bool)], order: &[usize]) -> Part {
    let mut made: Vec<(Face, (usize, usize))> = Vec::new();
    let mut edges = Vec::new();
    let mut first = Vec::new();
    for (c, cone) in cones.iter().enumerate() {
        let (rings, sectors) = (cone.rings.len() - 1, cone.sectors.len() - 1);
        let start = made.len();
        first.push(start);
        let id = |i: usize, k: usize| order[start + i * sectors + k];
        for i in 0..rings {
            for k in 0..sectors {
                let mut f = cone.face(i, k);
                f.id = id(i, k);
                made.push((f, (c, i)));
                let across = (cone.sectors[k], cone.sectors[k + 1]);
                let (r0, r1) = (cone.rings[i], cone.rings[i + 1]);
                // The inner circle of each face, and the outer one of the last ring.
                let below = i.checked_sub(1).map(|i| id(i, k));
                let inner: Vec<usize> = below.into_iter().chain([id(i, k)]).collect();
                edges.push(cone.edge(&inner, (r0, r0), across));
                if i + 1 == rings {
                    edges.push(cone.edge(&[id(i, k)], (r1, r1), across));
                }
                let end = (across.1, across.1);
                if k + 1 < sectors {
                    edges.push(cone.edge(&[id(i, k), id(i, k + 1)], (r0, r1), end));
                } else if (cone.turn() - 360.0).abs() < 1e-9 && sectors > 1 {
                    edges.push(cone.edge(&[id(i, k), id(i, 0)], (r0, r1), end));
                }
            }
        }
    }
    for &(a, b, last) in touch {
        edges.extend(shared(cones, &first, order, (a, b, last)));
    }
    made.sort_by_key(|(f, _)| f.id);
    let (faces, of) = made.into_iter().unzip();
    let volume = 1000.0;
    let brep = Brep {
        volume,
        faces,
        edges,
    };
    Part { brep, of }
}

/// The straight edges that the cones `a` and `b` share: one for each two rings that meet there.
fn shared(
    cones: &[Cone],
    first: &[usize],
    order: &[usize],
    (a, b, last): (usize, usize, bool),
) -> Vec<Edge> {
    let (one, two) = (&cones[a], &cones[b]);
    let deg = if last { one.turn() } else { 0.0 };
    let g = unit(one.along(deg));
    let far = |p: V| dot(sub(p, one.tip), g);
    let mut out = Vec::new();
    for i in 0..one.rings.len() - 1 {
        let here = [i, i + 1].map(|k| far(one.at(one.rings[k], deg)));
        let sectors = one.sectors.len() - 1;
        let face = first[a] + i * sectors + if last { sectors - 1 } else { 0 };
        for j in 0..two.rings.len() - 1 {
            let there = [j, j + 1].map(|k| far(two.at(two.rings[k], 0.0)));
            let (lo, hi) = (there[0].min(there[1]), there[0].max(there[1]));
            let (from, to) = (here[0].max(lo), here[1].min(hi));
            if to - from > 1e-6 {
                let other = first[b] + j * (two.sectors.len() - 1);
                let at = |l: f64| add(one.tip, scale(g, l));
                out.push(Edge {
                    faces: vec![order[face], order[other]],
                    line: true,
                    a: at(from),
                    b: at(to),
                    mid: at((from + to) / 2.0),
                    normals: Some([one.normal(deg), two.normal(0.0)]),
                });
            }
        }
    }
    out
}
