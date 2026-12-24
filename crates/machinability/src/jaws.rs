//! The vise jaws the Machinability plugin draws round a part (CamCraftLabs#1085): the sizes of our
//! 4 in vise jaws, the three jaw types, where each pair sits on the plan's faces or on round
//! stock, and the check that they do not cut into the part. The plugin draws the jaws itself; this
//! module is the geometry, with no SolidCraft call in it (the frame and the solid model are in
//! `jaws_geo`, the command script in `jaws_script`).
//! Provenance: the sizes and the shapes are those of our own 4 in jaws in
//! mkinney/cam-tools-and-fixtures (fixtures/models, data/machinability/jaws-4in.json); the
//! placement is our own geometry on the plan's faces and the `roundstock` round stock.

use crate::brep::Brep;
use crate::geom::{V, add, cross, dot, scale, sub, unit};
use crate::jaws_geo::{Cut, EPS, Frame, Solid};
use crate::jaws_stock::round_stock;
use crate::pair::{self, Pair};
use crate::plan::Setup;
use crate::settings::Settings;
use serde::{Deserialize, Serialize};

/// The sizes of our 4 in jaws (CamCraftLabs#1085), in mm.
const JAWS_FILE: &str = include_str!("../../../data/machinability/jaws-4in.json");

/// The prefix of every body the plugin draws as a fixture (the jaws now, any other hold later):
/// the rating, the moldability and the make-parametric entries leave these bodies out, and the
/// plugin takes the old ones out before it draws new ones (one press, one undo step).
pub fn prefix() -> &'static str {
    crate::text::t("jaws.prefix")
}
/// The name of the fixed jaw, which the part is drawn against.
pub fn fixed_jaw() -> &'static str {
    crate::text::t("jaws.fixed")
}
/// The name of the movable jaw, which closes on the part.
pub fn movable_jaw() -> &'static str {
    crate::text::t("jaws.movable")
}
/// The name of the V jaw, the movable jaw of the V jaws.
pub fn v_jaw() -> &'static str {
    crate::text::t("jaws.v")
}

/// The sizes of our 4 in vise jaws (data/machinability/jaws-4in.json), in mm.
#[derive(Debug, Clone, Deserialize)]
pub struct Sizes {
    pub jaw_w: f64,
    pub jaw_h: f64,
    pub jaw_t: f64,
    pub step_h: f64,
    pub step_d: f64,
    pub relief_r: f64,
    pub v_angle_deg: f64,
    pub vh_d: f64,
    pub vv_d: f64,
    pub v_relief_r: f64,
    pub vh_z: f64,
    pub color: String,
    pub opacity: f64,
}

impl Sizes {
    /// The sizes of data/machinability/jaws-4in.json.
    pub fn load() -> Result<Sizes, String> {
        serde_json::from_str(JAWS_FILE)
            .map_err(|e| crate::text::tf("jaws.sizes_broken", &[("error", &e.to_string())]))
    }
}

/// The three kinds of jaw the plugin draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum JawType {
    /// A pair of plain jaws on the vise faces.
    Plain,
    /// Step jaws: the part sits on a seat and the upper faces clamp it.
    Step,
    /// V jaws: round stock is centred in a V groove.
    V,
}

impl JawType {
    /// The kind of jaw a way to hold suggests; `None` for the ways that are not jaws.
    pub fn of_way(id: &str) -> Option<JawType> {
        match id {
            "vise" => Some(JawType::Plain),
            "step_jaws" => Some(JawType::Step),
            "v_jaw" => Some(JawType::V),
            _ => None,
        }
    }
}

/// Why the jaws could not be drawn.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Refusal {
    /// Plain or step jaws need a pair of vise faces; this setup has none.
    NoPair,
    /// V jaws need round stock; the part is not round stock.
    NoRound,
    /// Step jaws hold a part no narrower than twice the step's depth: the lower faces would meet.
    NarrowStep { gap: f64 },
    /// The jaws would cut into the part: `depth` is how deep the deepest point of the part lies
    /// inside a jaw (mm), and `count` how many points of the part lie inside.
    Overlap { depth: f64, count: usize },
}

