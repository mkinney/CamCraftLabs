//! A bent strip (CamCraftLabs#1296): one thickness nearly everywhere, joined by round bends. The
//! flat piece is found by unrolling one skin of the sheet: each flat leg keeps its size, and each
//! bend counts as its angle times the radius of the neutral axis.
//! Provenance: our own geometry. The bend allowance is plain arc length, angle x (R + k x t); k and
//! the least radii are from the pages named in data/machinability/other-ways.json.

use super::{OtherWay, Table, r3};
use crate::access::Access;
use crate::brep::{Brep, Face};
use crate::checks::waste::{hull, rect_sides};
use crate::geom::{Mesh, V, add, cross, dot, len, scale, sub, unit};
use crate::material::Material;
use crate::sheet::{self, Sheet, cylinder, neighbours, off_axis, wall_pieces};
use crate::sheet_bend;
use crate::sheet_flat::bend_at;
use crate::text::{f1, f2, t, tr};
use std::f64::consts::TAU;

/// The advice takes a thicker strip than MACH-SHEET-PART does: up to this share of the middle size
/// of the part's box. Our own number.
const THIN: f64 = 0.25;
/// Two surfaces touch within this, in mm.
const ON: f64 = 0.02;
/// The unrolled skin is at least this share of the whole surface, or a leg was missed: one of the
/// two skins of a sheet is nearly half of it. Our own number.
const SKIN: f64 = 0.35;
/// Slack in mm on a thickness step and on a radius, for the rounding of a STEP file.
const SLACK: f64 = 0.01;

/// The bent strip, when the part is one and each of its bends is round.
pub fn find(
    brep: &Brep,
    mesh: &Mesh,
    acc: &Access,
    material: (&str, &Material),
    table: &Table,
) -> Option<OtherWay> {
    let sh = sheet::detect_thin(brep, mesh, acc, THIN)?;
    if sh.bends.is_empty() || !sh.sharp.is_empty() {
        return None;
    }
    let size = flat_size(brep, &sh, table.neutral_axis.k);
    let what = match size {
        Some([thick, w, l]) => {
            tr!("way.bend.what", t = f1(thick), w = f1(w), l = f1(l))
        }
        None => tr!("way.bend.what_sheet", t = f1(sh.thickness)),
    };
    let mut detail = Vec::new();
    let mut sources = Vec::new();
    if size.is_some() {
        detail.push(tr!("way.bend.flat", k = table.neutral_axis.k));
        sources.push(table.neutral_axis.source.clone());
    }
    let (radius, source) = radius(brep, &sh, material, table)?;
    detail.push(radius);
    sources.extend(source);
    detail.push(t("way.bend.grain").into());
    let cost = t("way.bend.cost").to_string();
    let mut way = OtherWay::new("bend", what, &detail, cost, &["press", "vise"]);
    way.faces = sh.bends.iter().flat_map(|&(a, b)| [a, b]).collect();
    way.faces.sort_unstable();
    way.faces.dedup();
    way.size = size.map(|s| s.map(r3));
    way.sources = sources;
    Some(way)
}

/// The tightest bend against the least radius of the material, and the source of that number.
fn radius(
    brep: &Brep,
    sh: &Sheet,
    (id, m): (&str, &Material),
    table: &Table,
) -> Option<(String, Option<String>)> {
    let inner = sh.bends.iter().filter_map(|b| brep.faces.get(b.0)?.radius);
    let r = inner.fold(f64::MAX, f64::min);
    let t = sh.thickness;
    let own = sheet_bend::row(m, t).map(|k| (k.across, m.bend_source.clone()));
    let listed = || {
        let rows = table.bend_radius.rows.get(id)?;
        let row = rows.iter().find(|x| t <= x.up_to + SLACK)?;
        Some((row.k, Some(table.bend_radius.source.clone())))
    };
    let Some((k, source)) = own.or_else(listed) else {
        let text = tr!("way.bend.radius.unknown", r = f2(r), material = m.name);
        return Some((text, None));
    };
    let (r2, least) = (f2(r), f2(k * t));
    let text = if r + SLACK < k * t {
        tr!(
            "way.bend.radius.small",
            r = r2,
            material = m.name,
            least = least
        )
    } else {
        tr!(
            "way.bend.radius.good",
            r = r2,
            material = m.name,
            least = least
        )
    };
    Some((text, source))
}

