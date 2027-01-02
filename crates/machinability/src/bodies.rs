//! The bodies of a design: which faces belong together (CamCraftLabs#1285). A STEP file of a
//! design with several bodies gives one list of faces; a corner relief cuts one body, and is
//! judged on that body alone, because a key that stands in its pocket is no part of the wall.
//! Provenance: our own code; faces that share an edge are one shell, and a shell with its
//! material outside (a negative volume by the divergence theorem) is a cavity of the body round it.

use crate::brep::Brep;
use crate::geom::{V, cross, dot, len, sub};
use serde_json::Value;

/// The body of each face, and the number of bodies.
#[derive(Debug, Clone, PartialEq)]
pub struct Bodies {
    pub of: Vec<usize>,
    pub count: usize,
}

type Box3 = (V, V);

fn root(up: &mut [usize], mut i: usize) -> usize {
    while up[i] != i {
        up[i] = up[up[i]];
        i = up[i];
    }
    i
}

/// The volume inside the faces that `keep` takes, from their triangles.
fn volume(brep: &Brep, keep: impl Fn(usize) -> bool) -> f64 {
    let mut v = 0.0;
    for f in brep.faces.iter().filter(|f| keep(f.id)) {
        for t in &f.triangles {
            if let (Some(a), Some(b), Some(c)) = (
                f.vertices.get(t[0]),
                f.vertices.get(t[1]),
                f.vertices.get(t[2]),
            ) {
                v += dot(*a, cross(*b, *c)) / 6.0;
            }
        }
    }
    v
}

fn bbox(brep: &Brep, keep: impl Fn(usize) -> bool) -> Box3 {
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for f in brep.faces.iter().filter(|f| keep(f.id)) {
        for v in &f.vertices {
            for k in 0..3 {
                lo[k] = lo[k].min(v[k]);
                hi[k] = hi[k].max(v[k]);
            }
        }
    }
    (lo, hi)
}

fn within(a: &Box3, b: &Box3) -> bool {
    (0..3).all(|k| a.0[k] >= b.0[k] - 1e-6 && a.1[k] <= b.1[k] + 1e-6)
}

/// How unlike two boxes are: the distance between their low corners and between their high ones.
fn apart(a: &Box3, b: &Box3) -> f64 {
    len(sub(a.0, b.0)) + len(sub(a.1, b.1))
}

/// The shell of each face, named by its first face: faces that share an edge are one shell.
fn shells(brep: &Brep) -> Vec<usize> {
    let n = brep.faces.len();
    let mut up: Vec<usize> = (0..n).collect();
    for e in &brep.edges {
        for w in e.faces.windows(2) {
            if w[0] < n && w[1] < n {
                let (a, b) = (root(&mut up, w[0]), root(&mut up, w[1]));
                up[a.max(b)] = a.min(b);
            }
        }
    }
    (0..n).map(|i| root(&mut up, i)).collect()
}

/// The bodies of `brep`, numbered in the order of their first face.
pub fn bodies(brep: &Brep) -> Bodies {
    let shell = shells(brep);
    let (n, mut up) = (shell.len(), shell.clone());
    let mut roots = shell.clone();
    roots.sort_unstable();
    roots.dedup();
    if roots.len() > 1 {
        let shells: Vec<(usize, f64, Box3)> = roots
            .iter()
            .map(|r| {
                let part = |f: usize| shell.get(f) == Some(r);
                (*r, volume(brep, part), bbox(brep, part))
            })
            .collect();
        for (r, v, b) in shells.iter().filter(|x| x.1 < 0.0) {
            let round = shells
                .iter()
                .filter(|(_, w, c)| *w > -v && within(b, c))
                .min_by(|x, y| x.1.total_cmp(&y.1));
            if let Some((outer, ..)) = round {
                up[*r] = *outer;
            }
        }
    }
    let mut names: Vec<usize> = Vec::new();
    let of = (0..n)
        .map(|i| {
            let r = root(&mut up, i);
            names.iter().position(|x| *x == r).unwrap_or_else(|| {
                names.push(r);
                names.len() - 1
            })
        })
        .collect();
    Bodies {
        of,
        count: names.len(),
    }
}

