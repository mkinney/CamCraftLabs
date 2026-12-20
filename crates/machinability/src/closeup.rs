//! Close-up picture of one finding (CamCraftLabs#269): the picture of render.rs, seen from the side
//! that shows the most of the finding's faces and zoomed to them. The faces are drawn last, in the
//! colour of the finding's severity, so that they show even where other material hides them (an
//! undercut); the rest of the part is grey. A finding that marks no face shows the whole part.
//! Provenance: our own code; the orthographic projection and painter's algorithm of render.rs.

use crate::analysis::Analysis;
use crate::geom::{Mesh, Tri, add, dot, scale, unit};
use crate::render::{Camera, View, colour, esc, hex};
use crate::text::{one_or, tr};
use findings::Finding;
use std::collections::BTreeSet;
use std::fmt::Write;

/// Size of the close-up on a page, in pixels.
pub const WIDTH: f64 = 240.0;
pub const HEIGHT: f64 = 180.0;

/// The views that a close-up may take.
const VIEWS: [View; 8] = [
    View::Iso,
    View::IsoBack,
    View::Top,
    View::Front,
    View::Back,
    View::Left,
    View::Right,
    View::Bottom,
];

/// The view that sees the largest area of `faces` turned to it (the first one on a tie).
pub fn best_view(mesh: &Mesh, faces: &BTreeSet<usize>) -> View {
    let mut best = (View::Iso, 0.0);
    for v in VIEWS {
        let w = unit(v.axes().0);
        let seen: f64 = mesh
            .tris
            .iter()
            .filter(|t| faces.contains(&t.face))
            .map(|t| t.area * dot(t.n, w).max(0.0))
            .sum();
        if seen > best.1 * (1.0 + 1e-9) + 1e-12 {
            best = (v, seen);
        }
    }
    best.0
}

/// Screen box (x0, y0, x1, y1) of some triangles; None when there are none.
fn bounds<'a>(cam: &Camera, tris: impl Iterator<Item = &'a Tri>) -> Option<[f64; 4]> {
    let mut b: Option<[f64; 4]> = None;
    for t in tris {
        for p in [t.a, t.b, t.c] {
            let (x, y) = cam.project(p);
            let o = b.get_or_insert([x, y, x, y]);
            *o = [o[0].min(x), o[1].min(y), o[2].max(x), o[3].max(y)];
        }
    }
    b
}

/// The region of the screen that the close-up shows: the marked faces with room around them,
/// at least a sixth of the part, in the shape of the picture.
fn region(all: [f64; 4], marked: Option<[f64; 4]>) -> [f64; 4] {
    let aspect = WIDTH / HEIGHT;
    let (box_, grow, least) = match marked {
        Some(m) => {
            let part = (all[2] - all[0]).max((all[3] - all[1]) * aspect);
            (m, 1.5, part / 6.0)
        }
        None => (all, 1.1, 0.0),
    };
    let (cx, cy) = ((box_[0] + box_[2]) / 2.0, (box_[1] + box_[3]) / 2.0);
    let w = ((box_[2] - box_[0]) * grow)
        .max((box_[3] - box_[1]) * grow * aspect)
        .max(least)
        .max(1e-6);
    let h = w / aspect;
    [cx - w / 2.0, cy - h / 2.0, w, h]
}

fn shade(c: (u8, u8, u8), f: f64) -> String {
    let k = |x: u8| (f64::from(x) * f) as u8;
    hex((k(c.0), k(c.1), k(c.2)))
}

/// The close-up SVG of finding `i` of `a` (an empty string when there is no such finding).
/// `mesh` is `Mesh::from_brep` of the analyzed part.
pub fn svg(mesh: &Mesh, a: &Analysis, i: usize) -> String {
    of_places(mesh, a, &[i], i + 1)
}