/// A piece of the skin laid flat: a point `p` of it lies at `f`, and the directions `a` (along the
/// bends that lead here) and `d` (away from them) lie along `a2` and `d2`.
#[derive(Clone, Copy)]
struct Laid {
    p: V,
    a: V,
    d: V,
    f: [f64; 2],
    a2: [f64; 2],
    d2: [f64; 2],
    round: Option<Roll>,
}

/// A bend that starts at the point `p` of its [`Laid`].
#[derive(Clone, Copy)]
struct Roll {
    /// On the axis, beside `p`.
    centre: V,
    /// From the axis to `p`.
    out: V,
    /// The radius of the skin that is unrolled.
    radius: f64,
    /// The radius at which the length is counted.
    neutral: f64,
}

impl Laid {
    /// The angle from the start of the bend to `q`.
    fn turn(&self, r: &Roll, q: V) -> f64 {
        let v = sub(q, r.centre);
        let turn = dot(v, self.d).atan2(dot(v, r.out));
        if turn < -0.02 { turn + TAU } else { turn }
    }

    /// Where the point `q` of this piece lies in the flat.
    fn flat(&self, q: V) -> [f64; 2] {
        let v = sub(q, self.p);
        let along = dot(v, self.a);
        let away = match &self.round {
            Some(r) => self.turn(r, q) * r.neutral,
            None => dot(v, self.d),
        };
        [0, 1].map(|i| self.f[i] + self.a2[i] * along + self.d2[i] * away)
    }

    /// The direction in which the skin runs at the point `q`.
    fn heading(&self, q: V) -> V {
        match &self.round {
            Some(r) => {
                let (s, c) = self.turn(r, q).sin_cos();
                add(scale(r.out, -s), scale(self.d, c))
            }
            None => self.d,
        }
    }
}

/// The bend cylinder `f` as a roll: a point on the axis, the axis, the radius and the neutral one.
fn roll(brep: &Brep, sh: &Sheet, f: &Face, k: f64) -> Option<(V, V, f64, f64)> {
    let inside = bend_at(brep, sh, f)?.radius;
    let (o, a, r, _) = cylinder(f)?;
    Some((o, a, r, inside + k * sh.thickness))
}

/// The bend face `f` and the faces of the same cylinder joined to it.
fn round_pieces(brep: &Brep, f: &Face) -> Vec<usize> {
    let Some((o, a, r, hollow)) = cylinder(f) else {
        return vec![f.id];
    };
    let same = |g: &Face| {
        cylinder(g).is_some_and(|(o2, a2, r2, h2)| {
            h2 == hollow
                && dot(a, a2).abs() > 0.999
                && (r - r2).abs() < ON
                && off_axis(o2, o, a) < ON
        })
    };
    let mut out = vec![f.id];
    loop {
        let next = neighbours(brep, &out).into_iter();
        let more: Vec<usize> = next
            .filter(|&i| brep.faces.get(i).is_some_and(same))
            .collect();
        if more.is_empty() {
            return out;
        }
        out.extend(more);
    }
}

/// The flat plane face `g` that starts where the bend `from` ends.
fn to_plane(from: &Laid, g: &Face) -> Option<Laid> {
    let r = from.round.as_ref()?;
    let (n, o) = (unit(g.normal), g.origin?);
    let gap = dot(sub(r.centre, o), n);
    if dot(n, from.a).abs() > 1e-3 || (gap.abs() - r.radius).abs() > ON {
        return None;
    }
    let p = sub(r.centre, scale(n, gap));
    Some(Laid {
        p,
        d: from.heading(p),
        f: from.flat(p),
        round: None,
        ..*from
    })
}