/// Whether the triangles of `faces` close: each side is there once each way.
fn is_closed(brep: &Brep, faces: &[usize]) -> bool {
    let key = |v: &V| v.map(|x| (x * 1e4).round() as i64);
    let mut sides = std::collections::BTreeMap::<_, i64>::new();
    for f in faces.iter().filter_map(|f| brep.faces.get(*f)) {
        for t in &f.triangles {
            for (i, j) in [(0, 1), (1, 2), (2, 0)] {
                let (Some(a), Some(b)) = (f.vertices.get(t[i]), f.vertices.get(t[j])) else {
                    return false;
                };
                let (a, b) = (key(a), key(b));
                let way = if a < b { 1 } else { -1 };
                *sides.entry((a.min(b), a.max(b))).or_default() += way;
            }
        }
    }
    sides.iter().all(|((a, b), n)| *n == 0 || a == b)
}

/// The faces of the closed rooms of the part (CamCraftLabs#1644): a closed shell with its material outside, in a
/// larger one. Each side of each triangle must meet another one, so a gap in the mesh makes no room.
pub fn rooms(brep: &Brep) -> Vec<usize> {
    let all = shells(brep);
    let size = |r: usize| {
        let part = |f: usize| all.get(f) == Some(&r);
        (volume(brep, part), bbox(brep, part))
    };
    let is_root = |r: &usize| all[*r] == *r;
    let mut roots: Vec<usize> = (0..all.len()).filter(is_root).collect();
    if roots.len() < 2 {
        return Vec::new();
    }
    let sizes: Vec<(f64, Box3)> = roots.iter().map(|r| size(*r)).collect();
    roots.retain(|r| {
        let (v, b) = size(*r);
        let own: Vec<usize> = (0..all.len()).filter(|f| all[*f] == *r).collect();
        let is_in = v < 0.0 && sizes.iter().any(|(w, c)| *w > -v && within(&b, c));
        is_in && is_closed(brep, &own)
    });
    (0..all.len())
        .filter(|f| roots.contains(&all[*f]))
        .collect()
}

/// Body `k` alone, its faces numbered from 0, and the number each of them has in `brep`.
pub fn part(brep: &Brep, bodies: &Bodies, k: usize) -> (Brep, Vec<usize>) {
    let old: Vec<usize> = (0..brep.faces.len())
        .filter(|i| bodies.of.get(*i) == Some(&k))
        .collect();
    let mut out = Brep {
        volume: 0.0,
        faces: Vec::with_capacity(old.len()),
        edges: Vec::new(),
    };
    let mut new = vec![None; brep.faces.len()];
    for (i, o) in old.iter().enumerate() {
        if let Some(f) = brep.faces.get(*o) {
            let mut f = f.clone();
            f.id = i;
            out.faces.push(f);
            new[*o] = Some(i);
        }
    }
    for e in &brep.edges {
        let faces: Option<Vec<usize>> = e
            .faces
            .iter()
            .map(|f| new.get(*f).copied().flatten())
            .collect();
        if let Some(faces) = faces.filter(|f| !f.is_empty()) {
            let mut e = e.clone();
            e.faces = faces;
            out.edges.push(e);
        }
    }
    out.volume = volume(&out, |_| true);
    (out, old)
}

/// The body of `after` that `before` (one body) became when its volume changed to about `volume`:
/// a relief stays inside its body, so the box does not change.
pub fn same(before: &Brep, after: &Brep, volume: f64) -> Option<Brep> {
    let (all, size) = (bodies(after), before.bbox());
    (0..all.count)
        .map(|k| part(after, &all, k).0)
        .filter(|b| apart(&b.bbox(), &size) < 1e-2)
        .min_by(|x, y| {
            let off = |b: &Brep| (b.volume - volume).abs();
            off(x).total_cmp(&off(y))
        })
}

/// The name SolidCraft gives the body `part`, from its `inspect.measure` reply (or that of
/// `solidcraft-cli eval`): the one with the same box and, of several, the nearest volume.
pub fn name(measured: &Value, part: &Brep) -> Option<String> {
    let point = |v: Option<&Value>| -> Option<V> {
        let x: Vec<f64> = v?.as_array()?.iter().filter_map(Value::as_f64).collect();
        x.try_into().ok()
    };
    let size = part.bbox();
    let mut best: Option<(f64, String)> = None;
    for b in measured.get("bodies")?.as_array()? {
        let (Some(lo), Some(hi), Some(v), Some(name)) = (
            point(b.pointer("/bbox/min")),
            point(b.pointer("/bbox/max")),
            b.get("volume_mm3").and_then(Value::as_f64),
            b.get("name").and_then(Value::as_str),
        ) else {
            continue;
        };
        let off = (v - part.volume).abs();
        // The mesh of a round body lies inside its true box by the reader's deflection.
        if apart(&(lo, hi), &size) < 0.5 && best.as_ref().is_none_or(|(o, _)| off < *o) {
            best = Some((off, name.to_string()));
        }
    }
    best.map(|(_, name)| name)
}