/// The jaws drawn round one part: the two bodies in the local frame, the setup they close on, and
/// what they touch.
#[derive(Debug, Clone)]
pub struct Jaws {
    pub kind: JawType,
    pub(crate) frame: Frame,
    /// The fixed jaw, which the part is drawn against.
    pub(crate) fixed: Solid,
    /// The movable jaw, which closes on the part.
    pub(crate) movable: Solid,
    /// The side of the setup the jaws close on (`top`, `right` ...).
    pub side: String,
    /// The faces of this setup the jaws cover: the held faces of a vise pair, the round faces of
    /// the stock for the V jaws.
    pub faces: Vec<usize>,
    /// How high the part is gripped (mm) and how far along the jaws (mm).
    pub grip_height: f64,
    pub grip_length: f64,
}

/// The jaws of the kind `kind` round the part, closing on the setup `setup`. It refuses with a
/// reason when the setup has no way to hold them, or when they would cut into the part (see
/// [`overlap`]).
pub fn place(
    brep: &Brep,
    setup: &Setup,
    kind: JawType,
    s: &Settings,
    sizes: &Sizes,
) -> Result<Jaws, Refusal> {
    match kind {
        JawType::Plain | JawType::Step => pair_jaws(brep, setup, kind, s, sizes),
        JawType::V => v_jaws(brep, setup, s, sizes),
    }
}

/// The plain and step jaws, which close on the vise pair of the setup.
fn pair_jaws(
    brep: &Brep,
    setup: &Setup,
    kind: JawType,
    s: &Settings,
    sizes: &Sizes,
) -> Result<Jaws, Refusal> {
    let pair = pair::narrowest_pair(
        brep,
        setup.direction,
        (&setup.faces, &[]),
        s.min_grip,
        s.vise_width,
    )
    .ok_or(Refusal::NoPair)?;
    if kind == JawType::Step && pair.gap < 2.0 * sizes.step_d - EPS {
        return Err(Refusal::NarrowStep { gap: pair.gap });
    }
    let frame = pair_frame(brep, setup, &pair);
    let hw = sizes.jaw_w / 2.0;
    let (fixed, movable) = if kind == JawType::Step {
        (step_fixed(sizes), step_movable(pair.gap, sizes))
    } else {
        (
            Solid::blank([-hw, 0.0, 0.0], [hw, sizes.jaw_t, sizes.jaw_h]),
            Solid::blank(
                [-hw, -pair.gap - sizes.jaw_t, 0.0],
                [hw, -pair.gap, sizes.jaw_h],
            ),
        )
    };
    let clamp = if kind == JawType::Step {
        sizes.step_h
    } else {
        sizes.jaw_h
    };
    Ok(Jaws {
        kind,
        frame,
        fixed,
        movable,
        side: setup.side.clone(),
        faces: pair.faces.to_vec(),
        grip_height: clamp.min(extent(brep, setup.direction)),
        grip_length: sizes.jaw_w.min(extent(brep, frame.x)),
    })
}

/// The frame of a vise pair: the origin on the first face's plane, centred along the jaws, at the
/// bottom of the part; `y` along the first face's outward normal, `z` along the tool.
fn pair_frame(brep: &Brep, setup: &Setup, pair: &Pair) -> Frame {
    let ez = unit(setup.direction);
    let ey = unit(sub(pair.normal, scale(ez, dot(pair.normal, ez))));
    let ex = unit(cross(ey, ez));
    let face = brep.faces.iter().find(|f| f.id == pair.faces[0]);
    let t_a = face.map_or(0.0, |f| dot(f.vertices[0], ey));
    let along = face.map_or((0.0, 0.0), |f| {
        f.vertices
            .iter()
            .map(|v| dot(*v, ex))
            .fold((f64::MAX, f64::MIN), |(a, b), t| (a.min(t), b.max(t)))
    });
    let origin = add(
        add(scale(ex, (along.0 + along.1) / 2.0), scale(ey, t_a)),
        scale(ez, extent_low(brep, ez)),
    );
    Frame {
        origin,
        x: ex,
        y: ey,
        z: ez,
    }
}

