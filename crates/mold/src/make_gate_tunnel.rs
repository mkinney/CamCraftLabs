//! The tunnel (submarine) gate of `mold make` (CamCraftLabs#577): a cone in the moving half,
//! tilted from the parting plane, from a well at the runner's end up into the part's -X wall,
//! sized by MOLD-GATE-TUNNEL (Gastrow pp. 2-6, Campo pp. 655-662, Menges pp. 205-214).
//! Provenance: our own geometry; the numbers are in data/mold/rules.json and
//! docs/decisions/577-gate-types.md.

use crate::catalog::{f2, t as text, tr};
use crate::make_gate::{GateIn, GateSizes, Layout, cut};
use crate::make_plan::{r4, r4v};
use crate::rules::Rules;
use crate::shape::Shape;
use machinability::geom::{add, scale};

/// A tunnel gate (MOLD-GATE-TUNNEL): its orifice of the rule's share of the wall, a steel margin
/// above the parting plane.
pub(crate) fn tunnel(rules: &Rules, at: &GateIn) -> Result<Layout, String> {
    let u = |k: &str| rules.limit("MOLD-GATE-TUNNEL", k);
    let (g, p) = (at.g, at.parting);
    let orifice =
        (at.wall * u("orifice_wall_ratio")?).clamp(u("orifice_min_mm")?, u("orifice_max_mm")?);
    // Polystyrene is the brittle resin of materials.json: the flatter angle (Gastrow).
    let angle = if at.material == "ps" {
        u("brittle_angle_deg")?
    } else {
        u("angle_deg")?
    };
    let cone = u("cone_included_deg")?;
    let margin = u("margin_mm")?;
    let r_o = orifice / 2.0;
    let (sin, cos) = angle.to_radians().sin_cos();
    let axis = [-cos, 0.0, -sin];
    let tan_half = (cone / 2.0).to_radians().tan();
    if cos <= tan_half {
        return Err(text("make.gate.tunnel.none").into());
    }
    // The cone starts 0.5 mm inside the part, so it meets the wall at the orifice's size; it
    // runs down at the angle until its lowest point reaches the parting plane, and ends in a
    // vertical well that the runner ends in. Its orifice is at least the margin above the
    // parting plane, and higher if the well would come closer than the margin to the cavity
    // (our own use of the margin on the runner side).
    let inset = 0.5;
    let r0 = r_o - inset * tan_half;
    let t_steel = (margin + inset * cos + r0) / (cos - tan_half);
    let h = (margin + r_o).max(t_steel * (sin + tan_half * cos) - inset * sin + r0 * cos);
    let t = (h + inset * sin - r0 * cos) / (sin + tan_half * cos);
    let r1 = r0 + t * tan_half;
    for z in [h - r_o, h, h + r_o] {
        if !(at.in_part)([g[0] + 0.2, g[1], p + z]) {
            return Err(tr!(
                "make.gate.tunnel.no_wall",
                low = f2(h - r_o),
                high = f2(h + r_o)
            ));
        }
    }
    let base = add([g[0], g[1], p + h], scale(axis, -inset));
    let end = add(base, scale(axis, t));
    // The well is as wide as the cone's end and as high as its end disc, so the disc lies in it.
    let well = Shape::Cylinder {
        base: r4v([end[0], end[1], p]),
        axis: [0.0, 0.0, 1.0],
        radius: r4(r1),
        height: r4(2.0 * r1 * cos + 0.1),
    };
    // The script extrudes the cone from the end of a 1 mm cylinder that lies inside the part,
    // behind the cone's start: the part must hold it, or the cylinder would cut the steel.
    let back = add(base, scale(axis, -1.0));
    let side = [sin * r0, r0, -cos * r0];
    let held = [
        back,
        add(back, [side[0], 0.0, side[2]]),
        add(back, [-side[0], 0.0, -side[2]]),
        add(back, [0.0, side[1], 0.0]),
        add(back, [0.0, -side[1], 0.0]),
    ];
    if held.iter().any(|q| !(at.in_part)(*q)) {
        return Err(tr!("make.gate.tunnel.thin", d = f2(orifice)));
    }
    let mut tunnel = cut(
        text("make.piece.tunnel"),
        "MOLD-GATE-TUNNEL",
        Shape::Frustum {
            base: r4v(base),
            axis: r4v(axis),
            radius: r4(r0),
            taper_deg: cone / 2.0,
            length: r4(t),
        },
    );
    tunnel.start = Some(Shape::Cylinder {
        base: r4v(back),
        axis: r4v(axis),
        radius: r4(r0),
        height: 1.0,
    });
    // The runner ends under the middle of the well.
    let cuts = vec![
        tunnel,
        cut(text("make.piece.tunnel.well"), "MOLD-GATE-TUNNEL", well),
    ];
    Ok(Layout {
        sizes: GateSizes::Tunnel {
            orifice,
            angle_deg: angle,
            cone_included_deg: cone,
            orifice_height: h,
            length: t - inset,
        },
        channel: [orifice, orifice, 0.0],
        reach: g[0] - end[0],
        cuts,
        note: tr!(
            "make.gate.tunnel",
            d = f2(orifice),
            height = f2(h),
            deg = angle
        ),
    })
}
