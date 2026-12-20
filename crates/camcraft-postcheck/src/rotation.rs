//! The G68 rotation in the plane: the codes that a control refuses while it is active (a reference
//! return, a change of the coordinate system or of the plane, scaling, mirror image), a G68 under
//! scaling and cutter compensation, and the first move after its G69. The rules and their facts
//! come from the binding; our own code (CamCraftLabs#663).

use camcraft_nclint::token::{Block, Code};

use crate::binding::Rule;
use crate::comp::words_owned;
use crate::known::{Mode, has_geometry};
use crate::run::{Ctx, fmt_num};
use crate::state::{AXES, CENTRE, Effects, Plane, State, g, has_axis};

/// The state before the codes of a block.
pub(crate) struct Before {
    /// A G68 rotation in the plane is active.
    on: Mode<bool>,
    plane: Mode<Plane>,
    scaling: Mode<bool>,
    comp: Mode<bool>,
}

impl Before {
    pub fn of(s: &State) -> Self {
        Self {
            on: s.transforms.plane_rotation(),
            plane: s.plane,
            scaling: s.transforms.scaling(),
            comp: s.comp,
        }
    }
}

/// Checks one block, after its codes have changed the state and before its motion.
pub(crate) fn check(cx: &mut Ctx<'_>, b: &Block, fx: &Effects, before: &Before) {
    refused_codes(cx, b, before);
    start_in_scaled_comp(cx, b, before);
    move_after_cancel(cx, b, fx);
}

/// The codes that the control refuses while the rotation is active. A G69 in the block has ended
/// the rotation (FANUC takes it in a block with other commands).
fn refused_codes(cx: &mut Ctx<'_>, b: &Block, before: &Before) {
    let after = cx.state.transforms.plane_rotation();
    if after == Mode::Set(false) {
        return;
    }
    let sure = before.on == Mode::Set(true) && after == Mode::Set(true);
    let starts_here = before.on == Mode::Set(false);
    let hits: Vec<(&Rule, Code)> = cx
        .rules()
        .filter(|(r, _)| {
            matches!(
                r,
                Rule::CodeInRotation { .. } | Rule::PlaneInRotation { .. }
            )
        })
        .filter_map(|(r, codes)| Some((r, *codes.iter().find(|c| refused(b, **c))?)))
        .collect();
    for (rule, code) in hits {
        let name = format!("{}{}", code.0, fmt_num(code.1));
        if let Rule::PlaneInRotation { .. } = rule {
            if starts_here {
                // The plane code and the G68 that it belongs to.
                continue;
            }
            if sure && before.plane.get().is_some() && before.plane != cx.state.plane {
                let msg = format!("change of plane to {name} while the G68 rotation is active");
                cx.emit(rule, "plane-in-rotation", b.line, msg);
                continue;
            }
            let why = format!("{name}: not known to be a change of plane in a G68 rotation");
            cx.report.skip(b.line, why);
        } else if sure {
            let msg = format!("{name} while the G68 rotation is active: no G69");
            cx.emit(rule, "code-in-rotation", b.line, msg);
        } else if starts_here {
            let why = format!("{name} in the block that starts the G68 rotation: not checked");
            cx.report.skip(b.line, why);
        } else {
            let why = format!("{name}: not known whether a G68 rotation in the plane is active");
            cx.report.skip(b.line, why);
        }
    }
}

/// The block has `c` in the sense of the rules. A G92 with S and no axis word is the limit of the
/// spindle speed, not a change of the coordinate system.
fn refused(b: &Block, c: Code) -> bool {
    let clamp = c == g(920) && b.has('S') && !"XYZABCUVW".chars().any(|l| b.has(l));
    b.has_code(c) && !clamp
}

