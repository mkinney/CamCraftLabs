//! The gate types of `mold make` (CamCraftLabs#577): the edge gate of CamCraftLabs#234 and the
//! fan, tab and tunnel (submarine) gates of a two-plate mold, each laid out at the part's -X side
//! on the parting plane and sized from its rule in data/mold/rules.json (MOLD-GATE,
//! MOLD-GATE-FAN, MOLD-GATE-TAB, MOLD-GATE-TUNNEL). A pin (pinpoint) gate needs a three-plate
//! mold, which `mold make` does not build, so it is refused (MOLD-GATE-PIN).
//! Provenance: our own code; the numbers and their book pages are in data/mold/rules.json and
//! docs/decisions/577-gate-types.md (Menges, Gastrow, Campo, Bryce, ERIC ED422492).

use crate::make_plan::{Cut, r4v};
use crate::rules::Rules;
use crate::shape::Shape;
use machinability::geom::V;
use serde::Serialize;

/// The gate type that the user picks (`mold make --gate`, the panel's `gate` field).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GateKind {
    /// A rectangular gate into the part's side (the gate of CamCraftLabs#234).
    #[default]
    Edge,
    /// An edge gate that widens toward the part.
    Fan,
    /// A gate into a sacrificial tab beside the part.
    Tab,
    /// A tunnel (submarine) gate: a tilted cone under the parting plane into the part's side.
    Tunnel,
    /// A pin (pinpoint) gate: needs a three-plate mold, refused.
    Pin,
}

/// The names `--gate` takes, in the order the help lists them.
pub const NAMES: [&str; 5] = ["edge", "fan", "tab", "tunnel", "pin"];

impl GateKind {
    /// The gate type of a name (`submarine` is a tunnel gate, `pinpoint` a pin gate); an error
    /// names the types.
    pub fn parse(name: &str) -> Result<Self, String> {
        Ok(match name.trim().to_ascii_lowercase().as_str() {
            "edge" => GateKind::Edge,
            "fan" => GateKind::Fan,
            "tab" => GateKind::Tab,
            "tunnel" | "submarine" => GateKind::Tunnel,
            "pin" | "pinpoint" => GateKind::Pin,
            other => {
                return Err(format!(
                    "gate '{other}': use edge, fan, tab, tunnel (submarine) or pin (pinpoint)"
                ));
            }
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            GateKind::Edge => "edge",
            GateKind::Fan => "fan",
            GateKind::Tab => "tab",
            GateKind::Tunnel => "tunnel",
            GateKind::Pin => "pin",
        }
    }

    /// The rule that sizes the gate.
    pub fn rule(self) -> &'static str {
        match self {
            GateKind::Edge => "MOLD-GATE",
            GateKind::Fan => "MOLD-GATE-FAN",
            GateKind::Tab => "MOLD-GATE-TAB",
            GateKind::Tunnel => "MOLD-GATE-TUNNEL",
            GateKind::Pin => "MOLD-GATE-PIN",
        }
    }
}

/// Why a pin gate is refused.
pub const PIN_REFUSED: &str = "mold make: a pin (pinpoint) gate needs a three-plate mold (a floating runner plate, MOLD-GATE-PIN), and mold make builds only a two-plate mold; use --gate edge, fan, tab or tunnel";

/// A gate type that `mold make` refuses before it plans: a pin gate, and any but the default
/// on a gravity mold (`gravity`), whose ingates are its own (CAST-*).
pub fn refuse(kind: GateKind, gravity: bool) -> Result<(), String> {
    match kind {
        GateKind::Pin => Err(PIN_REFUSED.into()),
        GateKind::Edge => Ok(()),
        _ if gravity => Err(format!(
            "mold make: the {} gate is for an injection mold; a gravity mold has its own ingates (CAST-*)",
            kind.name()
        )),
        _ => Ok(()),
    }
}

/// The sizes of the gate, mm and degrees, by type: what the plan shows.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum GateSizes {
    Edge {
        depth: f64,
        width: f64,
        land: f64,
    },
    Fan {
        depth: f64,
        width_at_runner: f64,
        width_at_part: f64,
        flare_length: f64,
        land: f64,
    },
    Tab {
        depth: f64,
        width: f64,
        land: f64,
        tab_depth: f64,
        tab_width: f64,
        tab_length: f64,
    },
    Tunnel {
        orifice: f64,
        angle_deg: f64,
        cone_included_deg: f64,
        orifice_height: f64,
        length: f64,
    },
}