/// The step jaws: the part sits on a seat `step_h` below the jaw top, and the upper faces clamp
/// it. The fixed jaw's blank is full thickness behind its lower face; the step cut takes the upper
/// face back by `step_d`, and a relief groove runs along the inside corner.
fn step_fixed(sizes: &Sizes) -> Solid {
    let hw = sizes.jaw_w / 2.0;
    Solid::blank(
        [-hw, -sizes.step_d, -(sizes.jaw_h - sizes.step_h)],
        [hw, sizes.jaw_t - sizes.step_d, sizes.step_h],
    )
    .cut(Cut::Box {
        lo: [-hw - 1.0, -sizes.step_d - 1.0, 0.0],
        hi: [hw + 1.0, 0.0, sizes.step_h + 1.0],
    })
    .cut(relief(0.0, sizes))
}

/// The movable step jaw, mirrored across the part: its upper face is at `y = -gap`.
fn step_movable(gap: f64, sizes: &Sizes) -> Solid {
    let hw = sizes.jaw_w / 2.0;
    Solid::blank(
        [
            -hw,
            -gap + sizes.step_d - sizes.jaw_t,
            -(sizes.jaw_h - sizes.step_h),
        ],
        [hw, -gap + sizes.step_d, sizes.step_h],
    )
    .cut(Cut::Box {
        lo: [-hw - 1.0, -gap, 0.0],
        hi: [hw + 1.0, -gap + sizes.step_d + 1.0, sizes.step_h + 1.0],
    })
    .cut(relief(-gap, sizes))
}

/// The relief groove of a step jaw: a cylinder along the jaws at the seat (`z = 0`) on the face at
/// `y`.
fn relief(y: f64, sizes: &Sizes) -> Cut {
    Cut::Cyl {
        base: [-sizes.jaw_w / 2.0 - 1.0, y, 0.0],
        axis: [1.0, 0.0, 0.0],
        radius: sizes.relief_r,
        height: sizes.jaw_w + 2.0,
    }
}

/// The relief groove at the bottom of a V: a cylinder along the groove's apex line, so the stock
/// rests on the groove's flanks and not on its bottom (the relief of the V jaws in
/// mkinney/cam-tools-and-fixtures).
fn v_relief(y_apex: f64, apex_z: f64, standing: bool, sizes: &Sizes) -> Cut {
    if standing {
        Cut::Cyl {
            base: [0.0, y_apex, -1.0],
            axis: [0.0, 0.0, 1.0],
            radius: sizes.v_relief_r,
            height: sizes.jaw_h + 2.0,
        }
    } else {
        Cut::Cyl {
            base: [-sizes.jaw_w / 2.0 - 1.0, y_apex, apex_z],
            axis: [1.0, 0.0, 0.0],
            radius: sizes.v_relief_r,
            height: sizes.jaw_w + 2.0,
        }
    }
}

