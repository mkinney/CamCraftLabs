//! The pull axis of a part, for the repeats of MOLD-WALL-UNIFORM about it (CamCraftLabs#967).
//! Provenance: our own geometry (the normals of a turned face meet its axis); no outside source.

use machinability::brep::Brep;
use machinability::geom::{Mesh, V, add, cross, dot, len, scale, sub, unit};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::TAU;

/// A face turns about an axis when its normals pass the axis within this share of its radius (our
/// own choice: the flats of a meshed face do not pass it exactly).
const TURNED_SHARE: f64 = 0.1;
/// How far (mm) the centre of a ring may be from the middle of the surface and still be the same
/// axis, better placed (our own choice: a ring is matched within `copies::COPY_MM`, so its centre
/// lies within a few of those of the middle; CamCraftLabs#1342).
const STEADY_MM: f64 = 1.0;

/// A point on the axis, the pull, and two directions across it.
#[derive(Debug)]
pub(crate) struct Axis {
    at: V,
    pull: V,
    across: (V, V),
    /// False when the axis is the middle of the surface, without a round face to place it.
    turned: bool,
}

/// Sums over the triangles of one face, weighted by area, seen along the pull: of the lines along
/// the normals (`m`, `b`, `bb`), of the normals, of each normal times its place, and of the area.
#[derive(Default)]
struct Turned {
    m: [f64; 3],
    b: [f64; 2],
    bb: f64,
    n: [f64; 2],
    np: f64,
    w: f64,
}

impl Turned {
    /// Adds a triangle of area `w` at `p` with the normal `n`. The normal passes the point c when
    /// a . c = a . p, with a across the normal.
    fn add(&mut self, w: f64, p: [f64; 2], n: [f64; 2]) {
        let a = [-n[1], n[0]];
        let ap = a[0] * p[0] + a[1] * p[1];
        self.m[0] += w * a[0] * a[0];
        self.m[1] += w * a[0] * a[1];
        self.m[2] += w * a[1] * a[1];
        self.b[0] += w * a[0] * ap;
        self.b[1] += w * a[1] * ap;
        self.bb += w * ap * ap;
        self.n[0] += w * n[0];
        self.n[1] += w * n[1];
        self.np += w * (n[0] * p[0] + n[1] * p[1]);
        self.w += w;
    }

    /// The point where the normals meet (least squares) and the radius there, if they do meet.
    fn centre(&self) -> Option<([f64; 2], f64)> {
        let ([xx, xy, yy], [bx, by]) = (self.m, self.b);
        let det = xx * yy - xy * xy;
        // Normals all one way, as on a flat face, meet nowhere.
        if det <= 1e-3 * self.w * self.w {
            return None;
        }
        let c = [(yy * bx - xy * by) / det, (xx * by - xy * bx) / det];
        let off = (self.bb - c[0] * bx - c[1] * by).max(0.0) / self.w;
        let radius = (self.np - c[0] * self.n[0] - c[1] * self.n[1]).abs() / self.w;
        (off.sqrt() <= TURNED_SHARE * radius).then_some((c, radius))
    }
}

impl Axis {
    /// The axis comes from the part, so it moves and turns with it: the axis of the largest face
    /// that turns about the pull and goes round the middle of the surface, or else that middle.
    /// The middle of the part's box is off the axis when a handle sticks out, and it goes
    /// elsewhere when the part turns.
    pub(crate) fn of(mesh: &Mesh, pull: V) -> Axis {
        let e0 = if dot(pull, [1.0, 0.0, 0.0]).abs() < 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let e1 = unit(sub(e0, scale(pull, dot(e0, pull))));
        let e2 = cross(pull, e1);
        let (mut sum, mut area) = ([0.0; 3], 0.0);
        for t in &mesh.tris {
            sum = add(sum, scale(add(add(t.a, t.b), t.c), t.area / 3.0));
            area += t.area;
        }
        let middle = scale(sum, 1.0 / f64::max(area, f64::MIN_POSITIVE));
        let mut faces: BTreeMap<usize, Turned> = BTreeMap::new();
        for t in &mesh.tris {
            let (x, y) = (dot(t.n, e1), dot(t.n, e2));
            let l = x.hypot(y);
            if l > 0.1 {
                let v = sub(scale(add(add(t.a, t.b), t.c), 1.0 / 3.0), middle);
                let face = faces.entry(t.face).or_default();
                face.add(t.area, [dot(v, e1), dot(v, e2)], [x / l, y / l]);
            }
        }
        let (mut at, mut most) = ([0.0; 2], 0.0);
        for f in faces.values() {
            if let Some((c, radius)) = f.centre()
                && c[0].hypot(c[1]) < radius
                && f.w > most * (1.0 + 1e-9)
            {
                (at, most) = (c, f.w);
            }
        }
        Axis {
            at: add(middle, add(scale(e1, at[0]), scale(e2, at[1]))),
            pull,
            across: (e1, e2),
            turned: most > 0.0,
        }
    }

