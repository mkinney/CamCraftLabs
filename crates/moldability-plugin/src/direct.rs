//! The part's B-rep facts from what SolidCraft lists of a body (`model.faces`, `model.edges`,
//! `model.mesh`), without a STEP file: for a check that another plugin starts (`check-part`).
//! SolidCraft runs such a call under an empty file scope, so the export of `check` is refused
//! there even with its folder approved.
//!
//! The mesh comes as one list of triangles, in the order of the faces, and does not say which face
//! a triangle is of. So the list is cut by each face's surface and area, and a cut that does not
//! fit them is refused: no check is better than a check of wrong faces.
//! Provenance: our own geometry; the replies are SolidCraft's documented commands (their schemas).

use crate::text::t;
use machinability::brep::{Brep, Edge, Face};
use machinability::geom::{V, add, cross, dot, len, scale, sub, unit};
use serde_json::Value;
use std::collections::BTreeMap;

/// What SolidCraft lists of one body.
pub struct Listed {
    pub faces: Value,
    pub edges: Value,
    pub mesh: Value,
}

pub(crate) fn v3(v: &Value) -> Option<V> {
    let a = v.as_array().filter(|a| a.len() == 3)?;
    Some([a[0].as_f64()?, a[1].as_f64()?, a[2].as_f64()?])
}

enum Surface {
    Plane { p: V, n: V },
    Cylinder { o: V, a: V, r: f64 },
    Cone { apex: V, a: V, half: f64 },
    Sphere { c: V, r: f64 },
    Torus { c: V, a: V, major: f64, minor: f64 },
    Free,
}

impl Surface {
    fn read(f: &Value) -> Option<Surface> {
        let num = |v: &Value| v.as_f64();
        Some(match f["surface_type"].as_str()? {
            "plane" => Surface::Plane {
                p: v3(&f["point"]).or_else(|| v3(&f["centroid"]))?,
                n: v3(&f["plane_normal"])?,
            },
            "cylinder" => Surface::Cylinder {
                o: v3(&f["cylinder"]["origin"])?,
                a: unit(v3(&f["cylinder"]["axis"])?),
                r: num(&f["cylinder"]["radius"])?,
            },
            "cone" => Surface::Cone {
                apex: v3(&f["cone"]["apex"])?,
                a: unit(v3(&f["cone"]["axis"])?),
                half: num(&f["cone"]["half_angle_deg"])?.to_radians(),
            },
            "sphere" => Surface::Sphere {
                c: v3(&f["sphere"]["center"])?,
                r: num(&f["sphere"]["radius"])?,
            },
            "torus" => Surface::Torus {
                c: v3(&f["torus"]["center"])?,
                a: unit(v3(&f["torus"]["axis"])?),
                major: num(&f["torus"]["major"])?,
                minor: num(&f["torus"]["minor"])?,
            },
            _ => Surface::Free,
        })
    }

    fn kind(&self) -> &'static str {
        match self {
            Surface::Plane { .. } => "plane",
            Surface::Cylinder { .. } => "cylinder",
            Surface::Cone { .. } => "cone",
            Surface::Sphere { .. } => "sphere",
            Surface::Torus { .. } => "torus",
            Surface::Free => "other",
        }
    }

    /// How far `p` is off the surface, and the unit normal there that points away from the axis,
    /// the centre or the tube (a plane's own normal). None: a freeform surface has neither here.
    fn at(&self, p: V) -> Option<(f64, V)> {
        // `p` against an axis: along it, off it, and the unit way off it.
        let split = |o: &V, a: &V| {
            let d = sub(p, *o);
            let along = dot(d, *a);
            let off = sub(d, scale(*a, along));
            (along, len(off), unit(off))
        };
        Some(match self {
            Surface::Plane { p: o, n } => (dot(sub(p, *o), *n), *n),
            Surface::Cylinder { o, a, r } => {
                let (_, off, way) = split(o, a);
                (off - r, way)
            }
            Surface::Cone { apex, a, half } => {
                let (along, off, way) = split(apex, a);
                let (s, c) = half.sin_cos();
                (off * c - along * s, sub(scale(way, c), scale(*a, s)))
            }
            Surface::Sphere { c, r } => {
                let d = sub(p, *c);
                (len(d) - r, unit(d))
            }
            Surface::Torus { c, a, major, minor } => {
                let (_, _, way) = split(c, a);
                let d = sub(p, add(*c, scale(way, *major)));
                (len(d) - minor, unit(d))
            }
            Surface::Free => return None,
        })
    }
}

/// True when a face of the `model.faces` reply is freeform.
pub(crate) fn freeform(reply: &Value) -> bool {
    let free = |f| matches!(Surface::read(f), Some(Surface::Free));
    reply["faces"]
        .as_array()
        .is_some_and(|l| l.iter().any(free))
}

/// The cross product of a triangle: its normal, twice its area long.
fn wide(t: &[V; 3]) -> V {
    cross(sub(t[1], t[0]), sub(t[2], t[0]))
}

fn middle(t: &[V; 3]) -> V {
    scale(add(add(t[0], t[1]), t[2]), 1.0 / 3.0)
}

