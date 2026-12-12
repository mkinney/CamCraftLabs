//! The moves of one operation as the project caches them, and the plain
//! geometry of a move (length, points along it, the material it opens).
//! Provenance: our own geometry; the cached-move layout
//! (`operation.cache.moves` with `kind`, `from`, `to`, `feed`, `arc`, and
//! the tilt keys `axis` and `rotary`) is read from CamCraft's project file
//! (`crates/app/src/project/entity.rs`, main `f35e20fa`). A cache in the
//! packed form (`cache_gz`) is not read: the checks that need it stay off.

use serde_json::Value;

/// The centre of an arc in XY and whether it runs counter-clockwise.
pub(crate) type Arc = Option<([f64; 2], bool)>;

/// One cached move, in the setup's own frame (the frame of its stock and
/// fixtures), mm.
pub(crate) struct Move {
    pub rapid: bool,
    pub plunge: bool,
    pub from: [f64; 3],
    pub to: [f64; 3],
    pub feed: Option<f64>,
    pub arc: Arc,
}

/// The cached path of one operation.
pub(crate) struct Path {
    pub moves: Vec<Move>,
    /// The dwell of its drill cycles, seconds.
    pub dwell: f64,
    /// False when a move tilts the tool, turns the work or runs an arc
    /// outside the XY plane: the checks of plain 3-axis work then stay off.
    pub plain: bool,
}

fn point(v: &Value) -> Option<[f64; 3]> {
    let c = v.as_array().filter(|c| c.len() == 3)?;
    let p = [c[0].as_f64()?, c[1].as_f64()?, c[2].as_f64()?];
    p.iter().all(|x| x.is_finite()).then_some(p)
}

/// The cached path of an operation entity; `None` when it has none that can
/// be read whole.
pub(crate) fn path(entity: &Value) -> Option<Path> {
    let cache = &entity["operation"]["cache"];
    let mut plain = true;
    let mut moves = Vec::new();
    for m in cache["moves"].as_array()? {
        let kind = m["kind"].as_str()?;
        let arc = match m["arc"].as_object() {
            None => None,
            Some(a) => {
                if a.get("plane").is_some() {
                    plain = false;
                }
                let c = a.get("center")?;
                Some(([c[0].as_f64()?, c[1].as_f64()?], a.get("ccw")?.as_bool()?))
            }
        };
        let upright =
            m["axis"].is_null() || point(&m["axis"]).is_some_and(|a| (a[2] - 1.0).abs() < 1e-9);
        if !upright || !m["rotary"].is_null() {
            plain = false;
        }
        moves.push(Move {
            rapid: kind == "rapid",
            plunge: kind == "plunge",
            from: point(&m["from"])?,
            to: point(&m["to"])?,
            feed: m["feed"].as_f64(),
            arc,
        });
    }
    let dwell = cache["cycles"].as_array().map_or(0.0, |c| {
        c.iter().filter_map(|c| c["dwell"].as_f64()).sum::<f64>()
    });
    Some(Path {
        moves,
        dwell,
        plain,
    })
}

/// The radius, start angle and sweep (signed) of an XY arc.
fn sweep(from: [f64; 3], to: [f64; 3], (center, ccw): ([f64; 2], bool)) -> (f64, f64, f64) {
    let tau = std::f64::consts::TAU;
    let a0 = (from[1] - center[1]).atan2(from[0] - center[0]);
    let a1 = (to[1] - center[1]).atan2(to[0] - center[0]);
    let turn = if ccw { a1 - a0 } else { a0 - a1 }.rem_euclid(tau);
    let turn = if turn < 1e-9 { tau } else { turn };
    let r = (from[0] - center[0]).hypot(from[1] - center[1]);
    (r, a0, if ccw { turn } else { -turn })
}

/// The length of a move, mm: the chord of a straight one, the arc of a
/// circular one (with its Z rise).
pub(crate) fn length(from: [f64; 3], to: [f64; 3], arc: Arc) -> f64 {
    let dz = to[2] - from[2];
    match arc {
        None => (to[0] - from[0]).hypot(to[1] - from[1]).hypot(dz),
        Some(a) => {
            let (r, _, turn) = sweep(from, to, a);
            if r < 1e-9 {
                return dz.abs();
            }
            (r * turn).hypot(dz)
        }
    }
}

/// Points along a move, both ends with it, at most `step` apart.
pub(crate) fn points(from: [f64; 3], to: [f64; 3], arc: Arc, step: f64) -> Vec<[f64; 3]> {
    let n = (length(from, to, arc) / step).ceil().clamp(1.0, 1e6) as usize;
    (0..=n)
        .map(|k| {
            if k == n {
                return to;
            }
            let t = k as f64 / n as f64;
            let z = from[2] + (to[2] - from[2]) * t;
            match arc {
                None => [
                    from[0] + (to[0] - from[0]) * t,
                    from[1] + (to[1] - from[1]) * t,
                    z,
                ],
                Some(a) => {
                    let (r, a0, turn) = sweep(from, to, a);
                    let (s, c) = (a0 + turn * t).sin_cos();
                    [a.0[0] + r * c, a.0[1] + r * s, z]
                }
            }
        })
        .collect()
}

