//! The pictures of the mold page (CamCraftLabs#237): the part with its findings marked, and the
//! pieces of the mold that `mold make` plans (the two block halves, the cavity, the feed, the
//! vents, the ejector pin holes and the dowel holes). Both are drawn by machinability's
//! `render::picture`. Each cut solid is cut into triangles, clipped to the block and split at the
//! parting plane, so that the moving half can be lifted off to show the open mold; the block
//! halves are drawn as edges only, so the cuts inside them show.
//! Provenance: our own code; flat shading and the painter's algorithm are textbook methods, and
//! the colours are the Okabe-Ito set (Okabe and Ito 2008, colour-blind safe), as machinability's.

use crate::check::Check;
use crate::make::Plan;
use crate::shape::Shape;
use machinability::brep::Brep;
use machinability::geom::{Mesh, Tri, V, add, cross, dot, len, scale, sub, unit};
use machinability::render::{Dot, Scene, View, colour, picture};
use std::collections::BTreeMap;

/// One kind of mold piece: its key (a class in the page), its name in the legend and its colour
/// in the pictures. The cavity has no colour: it is drawn grey, as an unmarked part.
#[derive(Debug, Clone, Copy)]
pub struct Kind {
    pub key: &'static str,
    pub name: &'static str,
    pub colour: Option<(u8, u8, u8)>,
}

/// The kinds, by index (the `face` of a triangle of the mold picture). The grey of the cavity in
/// the legend is the middle of the picture's shading of an unmarked face (150 to 235).
pub const KINDS: [Kind; 5] = [
    Kind {
        key: "cavity",
        name: "Cavity: the part, scaled by the plastic's shrinkage",
        colour: None,
    },
    Kind {
        key: "feed",
        name: "Feed: sprue, nozzle seat, runner, cold-slug well and gate",
        colour: Some((230, 159, 0)),
    },
    Kind {
        key: "vent",
        name: "Vents and their reliefs",
        colour: Some((86, 180, 233)),
    },
    Kind {
        key: "eject",
        name: "Ejector pin holes",
        colour: Some((204, 121, 167)),
    },
    Kind {
        key: "dowel",
        name: "Dowel holes",
        colour: Some((0, 158, 115)),
    },
];

/// The grey of the cavity in the legend.
pub const CAVITY_GREY: (u8, u8, u8) = (192, 192, 192);

/// The kind (index in `KINDS`) of a cut, by the rule that sizes it.
pub fn kind(rule: &str) -> usize {
    match rule {
        "MOLD-VENT" | "CAST-VENT" => 2,
        "MOLD-EJECT" | "MOLD-COLD-SLUG" => 3,
        "MOLD-ALIGN" => 4,
        _ => 1,
    }
}

/// The part with its findings marked, seen from `view`. `numbers` gives the number of the card
/// of each finding of the check (the same order); a face named by several findings takes the
/// colour of the most serious one.
pub fn part_svg(brep: &Brep, c: &Check, numbers: &[usize], view: View, name: &str) -> String {
    let mesh = Mesh::from_brep(brep);
    let mut sev = BTreeMap::new();
    for (m, f) in c.marks.iter().zip(&c.report.findings) {
        for &id in &m.faces {
            let e = sev.entry(id).or_insert(f.severity);
            *e = (*e).min(f.severity);
        }
    }
    let dots = c
        .marks
        .iter()
        .zip(&c.report.findings)
        .zip(numbers)
        .map(|((m, f), &n)| Dot {
            at: m.at,
            number: n,
            severity: f.severity,
            title: format!("{n} {}: {}", f.rule_id, f.what),
        })
        .collect();
    let scene = Scene {
        mesh: &mesh,
        colours: sev.into_iter().map(|(k, s)| (k, colour(s))).collect(),
        dots,
        lines: Vec::new(),
        label: format!(
            "{name} seen from the {view:?} view, {} finding(s) marked",
            c.report.findings.len()
        ),
    };
    picture(&scene, view)
}

