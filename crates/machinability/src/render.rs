//! Picture of a part with its findings marked: an SVG from the reader mesh (painter's algorithm,
//! flat shading). Faces named by a finding are coloured by severity; each finding has a numbered
//! dot at its point. Provenance: our own code; orthographic projection and the painter's algorithm
//! are textbook methods; colours are the Okabe-Ito set (Okabe and Ito 2008, colour-blind safe).
//! The background and the dot rings carry the classes `mv-bg` and `mv-ring`, so a page can give
//! them its theme colour (CamCraftLabs#270); alone, the picture is on white.

use crate::analysis::Analysis;
use crate::brep::Brep;
use crate::geom::{Mesh, V, add, cross, dot, scale, unit};
use findings::Severity;
use std::collections::BTreeMap;
use std::fmt::Write;

const W: f64 = 640.0;
const H: f64 = 440.0;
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
                return Err(format!(
                    "view '{other}': use iso, iso-back, top, bottom, front, back, left or right"
                ));
            }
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
        let (w, up) = view.axes();
        let w = unit(w);
        let r = unit(cross(up, w));
        let u = cross(w, r);
        let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
        for t in &mesh.tris {
            for p in [t.a, t.b, t.c] {
                for (i, d) in [dot(p, r), -dot(p, u)].into_iter().enumerate() {
                    lo[i] = lo[i].min(d);
                    hi[i] = hi[i].max(d);
                }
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
    let mesh = Mesh::from_brep(brep);
    let cam = Camera::new(view, &mesh);
    // The most serious severity of each marked face.
    let mut face_sev: BTreeMap<usize, Severity> = BTreeMap::new();
    for (m, f) in a.marks.iter().zip(&a.report.findings) {
        for &id in &m.faces {
            let e = face_sev.entry(id).or_insert(f.severity);
            *e = (*e).min(f.severity);
        }
    }
    let light = unit(add(cam.w, add(scale(cam.u, 0.7), scale(cam.r, -0.5))));
    // Far triangles first.
    let mut tris: Vec<_> = mesh
        .tris
        .iter()
        .filter(|t| dot(t.n, cam.w) > 1e-6)
        .map(|t| (dot(scale(add(add(t.a, t.b), t.c), 1.0 / 3.0), cam.w), t))
        .collect();
    tris.sort_by(|x, y| x.0.total_cmp(&y.0));
    let label = esc(&format!(
        "{} seen from the {:?} view, {} finding(s) marked",
        a.file,
        view,
        a.report.findings.len()
    ));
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
        let (r, g, b) = match face_sev.get(&t.face) {
            Some(&sev) => {
                let c = colour(sev);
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
    // Each dot carries the number of its problem (group), the number of its card.
    for (m, f) in a.marks.iter().zip(&a.report.findings) {
        let (x, y) = cam.project(m.at);
        let n = m.group + 1;
        let title = esc(&format!("{n} {}: {}", f.rule_id, f.what));
        let fill = hex(colour(f.severity));
        let ink = hex(number_colour(f.severity));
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
