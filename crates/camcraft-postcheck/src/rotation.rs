//! The codes that a control refuses while a G68 rotation is active: a reference return, a change of
//! the coordinate system (FANUC) and a change of plane (FANUC, Haas). The rules and their facts
//! come from the binding; our own code (CamCraftLabs#663).

use camcraft_nclint::token::{Block, Code};

use crate::binding::Rule;
use crate::known::Mode;
use crate::run::{Ctx, fmt_num};
use crate::state::{Plane, g};

/// The state before the codes of a block.
pub(crate) struct Before {
    /// A G68 rotation in the plane is active.
    pub on: Mode<bool>,
    pub plane: Mode<Plane>,
}

/// Checks one block, after its codes have changed the state: a G69 in the block has ended the
/// rotation (FANUC takes it in a block with other commands).
pub(crate) fn check(cx: &mut Ctx<'_>, b: &Block, before: &Before) {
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