/// True when the triangle can be of the surface: its corners are on it and it does not cross it.
fn lies_on(s: &Surface, t: &[V; 3], near: f64) -> bool {
    let on = t
        .iter()
        .all(|p| s.at(*p).is_none_or(|(d, _)| d.abs() <= near));
    let w = wide(t);
    on && (len(w) < near * near
        || s.at(middle(t))
            .is_none_or(|(_, n)| dot(unit(w), n).abs() > 0.5))
}

/// The triangles of each face: the cuts of `mesh` in which every triangle lies on the surface of
/// its face and the areas are off by the least in all. None: no cut takes every triangle. `more` is
/// the area that a small face may be off beyond the usual quarter, up to half of the face. With it
/// one face far off counts less than two that share the difference: a rounding that is short of
/// triangles must not take one of the face before it.
fn cut(
    surfaces: &[(Surface, f64)],
    mesh: &[[V; 3]],
    near: f64,
    more: f64,
) -> Option<Vec<std::ops::Range<usize>>> {
    // For each face, where its triangles can end: how far off the areas are up to there, and where
    // the face then starts.
    let mut ends: Vec<BTreeMap<usize, (f64, usize)>> = vec![BTreeMap::from([(0, (0.0, 0))])];
    for (s, area) in surfaces {
        // The mesh of a small rounding is coarse for its size: its area can be a good part off.
        let slack = 0.25 * area + 0.02 + more.min(0.25 * area);
        let mut next: BTreeMap<usize, (f64, usize)> = BTreeMap::new();
        for (&from, &(before, _)) in ends.last()? {
            let mut sum = 0.0;
            for (i, t) in mesh.iter().enumerate().skip(from) {
                sum += len(wide(t)) / 2.0;
                if sum > area + slack || !lies_on(s, t, near) {
                    break;
                }
                let by = (sum - area).abs();
                let off = before + if more > 0.0 { by.sqrt() } else { by };
                if sum >= area - slack && next.get(&(i + 1)).is_none_or(|(o, _)| off < *o) {
                    next.insert(i + 1, (off, from));
                }
            }
        }
        ends.push(next);
    }
    let (mut out, mut to) = (Vec::with_capacity(surfaces.len()), mesh.len());
    for at in ends.iter().skip(1).rev() {
        let (_, from) = at.get(&to)?;
        out.push(*from..to);
        to = *from;
    }
    out.reverse();
    Some(out)
}

/// The mesh of a `model.mesh` reply: its corners and its triangles.
fn mesh_of(reply: &Value) -> Option<(Vec<V>, Vec<[usize; 3]>)> {
    let corners: Vec<V> = reply["positions"]
        .as_array()?
        .iter()
        .map(v3)
        .collect::<Option<_>>()?;
    let index = |v: &Value| {
        usize::try_from(v.as_u64()?)
            .ok()
            .filter(|i| *i < corners.len())
    };
    let triangles = reply["triangles"]
        .as_array()?
        .iter()
        .map(|t| Some([index(&t[0])?, index(&t[1])?, index(&t[2])?]))
        .collect::<Option<_>>()?;
    Some((corners, triangles))
}

/// Face `id`: its surface, its area, its triangles and the point SolidCraft gives on it.
fn face(
    id: usize,
    s: &Surface,
    area: f64,
    point: V,
    corners: &[V],
    triangles: &[[usize; 3]],
) -> Option<Face> {
    let mut own: BTreeMap<usize, usize> = BTreeMap::new();
    let mut vertices = Vec::new();
    let mut local = |i: usize| {
        *own.entry(i).or_insert_with(|| {
            vertices.push(corners[i]);
            vertices.len() - 1
        })
    };
    let own_triangles: Vec<[usize; 3]> = triangles.iter().map(|t| t.map(&mut local)).collect();
    // The outward side, from the triangle nearest to the point (never one with no area).
    let nearest = triangles
        .iter()
        .map(|t| t.map(|i| corners[i]))
        .filter(|t| len(wide(t)) > 1e-12)
        .min_by(|a, b| len(sub(middle(a), point)).total_cmp(&len(sub(middle(b), point))))?;
    let out = unit(wide(&nearest));
    let away = s.at(point).map(|(_, n)| n);
    let inward = away.is_some_and(|n| dot(n, out) < 0.0);
    let (origin, axis, radius) = match s {
        Surface::Plane { p, .. } => (Some(*p), None, None),
        Surface::Cylinder { o, a, r } => (Some(*o), Some(*a), Some(*r)),
        Surface::Torus { minor, .. } => (None, None, Some(*minor)),
        _ => (None, None, None),
    };
    Some(Face {
        id,
        kind: s.kind().into(),
        area,
        normal: away.map_or(out, |n| scale(n, if inward { -1.0 } else { 1.0 })),
        origin,
        axis,
        radius,
        concave: radius.map(|_| inward),
        tolerance: 0.0,
        vertices,
        triangles: own_triangles,
    })
}