/// The mold pieces as one mesh (each triangle's `face` is its kind) and the edges of the two
/// block halves. The moving half (above the parting plane, the side the pull opens) and all
/// that lies in it are lifted by `lift` mm.
pub fn pieces(brep: &Brep, plan: &Plan, lift: f64) -> (Mesh, Vec<(V, V)>) {
    let mut polys: Vec<(Vec<V>, V, usize)> = Vec::new();
    let sc = |q: V| add(plan.origin, scale(sub(q, plan.origin), plan.factor));
    // Each cavity of a mold with several (CamCraftLabs#579) is the part moved by its offset.
    let offsets = plan
        .layout
        .as_ref()
        .map_or_else(|| vec![[0.0; 3]], |l| l.offsets.clone());
    let mesh = Mesh::from_brep(brep);
    for o in &offsets {
        for t in &mesh.tris {
            let at = |q: V| add(sc(q), *o);
            polys.push((vec![at(t.a), at(t.b), at(t.c)], t.n, 0));
        }
    }
    for c in &plan.cuts {
        for shape in std::iter::once(&c.shape).chain(c.start.as_ref()) {
            for (p, n) in solid(shape) {
                polys.push((p, n, kind(&c.rule)));
            }
        }
    }
    let (lo, hi, z) = (plan.block_min, plan.block_max, plan.parting);
    let mut tris = Vec::new();
    for (p, n, k) in polys {
        let mut p = p;
        for axis in 0..3 {
            p = clip(&p, axis, lo[axis], true);
            p = clip(&p, axis, hi[axis], false);
        }
        let up: Vec<V> = clip(&p, 2, z, true)
            .into_iter()
            .map(|q| add(q, [0.0, 0.0, lift]))
            .collect();
        for half in [clip(&p, 2, z, false), up] {
            for i in 1..half.len().saturating_sub(1) {
                let (a, b, c) = (half[0], half[i], half[i + 1]);
                let area = len(cross(sub(b, a), sub(c, a))) / 2.0;
                if area > 1e-12 {
                    tris.push(Tri {
                        a,
                        b,
                        c,
                        n,
                        face: k,
                        area,
                    });
                }
            }
        }
    }
    let mut lines = box_edges(lo, [hi[0], hi[1], z]);
    lines.extend(box_edges(
        [lo[0], lo[1], z + lift],
        add(hi, [0.0, 0.0, lift]),
    ));
    let mesh = Mesh {
        tris,
        lo,
        hi: add(hi, [0.0, 0.0, lift]),
        index: Default::default(),
    };
    (mesh, lines)
}

/// The picture of the mold pieces from `view`, the moving half lifted by `lift` mm.
pub fn pieces_svg(brep: &Brep, plan: &Plan, view: View, lift: f64) -> String {
    let (mesh, lines) = pieces(brep, plan, lift);
    let colours = KINDS
        .iter()
        .enumerate()
        .filter_map(|(i, k)| k.colour.map(|c| (i, c)))
        .collect();
    let open = if lift > 0.0 {
        ", the moving half lifted off"
    } else {
        ""
    };
    let scene = Scene {
        mesh: &mesh,
        colours,
        dots: Vec::new(),
        lines,
        label: format!(
            "The mold for {} seen from the {view:?} view{open}: {} cuts in two block halves",
            plan.part,
            plan.cuts.len()
        ),
    };
    picture(&scene, view)
}

/// The 12 edges of the box from `lo` to `hi`.
fn box_edges(lo: V, hi: V) -> Vec<(V, V)> {
    let c = |i: usize| -> V {
        [
            if i & 1 == 0 { lo[0] } else { hi[0] },
            if i & 2 == 0 { lo[1] } else { hi[1] },
            if i & 4 == 0 { lo[2] } else { hi[2] },
        ]
    };
    let mut e = Vec::new();
    for i in 0..8usize {
        for bit in [1, 2, 4] {
            if i & bit == 0 {
                e.push((c(i), c(i | bit)));
            }
        }
    }
    e
}

/// The part of the convex polygon `p` on one side of the plane `x[axis] = v`: `above` keeps
/// `x[axis] >= v`, else `x[axis] <= v` (Sutherland-Hodgman, one plane).
pub fn clip(p: &[V], axis: usize, v: f64, above: bool) -> Vec<V> {
    let side = |q: &V| if above { q[axis] - v } else { v - q[axis] };
    let mut out = Vec::new();
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        let (da, db) = (side(&a), side(&b));
        if da >= 0.0 {
            out.push(a);
        }
        if (da >= 0.0) != (db >= 0.0) {
            let t = da / (da - db);
            out.push(add(a, scale(sub(b, a), t)));
        }
    }
    out
}

/// Segments round a round solid, and rows of a sphere.
const SEG: usize = 32;
const ROWS: usize = 12;

