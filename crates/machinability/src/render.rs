//! Picture of a part with its findings marked: an SVG from the reader mesh (painter's algorithm,
//! flat shading). Faces named by a finding are coloured by severity; each finding has a numbered
//! dot at its point. Provenance: our own code; orthographic projection and the painter's algorithm
//! are textbook methods; colours are the Okabe-Ito set (Okabe and Ito 2008, colour-blind safe).
//! The background and the dot rings carry the classes `mv-bg` and `mv-ring`, so a page can give
//! them its theme colour (CamCraftLabs#270); alone, the picture is on white. `picture` draws any
//! scene (a mesh, its colours, lines and dots), so the mold page (CamCraftLabs#237) draws with it.

use crate::analysis::Analysis;
use crate::brep::Brep;
use crate::geom::{Mesh, V, add, cross, dot, scale, unit};
use crate::text::{one_or, t, tr};
use findings::Severity;
use std::collections::BTreeMap;
use std::fmt::Write;

pub(crate) const W: f64 = 640.0;
pub(crate) const H: f64 = 440.0;
const MARGIN: f64 = 28.0;

/// Where the viewer stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    /// From +X, -Y, +Z (the usual corner view).
    Iso,
    /// From -X, +Y, +Z: the other corner, to see what the first one hides.
    IsoBack,
    Top,
    Bottom,
    Front,
    Back,
    Left,
    Right,
}

impl View {
    pub fn parse(t: &str) -> Result<View, String> {
        Ok(match t.trim().to_ascii_lowercase().as_str() {
            "iso" => View::Iso,
            "iso-back" => View::IsoBack,
            "top" => View::Top,
            "bottom" => View::Bottom,
            "front" => View::Front,
            "back" => View::Back,
            "left" => View::Left,
            "right" => View::Right,
            other => {
                return Err(tr!("view.unknown", view = other));
            }
        })
    }

    /// The name of the view in the description of a picture.
    pub fn name(self) -> &'static str {
        t(match self {
            View::Iso => "view.iso",
            View::IsoBack => "view.iso_back",
            View::Top => "view.top",
            View::Bottom => "view.bottom",
            View::Front => "view.front",
            View::Back => "view.back",
            View::Left => "view.left",
            View::Right => "view.right",
        })
    }

    /// Direction from the part to the viewer, and the direction that points up on the screen.
    pub(crate) fn axes(self) -> (V, V) {
        let z = [0.0, 0.0, 1.0];
        match self {
            View::Iso => ([1.0, -1.0, 1.0], z),
            View::IsoBack => ([-1.0, 1.0, 1.0], z),
            View::Top => ([0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
            View::Bottom => ([0.0, 0.0, -1.0], [0.0, -1.0, 0.0]),
            View::Front => ([0.0, -1.0, 0.0], z),
            View::Back => ([0.0, 1.0, 0.0], z),
            View::Left => ([-1.0, 0.0, 0.0], z),
            View::Right => ([1.0, 0.0, 0.0], z),
        }
    }
}

/// The colour of a severity (Okabe-Ito: reddish purple, vermillion, orange, blue).
pub fn colour(s: Severity) -> (u8, u8, u8) {
    match s {
        Severity::Unsafe => (204, 121, 167),
        Severity::WillFail => (213, 94, 0),
        Severity::Costly => (230, 159, 0),
        Severity::Note => (0, 114, 178),
    }
}

/// The colour of the number on a dot of `s`: black, or white on the dark blue of a note, so the
/// number keeps at least 4.5:1 against the dot (WCAG AA, CamCraftLabs#270; tests/render.rs
/// measures it).
pub fn number_colour(s: Severity) -> (u8, u8, u8) {
    match s {
        Severity::Note => (255, 255, 255),
        _ => (0, 0, 0),
    }
}

pub fn hex(c: (u8, u8, u8)) -> String {
    format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2)
}

pub(crate) struct Camera {
    pub(crate) w: V,
    pub(crate) r: V,
    pub(crate) u: V,
    min: [f64; 2],
    k: f64,
    off: [f64; 2],
}

impl Camera {
    pub(crate) fn new(view: View, mesh: &Mesh) -> Camera {
        Camera::fit(view, mesh.tris.iter().flat_map(|t| [t.a, t.b, t.c]))
    }

    /// The camera that fits `points` into the picture.
    pub(crate) fn fit(view: View, points: impl Iterator<Item = V>) -> Camera {
        let (w, up) = view.axes();
        let w = unit(w);
        let r = unit(cross(up, w));
        let u = cross(w, r);
        let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
        for p in points {
            for (i, d) in [dot(p, r), -dot(p, u)].into_iter().enumerate() {
                lo[i] = lo[i].min(d);
                hi[i] = hi[i].max(d);
            }
        }
        let (sx, sy) = ((hi[0] - lo[0]).max(1e-9), (hi[1] - lo[1]).max(1e-9));
        let k = ((W - 2.0 * MARGIN) / sx).min((H - 2.0 * MARGIN) / sy);
        let off = [(W - sx * k) / 2.0, (H - sy * k) / 2.0];
        Camera {
            w,
            r,
            u,
            min: lo,
            k,
            off,
        }
    }

    pub(crate) fn project(&self, p: V) -> (f64, f64) {
        (
            (dot(p, self.r) - self.min[0]) * self.k + self.off[0],
            (-dot(p, self.u) - self.min[1]) * self.k + self.off[1],
        )
    }
}

/// The SVG picture of `a` on `brep` as seen from `view`.
pub fn svg(brep: &Brep, a: &Analysis, view: View) -> String {
    svg_of(brep, a, view, |_| true)
}

