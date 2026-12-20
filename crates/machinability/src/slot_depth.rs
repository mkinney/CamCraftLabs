//! Full-width slot screening; provenance: Bralla, Design for Manufacturability Handbook, 2nd ed., p. 4.69,
//! with our own material extension and geometry (see docs/decisions/639-slot-depth.md).
use crate::access::Access;
use crate::brep::Brep;
use crate::geom::{Mesh, cross, dot, sub, unit};
use crate::material::Material;
use crate::rules::{Hit, HitSpec, Rules, hit};
use crate::settings::Settings;
use crate::text::{f1, f2, tr};
use crate::walls::{Floor, pocket_floors};

/// Two opposite flat walls longer than twice the measured width distinguish a slot
/// from a square pocket. Ray probes in pocket_floors establish the gap is air.
fn slot_width(b: &Brep, fl: &Floor) -> Option<f64> {
    let [a, c] = fl.walls.as_slice() else {
        return None;
    };
    let (Some(a), Some(c), Some(f)) = (b.faces.get(*a), b.faces.get(*c), b.faces.get(fl.face))
    else {
        return None;
    };
    if a.kind != "plane" || c.kind != "plane" || dot(unit(a.normal), unit(c.normal)) > -0.9999 {
        return None;
    }
    let along = unit(cross(f.normal, a.normal));
    let width = dot(
        sub(*c.vertices.first()?, *a.vertices.first()?),
        unit(a.normal),
    )
    .abs();
    (width > 1e-6
        && b.extent(a, along).min(b.extent(c, along)) > 2.0 * width
        && crate::slotfix::cutters()
            .iter()
            .any(|c| (width - c.d).abs() <= c.d * 0.1 + 1e-6))
    .then_some(width)
}

/// Called by the same analysis used by the CLI, web page and plugin.
pub fn check(
    r: &Rules,
    b: &Brep,
    mesh: &Mesh,
    acc: &Access,
    s: &Settings,
    m: &Material,
) -> Vec<Hit> {
    let limit = m.slot_depth_ratio.unwrap_or(s.max_depth_ratio);
    pocket_floors(b, mesh, acc, s)
        .into_iter()
        .filter_map(|mut fl| {
            fl.width = slot_width(b, &fl)?;
            fl.ratio = fl.depth / fl.width;
            (fl.ratio > limit + 1e-6).then_some(fl)
        })
        .map(|fl| {
            let mut faces = fl.walls.clone();
            faces.push(fl.face);
            hit(
                r,
                HitSpec {
                    rule: "MACH-SLOT-DEPTH",
                    severity: None,
                    what: tr!(
                        "slot.what",
                        width = f1(fl.width),
                        depth = f1(fl.depth),
                        material = m.name
                    ),
                    detail: tr!(
                        "place.slot",
                        face = fl.face,
                        walls = format!("{:?}", fl.walls)
                    ),
                    measure: Some((
                        tr!("pocket.measure", ratio = f2(fl.ratio)),
                        tr!("slot.limit", limit = limit),
                    )),
                    extra: tr!("slot.why"),
                    faces,
                    at: fl.at,
                },
            )
        })
        .collect()
}