/// The triangles of a solid, each with its outward normal. The solids are convex, so a triangle
/// faces out when its normal points away from the middle of the solid.
pub fn solid(shape: &Shape) -> Vec<(Vec<V>, V)> {
    let raw: Vec<[V; 3]> = match *shape {
        Shape::Box { min, max } => {
            let c = |x: usize, y: usize, z: usize| -> V {
                [
                    [min[0], max[0]][x],
                    [min[1], max[1]][y],
                    [min[2], max[2]][z],
                ]
            };
            let quads = [
                [c(0, 0, 0), c(1, 0, 0), c(1, 1, 0), c(0, 1, 0)],
                [c(0, 0, 1), c(1, 0, 1), c(1, 1, 1), c(0, 1, 1)],
                [c(0, 0, 0), c(1, 0, 0), c(1, 0, 1), c(0, 0, 1)],
                [c(0, 1, 0), c(1, 1, 0), c(1, 1, 1), c(0, 1, 1)],
                [c(0, 0, 0), c(0, 1, 0), c(0, 1, 1), c(0, 0, 1)],
                [c(1, 0, 0), c(1, 1, 0), c(1, 1, 1), c(1, 0, 1)],
            ];
            quads
                .iter()
                .flat_map(|q| [[q[0], q[1], q[2]], [q[0], q[2], q[3]]])
                .collect()
        }
        Shape::Cylinder {
            base,
            axis,
            radius,
            height,
        } => round(base, axis, radius, radius, height),
        Shape::Frustum {
            base,
            axis,
            radius,
            taper_deg,
            length,
        } => round(
            base,
            axis,
            radius,
            radius + length * taper_deg.to_radians().tan(),
            length,
        ),
        Shape::Sphere { center, radius } => sphere(center, radius),
        Shape::HalfCylinder { .. } | Shape::TaperedBox { .. } => {
            crate::make_runner_shape::triangles(shape).unwrap_or_default()
        }
    };
    let (lo, hi) = shape.bounds();
    let mid = scale(add(lo, hi), 0.5);
    raw.into_iter()
        .filter_map(|[a, b, c]| {
            let n = cross(sub(b, a), sub(c, a));
            if len(n) < 1e-12 {
                return None;
            }
            let g = scale(add(add(a, b), c), 1.0 / 3.0);
            Some(if dot(n, sub(g, mid)) >= 0.0 {
                (vec![a, b, c], unit(n))
            } else {
                (vec![a, c, b], unit(scale(n, -1.0)))
            })
        })
        .collect()
}

/// Two unit directions square to `axis` and to each other.
fn frame(axis: V) -> (V, V) {
    let a = unit(axis);
    let other = if a[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let e1 = unit(cross(a, other));
    (e1, cross(a, e1))
}

/// A round solid from `base` along `axis`: radius `r0` at the base, `r1` at `h`, with its caps.
fn round(base: V, axis: V, r0: f64, r1: f64, h: f64) -> Vec<[V; 3]> {
    let (e1, e2) = frame(axis);
    let top = add(base, scale(unit(axis), h));
    let at = |c: V, r: f64, i: usize| {
        let t = std::f64::consts::TAU * i as f64 / SEG as f64;
        add(c, add(scale(e1, r * t.cos()), scale(e2, r * t.sin())))
    };
    let mut out = Vec::new();
    for i in 0..SEG {
        let (b0, b1, t0, t1) = (
            at(base, r0, i),
            at(base, r0, i + 1),
            at(top, r1, i),
            at(top, r1, i + 1),
        );
        out.extend([[b0, b1, t1], [b0, t1, t0], [base, b1, b0], [top, t0, t1]]);
    }
    out
}

/// A sphere as rows of quads (triangles at the poles).
fn sphere(c: V, r: f64) -> Vec<[V; 3]> {
    use std::f64::consts::{PI, TAU};
    let at = |row: usize, i: usize| -> V {
        let (th, ph) = (PI * row as f64 / ROWS as f64, TAU * i as f64 / SEG as f64);
        add(
            c,
            [
                r * th.sin() * ph.cos(),
                r * th.sin() * ph.sin(),
                r * th.cos(),
            ],
        )
    };
    let mut out = Vec::new();
    for row in 0..ROWS {
        for i in 0..SEG {
            let (a, b, d, e) = (
                at(row, i),
                at(row, i + 1),
                at(row + 1, i),
                at(row + 1, i + 1),
            );
            out.extend([[a, d, e], [a, e, b]]);
        }
    }
    out
}

/// The size of a solid in words, mm.
pub fn size(shape: &Shape) -> String {
    match *shape {
        Shape::Box { min, max } => format!(
            "{:.2} x {:.2} x {:.2}",
            max[0] - min[0],
            max[1] - min[1],
            max[2] - min[2]
        ),
        Shape::Cylinder { radius, height, .. } => {
            format!("dia. {:.2}, length {:.2}", 2.0 * radius, height)
        }
        Shape::Frustum {
            radius,
            taper_deg,
            length,
            ..
        } => format!(
            "dia. {:.2} to {:.2}, length {:.2}",
            2.0 * radius,
            2.0 * (radius + length * taper_deg.to_radians().tan()),
            length
        ),
        Shape::Sphere { radius, .. } => format!("ball dia. {:.2}", 2.0 * radius),
        Shape::HalfCylinder { .. } | Shape::TaperedBox { .. } => {
            crate::make_runner_shape::size(shape).unwrap_or_default()
        }
    }
}