    /// The axis every row of the wall rule serves (CamCraftLabs#1342). The middle of the surface
    /// moves when one arm is low, and the step of another arm then stands on the ramp of this one
    /// turned about it, so `copies::place` reads the copies as differing. The middles of the faces
    /// that repeat about the axis put it where the repeats are: the least-squares centre of the
    /// largest ring, when the ring turns about it within `copies::COPY_MM` and the centre lies
    /// within `STEADY_MM` of the middle. A round face already places the axis, so this leaves it
    /// alone.
    pub(crate) fn steady(self, brep: &Brep, mesh: &Mesh) -> Axis {
        if self.turned {
            return self;
        }
        let middles = crate::copies::middles(brep, mesh);
        let copies = crate::copies::copies(brep, mesh, &self);
        let mut rings: Vec<&Vec<usize>> = Vec::new();
        let mut seen: BTreeSet<BTreeSet<usize>> = BTreeSet::new();
        for ring in copies.iter().flatten() {
            let set: BTreeSet<usize> = ring.iter().copied().collect();
            if seen.insert(set) {
                rings.push(ring);
            }
        }
        rings.sort_by(|a, b| b.len().cmp(&a.len()).then(a[0].cmp(&b[0])));
        for ring in rings {
            let Some((centre, worst)) = self.ring_centre(&middles, ring) else {
                continue;
            };
            if worst <= crate::copies::COPY_MM && len(sub(centre, self.at)) <= STEADY_MM {
                return Axis {
                    at: centre,
                    pull: self.pull,
                    across: self.across,
                    turned: false,
                };
            }
        }
        self
    }

    /// The centre about which the middles of `ring` turn into one another at the even turns of the
    /// ring, and the most a middle is from its turn there. Middles are seen across the pull, from
    /// this axis. The least squares of `m_k - R k m_0 = (I - R k) c` over the turns k: the normal
    /// equations of the pairs are a multiple of the identity, so the centre is the sum of the
    /// remainders over the sum of the turns.
    fn ring_centre(&self, middles: &[(V, f64)], ring: &[usize]) -> Option<(V, f64)> {
        let n = ring.len();
        if n < 3 {
            return None;
        }
        let at = |f: usize| {
            let v = sub(middles[f].0, self.at);
            (dot(v, self.across.0), dot(v, self.across.1))
        };
        let (a0, b0) = at(ring[0]);
        let turn = |k: usize| {
            let (sin, cos) = (TAU * k as f64 / n as f64).sin_cos();
            let (ak, bk) = at(ring[k]);
            // The middle m_k turned onto the first one, and the remainder of m_k beside it.
            [
                ak - (a0 * cos - b0 * sin),
                bk - (a0 * sin + b0 * cos),
                sin,
                1.0 - cos,
            ]
        };
        let (mut sum, mut bx, mut by) = (0.0, 0.0, 0.0);
        for k in 1..n {
            let [px, py, sin, u] = turn(k);
            sum += u * u + sin * sin;
            bx += u * px - sin * py;
            by += sin * px + u * py;
        }
        if sum <= 1e-12 {
            return None;
        }
        let (cx, cy) = (bx / sum, by / sum);
        let mut worst = 0.0_f64;
        for k in 1..n {
            let [px, py, sin, u] = turn(k);
            let rx = px - (u * cx + sin * cy);
            let ry = py - (u * cy - sin * cx);
            worst = worst.max(rx.hypot(ry));
        }
        let centre = add(
            self.at,
            add(scale(self.across.0, cx), scale(self.across.1, cy)),
        );
        Some((centre, worst))
    }

    /// A place about the axis: (distance from the axis, height along it, angle around it).
    pub(crate) fn polar(&self, p: V) -> (f64, f64, f64) {
        let v = sub(p, self.at);
        let h = dot(v, self.pull);
        let w = sub(v, scale(self.pull, h));
        let (e1, e2) = self.across;
        (len(w), h, f64::atan2(dot(w, e2), dot(w, e1)))
    }

    /// The direction `v` turned about the axis by `angle`.
    pub(crate) fn along(&self, v: V, angle: f64) -> V {
        let (sin, cos) = angle.sin_cos();
        let up = scale(self.pull, dot(v, self.pull));
        let across = sub(v, up);
        let side = cross(self.pull, across);
        add(up, add(scale(across, cos), scale(side, sin)))
    }

