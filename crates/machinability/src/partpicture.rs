//! The picture of a part for the saved report of both plugins (CamCraftLabs#1415): the whole part
//! from the usual corner, grey, with the faces of the first step in blue. No dots and no numbers.
//! Provenance: our own drawing on render.rs.

use crate::brep::Brep;
use crate::geom::{Mesh, Tri, add, dot, len, scale, sub};
use crate::render::{Scene, View, picture};
use std::collections::BTreeMap;

/// The part, and the faces of the step: far apart in lightness, so they differ on grey paper too.
const PART: (u8, u8, u8) = (178, 184, 194);
const STEP: (u8, u8, u8) = (48, 84, 140);
/// The most triangles of a picture (our own limit): one is about 110 bytes of the page, and a
/// page of more than about 1 MB is slow on a phone.
const MOST: usize = 10_000;

/// The triangles, cut in halves until no side is longer than `most`: the picture sorts whole
/// triangles by depth, and a long one would let a pocket behind it show through.
pub(crate) fn cut(tris: impl Iterator<Item = Tri>, most: f64) -> Vec<Tri> {
    let mut open: Vec<Tri> = tris.collect();
    let mut done = Vec::new();
    while let Some(t) = open.pop() {
        let (ab, bc, ca) = (len(sub(t.a, t.b)), len(sub(t.b, t.c)), len(sub(t.c, t.a)));
        let (a, b, c) = if ab >= bc && ab >= ca {
            (t.a, t.b, t.c)
        } else if bc >= ca {
            (t.b, t.c, t.a)
        } else {
            (t.c, t.a, t.b)
        };
        if ab.max(bc).max(ca) <= most {
            done.push(t);
            continue;
        }
        let m = scale(add(a, b), 0.5);
        open.push(Tri { a, b: m, c, ..t });
        open.push(Tri { a: m, b, c, ..t });
    }
    done
}

/// The part with `faces` in blue, as SVG whose description is `label`; none for a part with so
/// many triangles that the page would be too large.
pub fn svg(brep: &Brep, faces: &[usize], label: &str) -> Option<String> {
    let mesh = Mesh::from_brep(brep);
    let (eye, _) = View::Iso.axes();
    // The back of a closed part is never seen.
    let seen: Vec<Tri> = mesh
        .tris
        .into_iter()
        .filter(|t| dot(t.n, eye) > 0.0)
        .collect();
    if seen.is_empty() || seen.len() > MOST {
        return None;
    }
    let (lo, hi) = brep.bbox();
    let size = (0..3).map(|k| hi[k] - lo[k]).fold(1.0, f64::max);
    let tris = cut(seen.into_iter(), size / 8.0);
    if tris.len() > MOST {
        return None;
    }
    let mesh = Mesh {
        tris,
        ..Mesh::default()
    };
    let colour = |id: usize| if faces.contains(&id) { STEP } else { PART };
    let colours: BTreeMap<_, _> = brep.faces.iter().map(|f| (f.id, colour(f.id))).collect();
    let scene = Scene {
        mesh: &mesh,
        colours,
        dots: Vec::new(),
        lines: Vec::new(),
        label: label.to_string(),
    };
    Some(picture(&scene, View::Iso))
}
