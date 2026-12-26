//! Where the vise jaws sit (CamCraftLabs#1085): plain and step jaws on the pair of faces that the
//! ways to hold name, V jaws on round stock, soft jaws on the two opposite sides of the outline
//! (CamCraftLabs#1294). The jaws are built in their own frame: `x` along the
//! jaws, `y` from the movable jaw to the fixed one with 0 on the face of the fixed jaw, `z` along
//! the tool with 0 at the bottom of the jaws (at the seat of step jaws).
//! Provenance: our own geometry on the plan's faces and the `roundstock` round stock; a circle in a
//! V is school trigonometry.

use crate::brep::{Brep, Face};
use crate::geom::{Mesh, V, add, cross, dot, scale, sub, unit};
use crate::holdgeo;
use crate::jaws::{JawType, Jaws, Refusal, Sizes};
use crate::jaws_geo::{Cut, Frame, Solid, TOUCH};
use crate::pair;
use crate::plan::Setup;
use crate::settings::Settings;
use crate::sizes::{face_reach, reach, square_to};

/// The plain and step jaws, which close on the vise pair of the setup.
pub(crate) fn pair_jaws(
    brep: &Brep,
    (setup, later): (&Setup, &[usize]),
    kind: JawType,
    s: &Settings,
    sizes: &Sizes,
) -> Result<Jaws, Refusal> {
    let d = setup.direction;
    let cut = (&setup.faces[..], later);
    let pair =
        pair::narrowest_pair(brep, d, cut, s.min_grip, s.vise_width).ok_or(Refusal::NoPair)?;
    let gap = pair.gap;
    if pair.shared().1 <= 0.0 {
        // Two faces that do not lie opposite each other: the jaws would touch one at a time.
        return Err(Refusal::NoPair);
    }
    if gap > s.vise_width + 1e-6 {
        let vise = s.vise_width;
        return Err(Refusal::Wide { gap, vise });
    }
    if kind == JawType::Step && gap < 2.0 * sizes.step_d - TOUCH {
        return Err(Refusal::NarrowStep { gap });
    }
    let [along, up, ends] = pair.place();
    let z = unit(d);
    let y = unit(sub(pair.normal, scale(z, dot(pair.normal, z))));
    let x = unit(cross(y, z));
    let hw = sizes.jaw_w / 2.0;
    let (fixed, movable, level, grip_height) = if kind == JawType::Step {
        // The part sits on the seat, and the upper faces reach `step_h` up from there.
        let seat = lowest(brep, z);
        let grip = (seat + sizes.step_h).min(up[1]) - seat.max(up[0]);
        (step_fixed(sizes), step_movable(gap, sizes), seat, grip)
    } else {
        let (bottom, grip) = level(brep, z, up, sizes);
        let t = sizes.jaw_t;
        let fixed = Solid::blank([-hw, 0.0, 0.0], [hw, t, sizes.jaw_h]);
        let movable = Solid::blank([-hw, -gap - t, 0.0], [hw, -gap, sizes.jaw_h]);
        (fixed, movable, bottom, grip)
    };
    enough(grip_height, s)?;
    let middle = scale(x, (along[0] + along[1]) / 2.0);
    Ok(Jaws {
        kind,
        frame: Frame {
            origin: add(add(middle, scale(y, ends[1])), scale(z, level)),
            x,
            y,
            z,
        },
        fixed,
        movable,
        side: setup.side.clone(),
        faces: pair.faces.to_vec(),
        grip_height,
        grip_length: sizes.jaw_w.min(along[1] - along[0]),
    })
}