    /// The point `p` turned about the axis by `angle`.
    pub(crate) fn turned(&self, p: V, angle: f64) -> V {
        add(self.at, self.along(sub(p, self.at), angle))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use machinability::geom::Tri;

    /// A face through the points of a quad.
    fn quad(face: usize, q: [V; 4]) -> [Tri; 2] {
        let tri = |a: V, b: V, c: V| {
            let n = cross(sub(b, a), sub(c, a));
            let area = len(n) / 2.0;
            Tri {
                a,
                b,
                c,
                n: unit(n),
                face,
                area,
            }
        };
        [tri(q[0], q[1], q[2]), tri(q[0], q[2], q[3])]
    }

    /// A tube wall about `c` from z 0 to 40, tapered, in 48 flats, as face `face`.
    fn wall(face: usize, c: [f64; 2], r: f64) -> Vec<Tri> {
        let at = |k: usize, r: f64, z: f64| {
            let (s, x) = (k as f64 * std::f64::consts::TAU / 48.0).sin_cos();
            [c[0] + r * x, c[1] + r * s, z]
        };
        let flat = |k| {
            [
                at(k, r, 0.0),
                at(k + 1, r, 0.0),
                at(k + 1, r + 2.0, 40.0),
                at(k, r + 2.0, 40.0),
            ]
        };
        (0..48).flat_map(|k| quad(face, flat(k))).collect()
    }

    fn axis(tris: Vec<Tri>) -> V {
        let mesh = Mesh {
            tris,
            ..Mesh::default()
        };
        Axis::of(&mesh, [0.0, 0.0, 1.0]).at
    }

    #[test]
    fn a_handle_and_a_small_boss_do_not_move_the_axis_of_a_cup() {
        let mut tris = wall(0, [5.0, -3.0], 25.0);
        tris.extend(wall(1, [15.0, 0.0], 3.0));
        let handle = [
            [28.0, 0.0, 5.0],
            [60.0, 0.0, 5.0],
            [60.0, 0.0, 35.0],
            [28.0, 0.0, 35.0],
        ];
        tris.extend(quad(2, handle));
        let at = axis(tris);
        assert!(
            (at[0] - 5.0).abs() < 1e-6 && (at[1] + 3.0).abs() < 1e-6,
            "{at:?}"
        );
    }

    #[test]
    fn without_a_turned_face_round_it_the_axis_is_the_middle_of_the_surface() {
        let plate = [
            [0.0, 0.0, 0.0],
            [40.0, 0.0, 0.0],
            [40.0, 20.0, 0.0],
            [0.0, 20.0, 0.0],
        ];
        let at = axis(quad(0, plate).to_vec());
        assert!(
            (at[0] - 20.0).abs() < 1e-9 && (at[1] - 10.0).abs() < 1e-9,
            "{at:?}"
        );
    }

    /// Four arms of 8 mm about Z, evenly spaced, arm `low` with its top 0.15 mm lower: the part
    /// of CamCraftLabs#1342, at each position of the low arm.
    fn four_arms(low: usize) -> Brep {
        use crate::ribbed_plate::{add_moved, prism, turned};
        let empty = || Brep {
            volume: 0.0,
            faces: Vec::new(),
            edges: Vec::new(),
        };
        let mut part = empty();
        for k in 0..4usize {
            let t = if k == low { 2.25 } else { 2.4 };
            let outline = [
                [0.0, 0.0],
                [10.0, 0.0],
                [10.0, t],
                [2.4, t],
                [2.0, 2.0],
                [0.0, 2.0],
            ];
            let mut arm = empty();
            add_moved(
                &mut arm,
                &prism(&outline.map(|p| (p, 0.0)), 8.0),
                [20.0, 0.0, 0.0],
            );
            add_moved(
                &mut part,
                &turned(&arm, 90.0 * k as f64, 0.0),
                [0.0, 0.0, 0.0],
            );
        }
        part
    }

    /// The middle of the surface moves when one arm is low (CamCraftLabs#1342), and the middles of
    /// the faces that repeat about the axis put the axis back where the repeats are.
    #[test]
    fn a_low_arm_does_not_move_the_axis_of_a_part_without_a_round_face() {
        for low in 0..4usize {
            let part = four_arms(low);
            let mesh = Mesh::from_brep(&part);
            let axis = Axis::of(&mesh, [0.0, 0.0, 1.0]);
            let off = axis.at[0].hypot(axis.at[1]);
            assert!(
                off > 0.05,
                "arm {low}: the middle is not moved: {:?}",
                axis.at
            );
            let steady = axis.steady(&part, &mesh);
            let moved = steady.at[0].hypot(steady.at[1]);
            assert!(moved < 1e-6, "arm {low}: {steady:?}");
        }
    }

    /// A part whose faces do not repeat keeps the middle of its surface: there is no ring to place
    /// the axis better.
    #[test]
    fn a_part_without_repeats_keeps_the_middle_of_its_surface() {
        let plate = crate::ribbed_plate::prism(
            &[
                ([0.0, 0.0], 0.0),
                ([40.0, 0.0], 0.0),
                ([40.0, 20.0], 0.0),
                ([0.0, 20.0], 0.0),
            ],
            5.0,
        );
        let mesh = Mesh::from_brep(&plate);
        let axis = Axis::of(&mesh, [0.0, 0.0, 1.0]);
        let middle = axis.at;
        let steady = axis.steady(&plate, &mesh);
        assert_eq!(steady.at, middle, "{steady:?} vs the middle {middle:?}");
    }
}