/// A G68 while scaling and cutter radius compensation are both on.
fn start_in_scaled_comp(cx: &mut Ctx<'_>, b: &Block, before: &Before) {
    if !b.has_code(g(680)) {
        return;
    }
    let now = Before::of(&cx.state);
    let off = |m: Mode<bool>| matches!(m, Mode::Unset | Mode::Set(false));
    let modes = [(before.scaling, now.scaling), (before.comp, now.comp)];
    if modes.iter().any(|(was, is)| off(*was) && off(*is)) {
        return;
    }
    let on = Mode::Set(true);
    // With I, J or K, G68 is a conversion in space, which the fact is not about.
    let sure = now.on == on && modes.iter().all(|(was, is)| *was == on && *is == on);
    cx.with_rules(
        |r| matches!(r, Rule::RotationInScaledComp { .. }),
        |cx, r| {
            if sure {
                let msg = "G68 while scaling (G51) and cutter radius compensation are both on";
                cx.emit(r, "rotation-in-scaled-comp", b.line, msg.into());
            } else {
                let why = "G68 with scaling and cutter compensation: not known whether both are on";
                cx.report.skip(b.line, why);
            }
        },
    );
}

/// The block is an arc with a centre word of the plane: it moves both axes of the plane, also with
/// no end point (a full circle). An arc with only R and no end point has no length.
fn centre_arc(b: &Block, motion: Option<Code>, plane: Option<Plane>) -> bool {
    let arc = motion == Some(g(20)) || motion == Some(g(30));
    let centre = match plane {
        Some(p) => {
            let (i, j) = p.axes();
            b.has(CENTRE[i]) || b.has(CENTRE[j])
        }
        None => CENTRE.iter().any(|c| b.has(*c)),
    };
    arc && centre
}

/// The first move in the plane after the G69 that ended a rotation is absolute.
fn move_after_cancel(cx: &mut Ctx<'_>, b: &Block, fx: &Effects) {
    let pending = cx.state.transforms.cancelled;
    if pending.is_unset() || !has_geometry(b) {
        return;
    }
    let returns = fx.axis_user == Some(g(280)) || fx.axis_user == Some(g(300));
    if fx.dwell || (fx.axis_user.is_some() && !returns) {
        // A time, or values for an offset: no move.
        return;
    }
    let owned = words_owned(fx);
    let motion = cx.state.motion.get();
    if fx.unread.is_some() || (motion.is_none() && !owned) {
        // The walk lists the block: it does not know whether it is a move.
        cx.state.transforms.doubt_cancelled();
        return;
    }
    let plane = match cx.state.plane {
        Mode::Unset => Some(Plane::Xy),
        p => p.get(),
    };
    let arc = !owned && centre_arc(b, motion, plane);
    if !(has_axis(b) || arc) || (motion == Some(g(800)) && !owned) {
        return;
    }
    let absolute = cx.state.absolute == Mode::Set(true);
    let in_plane = arc
        || plane.is_none_or(|p| {
            let (i, j) = p.axes();
            b.has(AXES[i]) || b.has(AXES[j])
        });
    let unsure = if !in_plane {
        // The axes that the rotation turned have not moved yet.
        if absolute {
            cx.state.transforms.doubt_cancelled();
        }
        if absolute || returns || fx.machine {
            return;
        }
        Some("incremental move across the plane after G69, before an absolute move: not checked")
    } else {
        cx.state.transforms.cancelled = Mode::Unset;
        if absolute {
            return;
        }
        if cx.state.absolute != Mode::Set(false) {
            Some("first move after G69: not known whether it is absolute (G90)")
        } else if b.has_code(g(690)) {
            Some("incremental move in the block of the G69: not checked")
        } else if returns || fx.machine {
            Some("G28, G30 or G53 in G91 as the first move after G69: not checked")
        } else if pending.is_unknown() || plane.is_none() {
            Some("incremental move: not known whether it is the first after a G68 rotation")
        } else {
            None
        }
    };
    cx.with_rules(
        |r| matches!(r, Rule::AbsoluteAfterRotation { .. }),
        |cx, r| match unsure {
            Some(why) => cx.report.skip(b.line, why),
            None => {
                let msg = "incremental move (G91) after G69 with no absolute move (G90) between";
                cx.emit(r, "absolute-after-rotation", b.line, msg.into());
            }
        },
    );
}