/// Slack of the opened-material test, mm. It is on the side of "opened":
/// the chords of an arc and the program's rounding stay inside it.
const OPEN_SLACK: f64 = 0.05;

/// The material that the cuts so far have opened, as the straight pieces
/// the tool's tip ran and the tool's radius on each.
#[derive(Default)]
pub(crate) struct Opened {
    cuts: Vec<([f64; 3], [f64; 3], f64)>,
}

impl Opened {
    /// Adds a cutting move of a tool with radius `r`.
    pub(crate) fn cut(&mut self, from: [f64; 3], to: [f64; 3], arc: Arc, r: f64) {
        if arc.is_none() {
            self.cuts.push((from, to, r));
            return;
        }
        for w in points(from, to, arc, 0.5).windows(2) {
            self.cuts.push((w[0], w[1], r));
        }
    }

    /// True when a cut so far can have removed the material at `p`: the
    /// tool passed within its radius of it, at its height or lower. A ball
    /// or a cone removes less than this, so a `false` is sound and a `true`
    /// is not a proof.
    pub(crate) fn at(&self, p: [f64; 3]) -> bool {
        // The latest cuts first: a link runs where the tool has just been.
        self.cuts.iter().rev().any(|(a, b, r)| {
            let top = p[2] + OPEN_SLACK;
            // The part of the piece that runs at the height of `p` or lower.
            let (mut t0, mut t1) = (0.0f64, 1.0f64);
            let dz = b[2] - a[2];
            if dz.abs() < 1e-12 {
                if a[2] > top {
                    return false;
                }
            } else {
                let t = (top - a[2]) / dz;
                if dz > 0.0 {
                    t1 = t1.min(t);
                } else {
                    t0 = t0.max(t);
                }
                if t0 > t1 {
                    return false;
                }
            }
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l2 = dx * dx + dy * dy;
            let t = if l2 < 1e-18 {
                t0
            } else {
                (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2).clamp(t0, t1)
            };
            (a[0] + dx * t - p[0]).hypot(a[1] + dy * t - p[1]) <= r + OPEN_SLACK
        })
    }
}

/// True when `p` is inside the block by more than the slack.
pub(crate) fn inside(p: [f64; 3], (lo, hi): ([f64; 3], [f64; 3])) -> bool {
    (0..3).all(|i| p[i] > lo[i] + OPEN_SLACK && p[i] < hi[i] - OPEN_SLACK)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn an_arc_is_measured_and_sampled_on_its_circle() {
        let arc = Some(([0.0, 0.0], true));
        let (a, b) = ([5.0, 0.0, 0.0], [-5.0, 0.0, 0.0]);
        assert!((length(a, b, arc) - 5.0 * std::f64::consts::PI).abs() < 1e-9);
        let pts = points(a, b, arc, 0.5);
        assert!(pts.iter().all(|p| (p[0].hypot(p[1]) - 5.0).abs() < 1e-9));
        assert!(pts.iter().any(|p| p[1] > 4.9), "the upper half, CCW");
        assert_eq!(pts.last(), Some(&b));
    }

    #[test]
    fn a_cut_opens_its_own_height_and_above_within_the_tool_radius() {
        let mut o = Opened::default();
        o.cut([0.0, 0.0, 5.0], [10.0, 0.0, 5.0], None, 3.0);
        assert!(o.at([5.0, 2.9, 5.0]));
        assert!(o.at([5.0, 0.0, 9.0]));
        assert!(!o.at([5.0, 0.0, 4.0]), "below the cut");
        assert!(!o.at([5.0, 3.2, 5.0]), "past the radius");
        // A ramp opens a height only where it has come down to it.
        let mut o = Opened::default();
        o.cut([0.0, 0.0, 10.0], [10.0, 0.0, 0.0], None, 1.0);
        assert!(o.at([9.0, 0.0, 5.0]));
        assert!(!o.at([1.0, 0.0, 5.0]));
    }

    #[test]
    fn a_tilted_path_is_not_plain_and_a_packed_one_is_not_read() {
        let mv = |extra: Value| {
            let mut m = json!({ "kind": "feed", "from": [0.0, 0.0, 0.0], "to": [1.0, 0.0, 0.0] });
            for (k, v) in extra.as_object().unwrap() {
                m[k] = v.clone();
            }
            json!({ "operation": { "cache": { "moves": [m] } } })
        };
        assert!(path(&mv(json!({}))).unwrap().plain);
        assert!(path(&mv(json!({ "axis": [0.0, 0.0, 1.0] }))).unwrap().plain);
        assert!(!path(&mv(json!({ "axis": [1.0, 0.0, 0.0] }))).unwrap().plain);
        assert!(!path(&mv(json!({ "rotary": 90.0 }))).unwrap().plain);
        assert!(path(&json!({ "operation": { "cache_gz": "H4sI" } })).is_none());
    }
}
