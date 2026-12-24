//! The tool directions of a rating: the named choices, how a choice is read, and their names in
//! words. Provenance: our own choices (docs/machinability.md).

use crate::geom::{V, unit};
use crate::text::{f2, one_or, t, tr};

/// 3-axis, one setup: the tool comes from the top (+Z) only. The default.
pub fn top_only() -> Vec<V> {
    vec![[0.0, 0.0, 1.0]]
}

/// 3-axis with the part flipped in the vise: any of the 6 sides, one setup each.
pub fn six_axes() -> Vec<V> {
    vec![
        [0.0, 0.0, 1.0],
        [0.0, 0.0, -1.0],
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
    ]
}

/// The rotary axis of a 4-axis indexer: A turns the part around X, B around Y.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rotary {
    A,
    B,
}

/// 4-axis indexing: the directions square to the rotary axis at 45 degree steps, starting from
/// the top (+Z). With `reclamp` the two ends of the rotary axis are added (the part is
/// clamped again to reach them, one more setup each).
pub fn four_axis(axis: Rotary, reclamp: bool) -> Vec<V> {
    let h = std::f64::consts::FRAC_1_SQRT_2;
    // (sin, cos) of 0, 45, ... 315 degrees, exact at the axes.
    let steps = [
        (0.0, 1.0),
        (h, h),
        (1.0, 0.0),
        (h, -h),
        (0.0, -1.0),
        (-h, -h),
        (-1.0, 0.0),
        (-h, h),
    ];
    // A around X turns +Z towards -Y (front); B around Y turns +Z towards +X (right).
    let mut v: Vec<V> = steps
        .iter()
        .map(|&(s, c)| match axis {
            Rotary::A => [0.0, -s, c],
            Rotary::B => [s, 0.0, c],
        })
        .collect();
    if reclamp {
        let k = if axis == Rotary::A { 0 } else { 1 };
        for sign in [1.0, -1.0] {
            let mut d = [0.0; 3];
            d[k] = sign;
            v.push(d);
        }
    }
    v
}

/// The most tool directions of one rating.
const MAX_DIRECTIONS: usize = 18;

/// Reads a choice of tool directions:
/// `top` (also `3axis`, the default: +Z only), `6` (also `flip`: the six sides, several setups),
/// `4axis` (also `4axis-a`; `4axis-b` for a B axis around Y; a `-reclamp` suffix adds the ends of
/// the rotary axis), `3+2` (the six sides and the twelve 45 degree directions between them),
/// or a list such as `+z,-x,+y`.
pub fn parse_directions(text: &str) -> Result<Vec<V>, String> {
    let choice = text.trim().to_ascii_lowercase();
    match choice.as_str() {
        "" | "default" | "top" | "3axis" | "3-axis" => return Ok(top_only()),
        "6" | "flip" | "6sides" => return Ok(six_axes()),
        "4axis" | "4axis-a" => return Ok(four_axis(Rotary::A, false)),
        "4axis-b" => return Ok(four_axis(Rotary::B, false)),
        "4axis-reclamp" | "4axis-a-reclamp" => return Ok(four_axis(Rotary::A, true)),
        "4axis-b-reclamp" => return Ok(four_axis(Rotary::B, true)),
        "3+2" => {
            let mut v = six_axes();
            for (a, b) in [(0, 1), (0, 2), (1, 2)] {
                for sa in [-1.0, 1.0] {
                    for sb in [-1.0, 1.0] {
                        let mut d = [0.0; 3];
                        d[a] = sa;
                        d[b] = sb;
                        v.push(unit(d));
                    }
                }
            }
            return Ok(v);
        }
        _ => {}
    }
    let mut out = Vec::new();
    for w in choice.split(',') {
        let w = w.trim();
        let (sign, axis) = match w.as_bytes() {
            [b'+', a] => (1.0, *a),
            [b'-', a] => (-1.0, *a),
            [a] => (1.0, *a),
            _ => return Err(tr!("set.direction.form", text = w)),
        };
        let k = match axis {
            b'x' => 0,
            b'y' => 1,
            b'z' => 2,
            _ => return Err(tr!("set.direction.axis", text = w)),
        };
        let mut d = [0.0; 3];
        d[k] = sign;
        if !out.contains(&d) {
            out.push(d);
        }
    }
    if out.is_empty() {
        return Err(t("set.direction.none").into());
    }
    if out.len() > MAX_DIRECTIONS {
        return Err(tr!("set.direction.too_many", n = MAX_DIRECTIONS));
    }
    Ok(out)
}

/// The side a direction comes from, in plain words: `top` (+Z), `bottom` (-Z), `front` (-Y),
/// `back` (+Y), `right` (+X), `left` (-X), as the views of the picture. A direction at 45 degrees
/// between two sides joins them (`top-front`); any other gives its three components.
pub fn label(d: V) -> String {
    // Checked in the order Z, Y, X, so that `top-front` reads as people say it.
    let sides = [
        (2, "side.top", "side.bottom"),
        (1, "side.back", "side.front"),
        (0, "side.right", "side.left"),
    ];
    let mut words = Vec::new();
    let mut size = None;
    for (k, plus, minus) in sides {
        if d[k].abs() < 1e-6 {
            continue;
        }
        if size.is_some_and(|m: f64| (m - d[k].abs()).abs() > 1e-6) {
            words.clear();
            break;
        }
        size = Some(d[k].abs());
        words.push(if d[k] > 0.0 { plus } else { minus });
    }
    match words.as_slice() {
        [one] => t(one).into(),
        [a, b] => tr!("side.between", a = t(a), b = t(b)),
        _ => format!("({}, {}, {})", f2(d[0]), f2(d[1]), f2(d[2])),
    }
}

/// The score line's setups text: `1 setup: top`, `2 setups: top, bottom`.
pub fn setups_text(names: &[String]) -> String {
    let n = names.len();
    let id = match n {
        0 => "setups.sides.none",
        _ => one_or(n, "setups.sides.one", "setups.sides.other"),
    };
    tr!(id, n = n, sides = names.join(", "))
}