/// [`svg`] with the marks of the findings that `shown` takes, by their number in the report.
pub(crate) fn svg_of(
    brep: &Brep,
    a: &Analysis,
    view: View,
    shown: impl Fn(usize) -> bool,
) -> String {
    let mesh = Mesh::from_brep(brep);
    // The most serious severity of each marked face.
    let mut face_sev: BTreeMap<usize, Severity> = BTreeMap::new();
    let marks = a.marks.iter().zip(&a.report.findings).enumerate();
    let marks: Vec<_> = marks.filter(|(i, _)| shown(*i)).map(|(_, m)| m).collect();
    for (m, f) in &marks {
        for &id in &m.faces {
            let e = face_sev.entry(id).or_insert(f.severity);
            *e = (*e).min(f.severity);
        }
    }
    let colours = face_sev.into_iter().map(|(k, s)| (k, colour(s))).collect();
    let dots: Vec<Dot> = marks
        .iter()
        .map(|(m, f)| Dot {
            at: m.at,
            number: m.group + 1,
            severity: f.severity,
            title: format!("{} {}: {}", m.group + 1, f.rule_id, f.what),
        })
        .collect();
    let n = dots.len();
    let label = tr!(
        one_or(n, "picture.part.one", "picture.part.other"),
        file = a.file,
        view = view.name(),
        n = n
    );
    picture(
        &Scene {
            mesh: &mesh,
            colours,
            dots,
            lines: Vec::new(),
            label,
        },
        view,
    )
}

/// One numbered dot of a picture: its point, its number, its severity (the dot's colour) and the
/// text shown when the pointer rests on it.
#[derive(Debug, Clone)]
pub struct Dot {
    pub at: V,
    pub number: usize,
    pub severity: Severity,
    pub title: String,
}

/// What a picture draws, for any tool (machinability, mold): a mesh whose triangles take the
/// colour of their `face` in `colours` (grey when it has none), straight lines over it (class
/// `mv-line`, for edges of see-through solids) and numbered dots on top. `label` is read aloud.
#[derive(Debug, Clone)]
pub struct Scene<'a> {
    pub mesh: &'a Mesh,
    pub colours: BTreeMap<usize, (u8, u8, u8)>,
    pub dots: Vec<Dot>,
    pub lines: Vec<(V, V)>,
    pub label: String,
}

/// The SVG picture of a scene as seen from `view`: flat shading, painter's algorithm.
pub fn picture(scene: &Scene, view: View) -> String {
    let mesh = scene.mesh;
    let ends = scene.lines.iter().flat_map(|&(p, q)| [p, q]);
    let cam = Camera::fit(
        view,
        mesh.tris.iter().flat_map(|t| [t.a, t.b, t.c]).chain(ends),
    );
    let light = unit(add(cam.w, add(scale(cam.u, 0.7), scale(cam.r, -0.5))));
    // Far triangles first.
    let mut tris: Vec<_> = mesh
        .tris
        .iter()
        .filter(|t| dot(t.n, cam.w) > 1e-6)
        .map(|t| (dot(scale(add(add(t.a, t.b), t.c), 1.0 / 3.0), cam.w), t))
        .collect();
    tris.sort_by(|x, y| x.0.total_cmp(&y.0));
    let label = esc(&scene.label);
    let mut s = String::new();
    let _ = writeln!(
        s,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}" width="{W}" height="{H}" role="img" aria-label="{label}">"##
    );
    let _ = writeln!(
        s,
        r##"<rect class="mv-bg" width="{W}" height="{H}" fill="#ffffff"/>"##
    );
    for (_, t) in tris {
        let lam = dot(t.n, light).max(0.0);
        let (r, g, b) = match scene.colours.get(&t.face) {
            Some(&c) => {
                let f = 0.65 + 0.35 * lam;
                (
                    (f64::from(c.0) * f) as u8,
                    (f64::from(c.1) * f) as u8,
                    (f64::from(c.2) * f) as u8,
                )
            }
            None => {
                let v = (150.0 + 85.0 * lam) as u8;
                (v, v, v)
            }
        };
        let col = hex((r, g, b));
        let p: Vec<(f64, f64)> = [t.a, t.b, t.c].iter().map(|&q| cam.project(q)).collect();
        let _ = writeln!(
            s,
            r##"<polygon points="{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}" fill="{col}" stroke="{col}" stroke-width="0.4"/>"##,
            p[0].0, p[0].1, p[1].0, p[1].1, p[2].0, p[2].1
        );
    }
    for &(p, q) in &scene.lines {
        let ((x1, y1), (x2, y2)) = (cam.project(p), cam.project(q));
        let _ = writeln!(
            s,
            r##"<line class="mv-line" x1="{x1:.1}" y1="{y1:.1}" x2="{x2:.1}" y2="{y2:.1}" stroke="#333333" stroke-width="1.2"/>"##
        );
    }
    // Each dot carries the number of its problem (group), the number of its card.
    for d in &scene.dots {
        let (x, y) = cam.project(d.at);
        let n = d.number;
        let title = esc(&d.title);
        let fill = hex(colour(d.severity));
        let ink = hex(number_colour(d.severity));
        let ty = y + 4.0;
        let _ = writeln!(
            s,
            r##"<g><title>{title}</title><circle cx="{x:.1}" cy="{y:.1}" r="10" fill="{fill}" stroke="#ffffff" stroke-width="2" class="mv-ring"/><text class="mv-num" x="{x:.1}" y="{ty:.1}" font-family="sans-serif" font-size="11" font-weight="bold" text-anchor="middle" fill="{ink}">{n}</text></g>"##
        );
    }
    s.push_str("</svg>\n");
    s
}

/// Escapes text for XML and HTML.
pub fn esc(t: &str) -> String {
    t.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