/// The bend face `g` (its pieces are `faces`) that starts where `from` ends.
fn to_roll(
    brep: &Brep,
    sh: &Sheet,
    k: f64,
    from: &Laid,
    g: &Face,
    faces: &[usize],
) -> Option<Laid> {
    let (o, axis, radius, neutral) = roll(brep, sh, g, k)?;
    let centre = |p: V| add(o, scale(axis, dot(sub(p, o), axis)));
    if let Some(r) = &from.round {
        // From one bend straight into the next: the two cylinders touch on a line.
        let v = sub(centre(r.centre), r.centre);
        let side = [1.0, -1.0].map(|s| add(r.centre, scale(unit(v), s * r.radius)));
        let c = centre(r.centre);
        let p = side
            .into_iter()
            .find(|p| (len(sub(*p, c)) - radius).abs() < ON)?;
        if dot(axis, from.a).abs() < 0.999 || len(v) < ON {
            return None;
        }
        let out = unit(sub(p, c));
        let round = Some(Roll {
            centre: c,
            out,
            radius,
            neutral,
        });
        return Some(Laid {
            p,
            d: from.heading(p),
            f: from.flat(p),
            round,
            ..*from
        });
    }
    // The line where the flat leg touches the cylinder. The skin runs from it to the side where
    // the bend's own points are.
    let n = unit(cross(from.a, from.d));
    let gap = dot(sub(o, from.p), n);
    if dot(n, axis).abs() > 1e-3 || (gap.abs() - radius).abs() > ON {
        return None;
    }
    let p = sub(o, scale(n, gap));
    let d = unit(cross(n, axis));
    let points = faces.iter().filter_map(|&i| brep.faces.get(i));
    let points = points.flat_map(|f| f.vertices.iter());
    let lean: f64 = points.map(|q| dot(sub(*q, p), d)).sum();
    let d = if lean < 0.0 { scale(d, -1.0) } else { d };
    let f = from.flat(p);
    let toward = |v: V| {
        let q = from.flat(add(p, v));
        [q[0] - f[0], q[1] - f[1]]
    };
    Some(Laid {
        p,
        a: axis,
        d,
        f,
        a2: toward(axis),
        d2: toward(d),
        round: Some(Roll {
            centre: o,
            out: unit(sub(p, o)),
            radius,
            neutral,
        }),
    })
}

/// Thickness, width and length of the flat piece in mm: one skin of the sheet unrolled, with the
/// neutral axis `k` thicknesses from the inside of each bend, and the least rectangle round it.
/// None when the unrolling does not reach the whole sheet.
pub fn flat_size(brep: &Brep, sh: &Sheet, k: f64) -> Option<[f64; 3]> {
    let bent = |f: &Face| bend_at(brep, sh, f).is_some();
    let ids: Vec<usize> = brep
        .faces
        .iter()
        .filter(|f| bent(f))
        .map(|f| f.id)
        .collect();
    let first = neighbours(brep, &ids)
        .into_iter()
        .filter_map(|i| brep.faces.get(i))
        .filter(|f| f.kind == "plane" && f.origin.is_some())
        .max_by(|a, b| a.area.total_cmp(&b.area))?;
    let n = unit(first.normal);
    let edge = if n[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let a = unit(cross(n, edge));
    let start = Laid {
        p: first.origin?,
        a,
        d: cross(n, a),
        f: [0.0, 0.0],
        a2: [1.0, 0.0],
        d2: [0.0, 1.0],
        round: None,
    };
    let mut seen = wall_pieces(brep, first);
    let mut open = vec![(start, seen.clone())];
    let mut points: Vec<(f64, f64)> = Vec::new();
    let mut area = 0.0;
    while let Some((laid, faces)) = open.pop() {
        for f in faces.iter().filter_map(|&i| brep.faces.get(i)) {
            area += f.area;
            points.extend(
                f.vertices
                    .iter()
                    .map(|q| laid.flat(*q))
                    .map(|q| (q[0], q[1])),
            );
        }
        for g in neighbours(brep, &faces) {
            let Some(g) = brep.faces.get(g).filter(|g| !seen.contains(&g.id)) else {
                continue;
            };
            let (next, pieces) = if bent(g) {
                let pieces = round_pieces(brep, g);
                (to_roll(brep, sh, k, &laid, g, &pieces), pieces)
            } else if g.kind == "plane" {
                (to_plane(&laid, g), wall_pieces(brep, g))
            } else {
                continue;
            };
            if let Some(next) = next {
                seen.extend(&pieces);
                open.push((next, pieces));
            }
        }
    }
    let total: f64 = brep.faces.iter().map(|f| f.area).sum();
    if area < SKIN * total {
        return None;
    }
    let [w, l] = rect_sides(&hull(&points))?;
    Some([sh.thickness, w, l])
}