/// What the layout needs from `make`: the gate point on the part (mold frame), the parting
/// plane, the wall at the gate, the runner diameter, the edge gate's depth, width and land
/// (MOLD-GATE), the material, how far the part reaches across Y from the gate, and a test whether
/// a point (mold frame) lies inside the part.
pub struct GateIn<'a> {
    pub g: V,
    pub parting: f64,
    pub wall: f64,
    pub runner: f64,
    pub edge: [f64; 3],
    pub material: &'a str,
    pub half_span: f64,
    pub in_part: &'a dyn Fn(V) -> bool,
}

/// The gate's cuts, its sizes, how far from the gate point (along -X) the runner ends, and the
/// note of the plan.
pub struct Layout {
    pub sizes: GateSizes,
    /// Depth, width and land of the gate channel, mm (`Plan::gate`).
    pub channel: [f64; 3],
    pub reach: f64,
    pub cuts: Vec<Cut>,
    pub note: String,
}

/// The note of the edge gate (the text of CamCraftLabs#234).
const EDGE_NOTE: &str = "MOLD-GATE: one edge gate at the part's -X side at the parting plane; MOLD-VENT: one cavity vent at the +X side and one at the runner end. Move them if the last place to fill is elsewhere.";

/// Steps of a fan's flare: the fan is cut as boxes inside its outline (our own choice: the
/// script has no wedge, and a step inside the outline never widens the fan past its rule).
const FAN_STEPS: usize = 4;

pub(crate) fn cut(piece: &str, rule: &str, shape: Shape) -> Cut {
    Cut {
        piece: piece.into(),
        rule: rule.into(),
        shape,
        start: None,
    }
}

fn boxed(x0: f64, x1: f64, y: f64, width: f64, z0: f64, z1: f64) -> Shape {
    Shape::Box {
        min: r4v([x0, y - width / 2.0, z0]),
        max: r4v([x1, y + width / 2.0, z1]),
    }
}

/// The gate of type `kind`.
pub fn layout(kind: GateKind, rules: &Rules, at: &GateIn) -> Result<Layout, String> {
    let (g, p, d_r) = (at.g, at.parting, at.runner);
    let [gd, gw, land] = at.edge;
    let lay = match kind {
        GateKind::Pin => return Err(PIN_REFUSED.into()),
        // The gate reaches 0.5 mm into the cavity so that it meets it (our own choice).
        GateKind::Edge => Layout {
            sizes: GateSizes::Edge {
                depth: gd,
                width: gw,
                land,
            },
            channel: at.edge,
            reach: land,
            cuts: vec![cut(
                "Gate",
                "MOLD-GATE",
                boxed(g[0] - land - d_r / 2.0, g[0] + 0.5, g[1], gw, p, p + gd),
            )],
            note: EDGE_NOTE.into(),
        },
        GateKind::Fan => fan(rules, at)?,
        GateKind::Tab => tab(rules, at)?,
        GateKind::Tunnel => crate::make_gate_tunnel::tunnel(rules, at)?,
    };
    if kind != GateKind::Edge {
        clear_of_part(&lay.cuts, g[0], at.in_part)?;
    }
    Ok(lay)
}

/// Half the part's width across Y at the gate, 0.2 mm in from its -X side and just above the
/// parting plane, both ways from the gate point (the smaller), in steps of 0.1 mm.
fn half_chord(at: &GateIn, z: f64) -> f64 {
    let n = ((at.half_span / 0.1).ceil().clamp(0.0, 20_000.0)) as usize;
    let side = |sign: f64| {
        (1..=n)
            .take_while(|i| (at.in_part)([at.g[0] + 0.2, at.g[1] + sign * 0.1 * *i as f64, z]))
            .count() as f64
            * 0.1
    };
    side(-1.0).min(side(1.0))
}