/// The V jaws: a plain fixed jaw and a V jaw whose groove centres the round stock. A bar standing
/// with its axis along the tool sits in the vertical V; one lying square to it sits in the
/// horizontal V. The bar's centre lies `radius / sin(half angle)` from the groove's apex, and the
/// bar touches the fixed jaw's face, so its centre is one radius off it.
fn v_jaws(brep: &Brep, setup: &Setup, s: &Settings, sizes: &Sizes) -> Result<Jaws, Refusal> {
    let round = round_stock(brep, setup, s).ok_or(Refusal::NoRound)?;
    let r = round.radius;
    let ez = unit(setup.direction);
    let (ex, depth, apex_z, standing) = if round.standing {
        (perp(ez), sizes.vv_d, 0.0, true)
    } else {
        let a = unit(round.axis);
        (
            unit(sub(a, scale(ez, dot(a, ez)))),
            sizes.vh_d,
            sizes.vh_z,
            false,
        )
    };
    let ey = unit(cross(ez, ex));
    let half = sizes.v_angle_deg.to_radians() / 2.0;
    let y_apex = -r * (1.0 + 1.0 / half.sin());
    let y_face = y_apex + depth;
    let origin = if standing {
        // The jaw bottom (z = 0) at the bottom of the part; the bar's centre one radius off the
        // fixed jaw's face, anywhere along the groove.
        let c = round.center;
        add(
            add(sub(c, scale(ez, dot(c, ez))), scale(ey, r)),
            scale(ez, extent_low(brep, ez)),
        )
    } else {
        add(add(round.center, scale(ey, r)), scale(ez, -apex_z))
    };
    let hw = sizes.jaw_w / 2.0;
    let fixed = Solid::blank([-hw, 0.0, 0.0], [hw, sizes.jaw_t, sizes.jaw_h]);
    let movable = Solid::blank([-hw, y_face - sizes.jaw_t, 0.0], [hw, y_face, sizes.jaw_h])
        .cut(Cut::Wedge {
            apex: [0.0, y_apex, apex_z],
            axis: if standing { ez } else { ex },
            open: ey,
            half,
        })
        .cut(v_relief(y_apex, apex_z, standing, sizes));
    Ok(Jaws {
        kind: JawType::V,
        frame: Frame {
            origin,
            x: ex,
            y: ey,
            z: ez,
        },
        fixed,
        movable,
        side: setup.side.clone(),
        faces: round.faces.clone(),
        grip_height: sizes.jaw_h.min(extent(brep, ez)),
        grip_length: sizes.jaw_w.min(round.length),
    })
}

/// How the jaws would cut into the part: the deepest a point of the part lies inside a jaw, and
/// how many points lie inside. `None` when the jaws clear the part. It reads the part's own
/// vertices, so a part that bulges past the faces the plan names is refused.
pub fn overlap(brep: &Brep, jaws: &Jaws) -> Option<(f64, usize)> {
    let mut depth = 0.0f64;
    let mut count = 0usize;
    for f in &brep.faces {
        for v in &f.vertices {
            let p = jaws.frame.to_local(*v);
            for solid in [&jaws.fixed, &jaws.movable] {
                if solid.holds(p) {
                    count += 1;
                    depth = depth.max(solid.depth(p));
                }
            }
        }
    }
    (count > 0).then_some((depth, count))
}

/// The part's extent along a direction (mm).
fn extent(brep: &Brep, d: V) -> f64 {
    let (lo, hi) = brep
        .faces
        .iter()
        .flat_map(|f| f.vertices.iter())
        .map(|v| dot(*v, d))
        .fold((f64::MAX, f64::MIN), |(a, b), t| (a.min(t), b.max(t)));
    if lo > hi { 0.0 } else { hi - lo }
}

/// The part's lowest coordinate along a direction (mm).
fn extent_low(brep: &Brep, d: V) -> f64 {
    brep.faces
        .iter()
        .flat_map(|f| f.vertices.iter())
        .map(|v| dot(*v, d))
        .fold(f64::MAX, f64::min)
}

/// A unit vector square to `d`: `d` crossed with the axis it is least aligned with.
fn perp(d: V) -> V {
    let a = if d[0].abs() <= d[1].abs() && d[0].abs() <= d[2].abs() {
        [1.0, 0.0, 0.0]
    } else if d[1].abs() <= d[2].abs() {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    unit(cross(d, a))
}
