//! Room for the tap below the full thread of a blind hole (MACH-THREAD, CamCraftLabs#616): the
//! clearance that a plug tap and a bottoming tap need under the full thread, the deepest full
//! thread a blind hole allows with each, and the finding when the hole is too shallow.
//! Provenance: the rule (a blind tapped hole is drilled deeper than its full thread by the length
//! of the tap's tapered start; a plug tap is the first choice, a bottoming tap only when there is
//! no room) and the 1/4-20 clearances (10.2 mm plug, 5.8 mm bottoming) are from MIL-HDBK-727,
//! Design Guidance for Producibility (5 April 1984), pp. 4-97 to 4-99, as CamCraftLabs#616 gives
//! them, in our own words. Its tables are inch only, and this module holds only the 1/4-20 row
//! that the issue gives. Every other thread keeps the rule this check had before: the tapered
//! start is 5 pitches long on a plug tap and 1.5 on a bottoming tap (plug taps have 3 to 5
//! threads of taper, bottoming taps 1 to 1.5: general tapping practice), no table value.

use crate::threads::Thread;
use findings::Severity;

/// A tap by the length of its tapered start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TapKind {
    /// 3 to 5 threads of taper: the first choice.
    Plug,
    /// 1 to 1.5 threads of taper: only when a plug tap has no room.
    Bottoming,
}

/// The tapered start of a plug tap, in pitches, where no table value is known.
pub const PLUG_PITCHES: f64 = 5.0;
/// The tapered start of a bottoming tap, in pitches, where no table value is known.
pub const BOTTOMING_PITCHES: f64 = 1.5;

/// The clearance below the full thread, mm: (major diameter, pitch, plug tap, bottoming tap).
/// MIL-HDBK-727 Table 4-48, the 1/4-20 UNC row as CamCraftLabs#616 gives it. Add a row only
/// with its source.
const TABLE: [(f64, f64, f64, f64); 1] = [(0.25 * 25.4, 25.4 / 20.0, 10.2, 5.8)];

/// The table's clearances (plug, bottoming) of thread `t`, mm, when the table has its row.
pub fn table_row(t: &Thread) -> Option<(f64, f64)> {
    if t.pipe {
        return None;
    }
    TABLE
        .iter()
        .find(|r| (r.0 - t.dia_mm).abs() < 1e-3 && (r.1 - t.pitch_mm).abs() < 1e-3)
        .map(|r| (r.2, r.3))
}

/// The clearance tap `tap` needs below the full thread of `t`, mm.
pub fn clearance(t: &Thread, tap: TapKind) -> f64 {
    match (table_row(t), tap) {
        (Some((plug, _)), TapKind::Plug) => plug,
        (Some((_, bottoming)), TapKind::Bottoming) => bottoming,
        (None, TapKind::Plug) => PLUG_PITCHES * t.pitch_mm,
        (None, TapKind::Bottoming) => BOTTOMING_PITCHES * t.pitch_mm,
    }
}

/// The deepest full thread of `t` that a blind hole `hole` mm deep allows with `tap`, mm (0 when
/// the hole leaves no room at all).
pub fn deepest(t: &Thread, hole: f64, tap: TapKind) -> f64 {
    (hole - clearance(t, tap)).max(0.0)
}

/// A length in mm as text: at most two decimals, no trailing zeros (`13`, `12.7`, `5.11`).
fn mm(x: f64) -> String {
    let s = format!("{x:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// A finding of the room below a blind thread.
#[derive(Debug, Clone, PartialEq)]
pub struct Room {
    pub severity: Severity,
    pub what: String,
    pub measure: Option<(String, String)>,
    pub why: String,
}

/// The finding of a thread `depth` mm deep in a blind hole `hole` mm deep, or `None` when a plug
/// tap has room.
pub fn check(t: &Thread, depth: f64, hole: f64) -> Option<Room> {
    if hole < depth - 1e-9 {
        return Some(Room {
            severity: Severity::Costly,
            what: format!(
                "the hole ({} mm) is shallower than the thread ({} mm)",
                mm(hole),
                mm(depth)
            ),
            measure: None,
            why: "The thread cannot be deeper than its hole.".into(),
        });
    }
    let plug = clearance(t, TapKind::Plug);
    let bottoming = clearance(t, TapKind::Bottoming);
    let room = hole - depth;
    let fits = format!(
        " The deepest full thread this hole allows: {:.1} mm with a plug tap, {:.1} mm with a bottoming tap.",
        deepest(t, hole, TapKind::Plug),
        deepest(t, hole, TapKind::Bottoming)
    );
    let costly = room < bottoming - 1e-9;
    if !costly && room >= plug - 1e-9 {
        return None;
    }
    let severity = if costly {
        Severity::Costly
    } else {
        Severity::Note
    };
    let mut r = match table_row(t) {
        Some(_) => {
            let what = if costly {
                "too little even for a bottoming tap"
            } else {
                "a bottoming tap only"
            };
            let (measure, limit) = if costly {
                (
                    format!("{room:.1} mm"),
                    format!("{bottoming} mm or more (bottoming tap); {plug} mm for a plug tap"),
                )
            } else {
                (
                    format!("{room:.1} mm"),
                    format!("{plug} mm or more for a plug tap"),
                )
            };
            Room {
                severity,
                what: format!("blind hole with {room:.1} mm of room below the thread: {what}"),
                measure: Some((measure, limit)),
                why: format!(
                    "The drill goes deeper than the full thread by the tap's tapered start: {plug} mm for a plug tap, the first choice, and {bottoming} mm for a bottoming tap, used only when a plug tap has no room (MIL-HDBK-727, p. 4-98)."
                ),
            }
        }
        None => {
            let pitches = room / t.pitch_mm;
            let what = format!("blind hole with {pitches:.1} threads of room below the thread");
            if costly {
                Room {
                    severity,
                    what,
                    measure: Some((format!("{pitches:.1} pitches"), "1.5 pitches or more (bottoming tap); 5 for a plug tap alone".into())),
                    why: "Every tap has a tapered start that cuts no full thread: 1 to 1.5 threads on a bottoming tap, 3 to 5 on a plug tap.".into(),
                }
            } else {
                Room {
                    severity,
                    what,
                    measure: Some((format!("{pitches:.1} pitches"), "5 pitches or more for a plug tap alone".into())),
                    why: "A plug tap's tapered start is 3 to 5 threads long, so the last threads need a bottoming tap after it.".into(),
                }
            }
        }
    };
    r.why.push_str(&fits);
    Some(r)
}