/// A fan gate (MOLD-GATE-FAN): the edge gate's depth, at most Campo's knife-trim depth, widening
/// from the edge gate's width at the runner to the part's width at the gate, at the flare angle,
/// then a land of the edge gate's length.
fn fan(rules: &Rules, at: &GateIn) -> Result<Layout, String> {
    let f = |k: &str| rules.limit("MOLD-GATE-FAN", k);
    let (g, p, d_r) = (at.g, at.parting, at.runner);
    let [gd, gw, land] = at.edge;
    let depth = gd.min(f("land_depth_max_mm")?);
    let wide = (2.0 * half_chord(at, p + (depth / 2.0).min(0.1))).max(gw);
    let flare = (wide - gw) / 2.0 / f("flare_half_angle_deg")?.to_radians().tan();
    let x_re = g[0] - land - flare;
    let mut cuts = Vec::new();
    if flare > 1e-3 {
        for i in 0..FAN_STEPS {
            let t = |i: usize| i as f64 / FAN_STEPS as f64;
            let x0 = if i == 0 {
                x_re - d_r / 2.0
            } else {
                x_re + flare * t(i)
            };
            let w = gw + (wide - gw) * t(i);
            cuts.push(cut(
                &format!("Fan gate step {}", i + 1),
                "MOLD-GATE-FAN",
                boxed(x0, x_re + flare * t(i + 1), g[1], w, p, p + depth),
            ));
        }
    }
    let x_land = if cuts.is_empty() {
        x_re - d_r / 2.0
    } else {
        g[0] - land
    };
    cuts.push(cut(
        "Fan gate land",
        "MOLD-GATE-FAN",
        boxed(x_land, g[0] + 0.5, g[1], wide, p, p + depth),
    ));
    Ok(Layout {
        sizes: GateSizes::Fan {
            depth,
            width_at_runner: gw,
            width_at_part: wide,
            flare_length: flare,
            land,
        },
        channel: [depth, wide, land],
        reach: land + flare,
        cuts,
        note: format!(
            "MOLD-GATE-FAN: a fan gate at the part's -X side, {:.2} mm deep, {:.2} mm wide at the runner and {:.2} mm at the part, cut as {} steps inside its outline; trim it by hand. MOLD-VENT: one cavity vent at the +X side and one at the runner end.",
            depth, gw, wide, FAN_STEPS
        ),
    })
}

/// A tab gate (MOLD-GATE-TAB): a tab as deep as the wall's share of the rule, beside the part,
/// fed by an edge gate of MOLD-GATE's sizes.
fn tab(rules: &Rules, at: &GateIn) -> Result<Layout, String> {
    let t = |k: &str| rules.limit("MOLD-GATE-TAB", k);
    let (g, p, d_r) = (at.g, at.parting, at.runner);
    let [gd, gw, land] = at.edge;
    let tab_depth = at.wall * t("depth_wall_ratio")?;
    let tab_width = t("width_min_mm")?.max(t("width_gate_widths")? * gw);
    // A square tab (our own choice: no source gives its length).
    let tab_length = tab_width;
    let x_tab = g[0] - tab_length;
    let x_re = x_tab - land;
    let cuts = vec![
        cut(
            "Tab",
            "MOLD-GATE-TAB",
            boxed(x_tab, g[0] + 0.5, g[1], tab_width, p, p + tab_depth),
        ),
        cut(
            "Tab gate",
            "MOLD-GATE-TAB",
            boxed(x_re - d_r / 2.0, x_tab + 0.5, g[1], gw, p, p + gd),
        ),
    ];
    Ok(Layout {
        sizes: GateSizes::Tab {
            depth: gd,
            width: gw,
            land,
            tab_depth,
            tab_width,
            tab_length,
        },
        channel: at.edge,
        reach: tab_length + land,
        cuts,
        note: format!(
            "MOLD-GATE-TAB: a gate into a {:.2} x {:.2} mm tab, {:.2} mm deep, at the part's -X side; cut the tab off the part. The tab's sizes are our own picks until a book gives them (OPEN-TAB-GATE-SIZE). MOLD-VENT: one cavity vent at the +X side and one at the runner end.",
            tab_length, tab_width, tab_depth
        ),
    })
}

/// No gate cut may reach into the part away from the gate: points of each cut on the far side
/// of the gate point (x below `x_gate` - 0.05 mm) must lie outside the part.
fn clear_of_part(cuts: &[Cut], x_gate: f64, in_part: &dyn Fn(V) -> bool) -> Result<(), String> {
    for c in cuts {
        let (lo, hi) = c.shape.bounds();
        const N: usize = 6;
        for i in 0..=N {
            for j in 0..=N {
                for k in 0..=N {
                    let f = |a: usize, m: usize| a as f64 / N as f64 * (hi[m] - lo[m]) + lo[m];
                    let q = [f(i, 0), f(j, 1), f(k, 2)];
                    if q[0] < x_gate - 0.05 && c.shape.contains(q) && in_part(q) {
                        return Err(format!(
                            "mold make: the {} ({}) would cut into the part at ({:.2}, {:.2}, {:.2}); use another gate type",
                            c.piece.to_lowercase(),
                            c.rule,
                            q[0],
                            q[1],
                            q[2]
                        ));
                    }
                }
            }
        }
    }
    Ok(())
}