/// How far `p` is from the segment `a`-`b`.
fn off_segment(p: V, a: V, b: V) -> f64 {
    let d = sub(b, a);
    let l = dot(d, d);
    let k = if l > 0.0 {
        (dot(sub(p, a), d) / l).clamp(0.0, 1.0)
    } else {
        0.0
    };
    len(sub(p, add(a, scale(d, k))))
}

/// Adds the faces and edges of one body to `b`.
fn add_body(b: &mut Brep, body: &Listed, chord: f64) -> Option<()> {
    let base = b.faces.len();
    let listed = body.faces["faces"].as_array()?;
    let surfaces: Vec<(Surface, f64)> = listed
        .iter()
        .map(|f| Some((Surface::read(f)?, f["area"].as_f64()?)))
        .collect::<Option<_>>()?;
    let (corners, triangles) = mesh_of(&body.mesh)?;
    let solid: Vec<[V; 3]> = triangles.iter().map(|t| t.map(|i| corners[i])).collect();
    let reach = corners.iter().map(|c| len(*c)).fold(1.0, f64::max);
    let near = 0.01 + 1e-6 * reach;
    // A mesh asked for coarser than usual can cover little more than half of a small rounding. Only
    // of a small one: a large freeform face would take the triangles of the next one.
    let coarse = chord > machinability_web::step::DEFLECTION;
    let more = 4.0 * chord * chord;
    let ranges = cut(&surfaces, &solid, near, 0.0)
        .or_else(|| coarse.then(|| cut(&surfaces, &solid, near, more)).flatten())?;
    let edges = body.edges["edges"].as_array()?;
    // A second look, for a freeform face takes a triangle at any place. What decides is the placement
    // of the component (`in_moved_component`): no surface shows every turn.
    if freeform(&body.faces) && !crate::in_place::in_place(edges, &corners, 5.0 * near) {
        return None;
    }
    // The sides that two faces share: the mesh of the body's edges.
    let mut sides: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
    for (i, r) in ranges.iter().enumerate() {
        let point = v3(&listed[i]["point"]).or_else(|| v3(&listed[i]["centroid"]))?;
        let (s, area) = &surfaces[i];
        b.faces.push(face(
            base + i,
            s,
            *area,
            point,
            &corners,
            &triangles[r.clone()],
        )?);
        for t in &triangles[r.clone()] {
            for (p, q) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                let owners = sides.entry((p.min(q), p.max(q))).or_default();
                if !owners.contains(&i) {
                    owners.push(i);
                }
            }
        }
    }
    let shared: Vec<(V, V, [usize; 2])> = sides
        .iter()
        .filter_map(|((p, q), o)| {
            Some((
                corners[*p],
                corners[*q],
                <[usize; 2]>::try_from(o.as_slice()).ok()?,
            ))
        })
        .collect();
    for e in edges {
        let (Some(a), Some(z), Some(mid)) = (v3(&e["start"]), v3(&e["end"]), v3(&e["mid"])) else {
            continue;
        };
        // A seam lies inside one face: no shared side is near its middle, and it is left out.
        let near = shared
            .iter()
            .map(|(p, q, o)| (off_segment(mid, *p, *q), o))
            .min_by(|x, y| x.0.total_cmp(&y.0));
        let Some((_, owners)) = near.filter(|(d, _)| *d <= 1.5 * chord + 0.01) else {
            continue;
        };
        let normal = |i: usize| {
            let (_, n) = surfaces[i].0.at(mid)?;
            let f = &b.faces[base + i];
            // The side of the face itself: its normal at the middle of its nearest triangle.
            let own = f
                .triangles
                .iter()
                .map(|t| t.map(|k| f.vertices[k]))
                .filter(|t| len(wide(t)) > 1e-12)
                .min_by(|x, y| len(sub(middle(x), mid)).total_cmp(&len(sub(middle(y), mid))))?;
            let side = if dot(unit(wide(&own)), n) < 0.0 {
                -1.0
            } else {
                1.0
            };
            Some(scale(n, side))
        };
        let length = e["length"].as_f64()?;
        b.edges.push(Edge {
            faces: owners.iter().map(|i| base + i).collect(),
            line: (len(sub(z, a)) - length).abs() <= 1e-6 * length.max(1.0),
            a,
            b: z,
            mid,
            normals: normal(owners[0])
                .zip(normal(owners[1]))
                .map(|(x, y)| [x, y]),
        });
    }
    Some(())
}

/// The B-rep facts of `bodies`, each with the chord its mesh was asked with.
pub fn brep(bodies: &[(Listed, f64)]) -> Result<Brep, String> {
    let mut b = Brep {
        volume: 0.0,
        faces: Vec::new(),
        edges: Vec::new(),
    };
    for (body, chord) in bodies {
        add_body(&mut b, body, *chord).ok_or(t("error.direct.mesh"))?;
    }
    let six: f64 = b
        .faces
        .iter()
        .flat_map(|f| f.triangles.iter().map(move |t| t.map(|i| f.vertices[i])))
        .map(|t| dot(t[0], cross(t[1], t[2])))
        .sum();
    // An open or inside-out mesh has no inside to check.
    if six <= 0.0 {
        return Err(t("error.direct.mesh").into());
    }
    b.volume = six / 6.0;
    Ok(b)
}
