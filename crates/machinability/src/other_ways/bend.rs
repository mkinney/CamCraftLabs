//! A bent strip (CamCraftLabs#1296): one thickness nearly everywhere, joined by round bends. The
//! size of the flat piece is from unroll.rs. "Do not mill it" is said only where a table gives a
//! radius for this thickness; above its last row the text warns or asks instead.
//! Provenance: our own geometry; the least radii are from the pages named in
//! data/machinability/other-ways.json and materials.json.

use super::unroll::Skin;
use super::{OtherWay, Table, r3};
use crate::brep::Brep;
use crate::material::Material;
use crate::sheet::Sheet;
use crate::sheet_bend;
use crate::text::{f1, f2, t, tr};

/// The advice takes a thicker strip than MACH-SHEET-PART does: up to this share of the middle size
/// of the part's box. Our own number.
pub const THIN: f64 = 0.25;
/// Slack in mm on a thickness step and on a radius, for the rounding of a STEP file.
const SLACK: f64 = 0.01;

/// The bent strip, when the part is one and each of its bends is round. A frame or a tube is none:
/// bending alone does not close a ring.
pub fn find(
    brep: &Brep,
    (sh, skin): (&Sheet, Skin),
    material: (&str, &Material),
    table: &Table,
) -> Option<OtherWay> {
    if !sh.sharp.is_empty() || skin == Skin::Closed {
        return None;
    }
    let inner = sh.bends.iter().filter_map(|b| brep.faces.get(b.0)?.radius);
    let r = inner.fold(f64::MAX, f64::min);
    let radius = radius(r, sh.thickness, material, table);
    let thick = f1(sh.thickness);
    let (mut detail, mut sources, mut size) = (Vec::new(), Vec::new(), None);
    let mut tools: &[&str] = &["press", "vise"];
    let what = match skin {
        Skin::Curved => {
            tools = &[];
            tr!("way.roll.what", t = thick, r = f2(r))
        }
        Skin::Flat([_, w, l]) => {
            size = Some([sh.thickness, w, l].map(r3));
            detail.push(tr!("way.bend.flat", k = table.neutral_axis.k));
            sources.push(table.neutral_axis.source.clone());
            if radius.known {
                tr!("way.bend.what", t = thick, w = f1(w), l = f1(l))
            } else {
                tr!("way.bend.what_maybe", t = thick, w = f1(w), l = f1(l))
            }
        }
        _ if radius.known => tr!("way.bend.what_sheet", t = thick),
        _ => tr!("way.bend.what_sheet_maybe", t = thick),
    };
    // A plate that is rolled has no bend line, and its radius is named only when it is too small.
    if skin != Skin::Curved || radius.small {
        detail.push(radius.text);
        sources.extend(radius.source);
    }
    if skin != Skin::Curved {
        detail.push(t("way.bend.grain").into());
    }
    let cost = t("way.bend.cost").to_string();
    let mut way = OtherWay::new("bend", what, &detail, cost, tools);
    way.faces = sh.bends.iter().flat_map(|&(a, b)| [a, b]).collect();
    way.faces.sort_unstable();
    way.faces.dedup();
    way.size = size;
    way.sources = sources;
    Some(way)
}

/// The tightest bend against the least radius of the material.
struct Radius {
    text: String,
    source: Option<String>,
    /// A table has a row for this thickness.
    known: bool,
    /// The radius is under the least one, or under what the last row of the table asks for.
    small: bool,
}

fn radius(r: f64, t: f64, (id, m): (&str, &Material), table: &Table) -> Radius {
    // The rows of the material's own table, else those of other-ways.json, and their source.
    let listed = || {
        let rows = table.bend_radius.rows.get(id)?;
        let row = rows.iter().find(|x| t <= x.up_to + SLACK);
        let last = rows.last().map(|x| (x.up_to, x.k));
        let source = Some(table.bend_radius.source.clone());
        Some((row.map(|x| x.k), last, source))
    };
    let (row, last, source) = if m.bend_k.is_empty() {
        listed().unwrap_or_default()
    } else {
        let row = sheet_bend::row(m, t).map(|k| k.across);
        let last = m.bend_k.last().and_then(|k| Some((k.up_to?, k.across)));
        (row, last, m.bend_source.clone())
    };
    let r2 = f2(r);
    if let Some(k) = row {
        let small = r + SLACK < k * t;
        let least = f2(k * t);
        let text = if small {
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
        return Radius {
            text,
            source,
            known: true,
            small,
        };
    }
    // Thicker than the table: a thicker sheet needs as many thicknesses as its last row, or more.
    if let Some((up_to, k)) = last.filter(|(_, k)| r + SLACK < k * t) {
        let text = tr!(
            "way.bend.radius.thick",
            r = r2,
            material = m.name,
            thickest = f1(up_to),
            k = f1(k),
            have = f1(r / t)
        );
        return Radius {
            text,
            source,
            known: false,
            small: true,
        };
    }
    Radius {
        text: tr!("way.bend.radius.unknown", r = r2, material = m.name),
        source: None,
        known: false,
        small: false,
    }
}