/// The soft jaws (CamCraftLabs#1294): two blocks that close on the two opposite sides of the
/// outline at the outermost points of the part, for a part with no pair of parallel faces left.
/// What is drawn are blanks that the shop still has to mill to the part's own shape: they stand
/// outside the outermost points of the two sides, so the part never enters them (`jaws_script`
/// draws them as a plain pair).
pub(crate) fn soft_jaws(
    brep: &Brep,
    (setup, later): (&Setup, &[usize]),
    s: &Settings,
    sizes: &Sizes,
) -> Result<Jaws, Refusal> {
    let mesh = Mesh::from_brep(brep);
    let d = setup.direction;
    let (cut, later) = (&setup.faces[..], later);
    let shape = crate::outline::outline(brep, &mesh, d, (cut, later), s.min_grip);
    // As the advice does (holdgeo::facts): when the closest pair gave way, the opening is the held
    // pair's, and no soft jaws are offered on the boss; the drawing refuses the same.
    let taken: Vec<usize> = [cut, later].concat();
    let held = pair::narrowest_pair(brep, d, (cut, later), s.min_grip, s.vise_width);
    let low = pair::too_low(brep, d, cut, s.min_grip);
    if !low && pair::gave_way(brep, d, &taken, s.min_grip, held.as_ref()) {
        return Err(Refusal::NoOutline);
    }
    let (Some(w), Some(c)) = (shape.jaws, shape.jaws_dir) else {
        return Err(Refusal::NoOutline);
    };
    if w > s.vise_width + 1e-6 {
        let vise = s.vise_width;
        return Err(Refusal::Wide { gap: w, vise });
    }
    // The outline gives the closing direction square to the tool already; this takes out rounding.
    let z = unit(d);
    let y = unit(sub(c, scale(z, dot(c, z))));
    let x = unit(cross(y, z));
    let plus = reach(brep, y).unwrap_or_default();
    let minus = reach(brep, scale(y, -1.0)).unwrap_or_default();
    let gap = plus + minus;
    // Each jaw presses on the faces of its side that reach its plane, not on those that lie behind
    // it. The grip is what the two sides share, as in the plain pair: a side that leans or is round
    // counts with its whole face, because the shop mills the block to it.
    let touched = |a: V, far: f64| -> Vec<&Face> {
        let listed = brep.faces.iter();
        listed
            .filter(|f| shape.jaws_faces.contains(&f.id))
            .filter(|f| face_reach(f, a).is_some_and(|t| t > far - TOUCH))
            .collect()
    };
    let (one, other) = (touched(y, plus), touched(scale(y, -1.0), minus));
    let shared = |a: V| {
        let ([a0, a1], [b0, b1]) = (stretch(&one, a), stretch(&other, a));
        [a0.max(b0), a1.min(b1)]
    };
    let across = shared(x);
    if across[1] - across[0] < s.min_grip - TOUCH {
        // The two sides do not lie opposite each other: the jaws would turn the part.
        return Err(Refusal::NoOutline);
    }
    let (bottom, grip) = level(brep, z, shared(z), sizes);
    enough(grip, s)?;
    let mut faces: Vec<usize> = one.iter().chain(&other).map(|f| f.id).collect();
    faces.sort_unstable();
    faces.dedup();
    let middle = (across[0] + across[1]) / 2.0;
    let hw = sizes.jaw_w / 2.0;
    let t = sizes.jaw_t;
    let fixed = Solid::blank([-hw, 0.0, 0.0], [hw, t, sizes.jaw_h]);
    let movable = Solid::blank([-hw, -gap - t, 0.0], [hw, -gap, sizes.jaw_h]);
    let origin = add(add(scale(x, middle), scale(y, plus)), scale(z, bottom));
    Ok(Jaws {
        kind: JawType::Soft,
        frame: Frame { origin, x, y, z },
        fixed,
        movable,
        side: setup.side.clone(),
        faces,
        grip_height: grip,
        grip_length: sizes.jaw_w.min(across[1] - across[0]),
    })
}

/// Where the bottom of the jaws lies along `z`, and how much of the stretch `held` of the part they
/// touch. The part is raised on parallels until the top of the jaws is level with the top of what
/// they hold, so that they do not stand in the way of the tool; a part higher than the jaws stands
/// on the bed of the vise, at the bottom of the jaws.
fn level(brep: &Brep, z: V, held: [f64; 2], sizes: &Sizes) -> (f64, f64) {
    let top = held[1].min(lowest(brep, z) + sizes.jaw_h);
    let bottom = top - sizes.jaw_h;
    (bottom, top - bottom.max(held[0]))
}

/// From where to where the faces reach along `a`.
fn stretch(faces: &[&Face], a: V) -> [f64; 2] {
    let points = faces.iter().flat_map(|f| f.vertices.iter());
    points
        .map(|v| dot(*v, a))
        .fold([f64::MAX, f64::MIN], |[lo, hi], t| [lo.min(t), hi.max(t)])
}