/// The close-up SVG of one problem found in several places (CamCraftLabs#263): the faces of all
/// the findings `places` (indexes in `a.report.findings`), labelled as card `number`. The first
/// place gives the rule and the colour; an empty string when it is not a finding of `a`.
pub fn of_places(mesh: &Mesh, a: &Analysis, places: &[usize], number: usize) -> String {
    let Some(f) = places.first().and_then(|&i| a.report.findings.get(i)) else {
        return String::new();
    };
    let faces: BTreeSet<usize> = places
        .iter()
        .filter_map(|&i| a.marks.get(i))
        .flat_map(|m| m.faces.iter().copied())
        .collect();
    of_faces(mesh, f, &faces, number)
}

/// The close-up SVG of finding `f` that marks `faces`, labelled as card `number`. The mold check
/// (CamCraftLabs#428) draws its close-ups with it.
pub fn of_faces(mesh: &Mesh, f: &Finding, faces: &BTreeSet<usize>, number: usize) -> String {
    let view = if faces.is_empty() {
        View::Iso
    } else {
        best_view(mesh, faces)
    };
    let cam = Camera::new(view, mesh);
    let all = bounds(&cam, mesh.tris.iter()).unwrap_or([0.0, 0.0, 1.0, 1.0]);
    let marked = bounds(&cam, mesh.tris.iter().filter(|t| faces.contains(&t.face)));
    let [x0, y0, vw, vh] = region(all, marked);
    let inside = |t: &Tri| {
        bounds(&cam, std::iter::once(t))
            .is_some_and(|b| b[2] >= x0 && b[0] <= x0 + vw && b[3] >= y0 && b[1] <= y0 + vh)
    };
    let depth = |t: &Tri| dot(scale(add(add(t.a, t.b), t.c), 1.0 / 3.0), cam.w);
    let light = unit(add(cam.w, add(scale(cam.u, 0.7), scale(cam.r, -0.5))));
    // The rest of the part: faces turned to the viewer, far first.
    let mut rest: Vec<&Tri> = mesh
        .tris
        .iter()
        .filter(|t| !faces.contains(&t.face) && dot(t.n, cam.w) > 1e-6 && inside(t))
        .collect();
    rest.sort_by(|p, q| depth(p).total_cmp(&depth(q)));
    // The finding's faces, both sides, far first, on top of the rest.
    let mut hit: Vec<&Tri> = mesh
        .tris
        .iter()
        .filter(|t| faces.contains(&t.face) && inside(t))
        .collect();
    hit.sort_by(|p, q| depth(p).total_cmp(&depth(q)));

    let label = esc(&tr!(
        one_or(faces.len(), "picture.closeup.one", "picture.closeup.other"),
        number = number,
        rule = f.rule_id,
        n = faces.len(),
        view = view.name()
    ));
    let sw = 0.5 * vw / WIDTH;
    let mut s = String::new();
    let _ = writeln!(
        s,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{x0:.2} {y0:.2} {vw:.2} {vh:.2}" width="{WIDTH}" height="{HEIGHT}" role="img" aria-label="{label}">"##
    );
    let _ = writeln!(
        s,
        r##"<rect x="{x0:.2}" y="{y0:.2}" width="{vw:.2}" height="{vh:.2}" fill="#ffffff"/>"##
    );
    let sev = colour(f.severity);
    for (t, marked) in rest
        .into_iter()
        .map(|t| (t, false))
        .chain(hit.into_iter().map(|t| (t, true)))
    {
        let lam = dot(t.n, light).abs();
        let col = if marked {
            shade(sev, 0.7 + 0.3 * lam)
        } else {
            shade((215, 215, 215), 0.75 + 0.25 * lam)
        };
        let p: Vec<(f64, f64)> = [t.a, t.b, t.c].iter().map(|&q| cam.project(q)).collect();
        let _ = writeln!(
            s,
            r##"<polygon points="{:.2},{:.2} {:.2},{:.2} {:.2},{:.2}" fill="{col}" stroke="{col}" stroke-width="{sw:.3}"/>"##,
            p[0].0, p[0].1, p[1].0, p[1].1, p[2].0, p[2].1
        );
    }
    s.push_str("</svg>\n");
    s
}