/// The jaws touch at least the grip of the settings.
fn enough(grip: f64, s: &Settings) -> Result<(), Refusal> {
    let min = s.min_grip;
    let grip = grip.max(0.0);
    (grip >= min - TOUCH)
        .then_some(())
        .ok_or(Refusal::LowGrip { grip, min })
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

/// How far a V jaw closes on a bar of radius `r` that touches the fixed jaw at `y = 0`: the `y` of
/// its face, and half the width of the V where the bar touches it. A bar that fits in the groove
/// (`depth` deep, `half` its half angle) touches the flanks; a larger one touches the two edges
/// where the flanks meet the face.
fn v_closes(r: f64, depth: f64, half: f64) -> (f64, f64) {
    let (edge, flank) = (depth * half.tan(), r * half.cos());
    if flank <= edge {
        (depth - r * (1.0 + 1.0 / half.sin()), flank)
    } else {
        (-r - (r * r - edge * edge).sqrt(), edge)
    }
}

/// The V jaws: a plain fixed jaw and a V jaw whose groove centres the round stock. A bar standing
/// with its axis along the tool sits in the vertical V; one lying square to it sits in the
/// horizontal V. The bar touches the fixed jaw's face, so its centre is one radius off it.
pub(crate) fn v_jaws(
    brep: &Brep,
    (setup, later): (&Setup, &[usize]),
    s: &Settings,
    sizes: &Sizes,
) -> Result<Jaws, Refusal> {
    let taken = [&setup.faces[..], later].concat();
    let round = holdgeo::round_stock(brep, setup.direction, &setup.faces, &taken, s.min_grip)
        .filter(|r| r.v_jaw)
        .ok_or(Refusal::NoRound)?;
    let (stock, standing) = (&round.stock, round.standing);
    let r = stock.radius;
    let z = unit(setup.direction);
    let half = sizes.v_angle_deg.to_radians() / 2.0;
    let (depth, apex_z) = if standing {
        (sizes.vv_d, 0.0)
    } else {
        (sizes.vh_d, sizes.vh_z)
    };
    let (y_face, touch) = v_closes(r, depth, half);
    // A thinner bar lets the two jaws meet before they hold it. A thicker one is wider than the
    // vise opens, or, when it lies, reaches below the jaws into the bed of the vise.
    let min = 2.0 * depth / (1.0 + 1.0 / half.sin());
    let max = if standing {
        s.vise_width
    } else {
        s.vise_width.min(2.0 * sizes.vh_z)
    };
    if y_face > -TOUCH || 2.0 * r > max + 1e-6 {
        let size = 2.0 * r;
        return Err(Refusal::RoundSize { size, min, max });
    }
    let x = if standing {
        square_to(z).0
    } else {
        unit(sub(stock.axis, scale(z, dot(stock.axis, z))))
    };
    let y = unit(cross(z, x));
    // The round faces along the axis of the stock.
    let axis = if standing { z } else { x };
    let round: Vec<&Face> = (brep.faces.iter())
        .filter(|f| stock.faces.contains(&f.id))
        .collect();
    let held = stretch(&round, axis);
    let o = stock.origin;
    let (at, grip_height, grip_length) = if standing {
        let (bottom, grip) = level(brep, z, held, sizes);
        enough(grip, s)?;
        let on_axis = sub(o, scale(z, dot(o, z)));
        (add(on_axis, scale(z, bottom)), grip, 2.0 * touch)
    } else {
        let middle = (held[0] + held[1]) / 2.0;
        let on_axis = add(o, scale(x, middle - dot(o, x)));
        let long = sizes.jaw_w.min(held[1] - held[0]);
        (sub(on_axis, scale(z, apex_z)), 2.0 * touch, long)
    };
    let hw = sizes.jaw_w / 2.0;
    let y_apex = y_face - depth;
    let fixed = Solid::blank([-hw, 0.0, 0.0], [hw, sizes.jaw_t, sizes.jaw_h]);
    let movable = Solid::blank([-hw, y_face - sizes.jaw_t, 0.0], [hw, y_face, sizes.jaw_h])
        .cut(Cut::Wedge {
            apex: [0.0, y_apex, apex_z],
            axis: if standing {
                [0.0, 0.0, 1.0]
            } else {
                [1.0, 0.0, 0.0]
            },
            half,
        })
        .cut(v_relief(y_apex, apex_z, standing, sizes));
    Ok(Jaws {
        kind: JawType::V,
        frame: Frame {
            origin: add(at, scale(y, r)),
            x,
            y,
            z,
        },
        fixed,
        movable,
        side: setup.side.clone(),
        faces: stock.faces.clone(),
        grip_height,
        grip_length,
    })
}

/// The part's lowest coordinate along a direction (mm).
fn lowest(brep: &Brep, d: V) -> f64 {
    let points = brep.faces.iter().flat_map(|f| f.vertices.iter());
    points.map(|v| dot(*v, d)).fold(f64::MAX, f64::min)
}

#[cfg(test)]
#[path = "jaws_fit_tests.rs"]
mod tests;
