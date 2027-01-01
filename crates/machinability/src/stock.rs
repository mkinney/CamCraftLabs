//! Part size against a stock block and against the machine travel.
//! Provenance: our own rule. The part must fit the stock in some orientation, and the travel the way it
//! stands in each setup: the side that is up gives its height (CamCraftLabs#1642).

use crate::brep::Brep;
use crate::geom::{V, add, cross, dot, len, scale, sub, unit};
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::settings::{Settings, label};
use crate::text::tr;

/// Sizes within this (mm) count as the same.
const TOL: f64 = 1e-6;

/// Whether a part of `size` is within the machine `travel` with the side `up` on top: its height within Z,
/// and its other two sizes within X and Y, either way round on the table. A part that is tilted counts
/// when it fits in some orientation: its height then depends on the fixture.
pub(crate) fn stands(size: V, up: V, travel: V) -> bool {
    let Some(k) = (0..3).find(|&k| up[k].abs() > 1.0 - 1e-9) else {
        return fits(size, travel);
    };
    let (a, b) = (size[(k + 1) % 3], size[(k + 2) % 3]);
    let lies = |x: f64, y: f64| a <= x + TOL && b <= y + TOL;
    size[k] <= travel[2] + TOL && (lies(travel[0], travel[1]) || lies(travel[1], travel[0]))
}

/// Whether the part, as it stands with `up` on top, is within the machine `travel`, also when it is tilted
/// (CamCraftLabs#1644): its corners are measured along `up` and across it, so nothing is left to the fixture.
/// On the table it lies with one axis of the file level, either way round.
pub(crate) fn stands_tilted(brep: &Brep, up: V, travel: V) -> bool {
    let along = |d: V| {
        let all = brep.faces.iter().flat_map(|f| &f.vertices);
        let (lo, hi) = all.fold((f64::MAX, f64::MIN), |(lo, hi), v| {
            (lo.min(dot(*v, d)), hi.max(dot(*v, d)))
        });
        hi - lo
    };
    let up = unit(up);
    let lies = |x: f64, y: f64| x <= travel[0] + TOL && y <= travel[1] + TOL;
    let axes: [V; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let level = axes.map(|k| cross(up, k));
    along(up) <= travel[2] + TOL
        && level.iter().filter(|a| len(**a) > 1e-3).any(|a| {
            let a = unit(*a);
            let (x, y) = (along(a), along(cross(up, a)));
            lies(x, y) || lies(y, x)
        })
}

/// The sides of `ups` with which the part does not fit the travel of `s`; none without a travel.
pub(crate) fn too_large(brep: &Brep, s: &Settings, ups: &[V]) -> Vec<V> {
    let (lo, hi) = brep.bbox();
    let over = |up: &V| s.travel.is_some_and(|t| !stands(sub(hi, lo), *up, t));
    ups.iter().copied().filter(over).collect()
}

/// True when the sorted sizes of the part each fit the sorted sizes of the box.
fn fits(part: V, boxed: V) -> bool {
    let (mut a, mut b) = (part, boxed);
    a.sort_by(f64::total_cmp);
    b.sort_by(f64::total_cmp);
    (0..3).all(|k| a[k] <= b[k] + TOL)
}

/// The findings for the part, whose setups have the sides `s.directions` up.
pub fn check(rules: &Rules, brep: &Brep, s: &Settings) -> Vec<Hit> {
    let (lo, hi) = brep.bbox();
    let size = sub(hi, lo);
    let at = scale(add(lo, hi), 0.5);
    let mut out = Vec::new();
    let over = too_large(brep, s, &s.directions);
    let up: Vec<String> = over.iter().map(|d| label(*d)).collect();
    for (rule, limit) in [("MACH-STOCK", s.stock), ("MACH-TRAVEL", s.travel)] {
        let Some(l) = limit else { continue };
        let is_travel = rule == "MACH-TRAVEL";
        let (part, limit) = (p3(size), p3(l));
        let what = match (fits(size, l), is_travel) {
            (true, true) if !up.is_empty() => {
                let sides = up.join(", ");
                Some(tr!(
                    "stock.travel.up.what",
                    part = part,
                    limit = limit,
                    sides = sides
                ))
            }
            (true, _) => None,
            (false, true) => Some(tr!("stock.travel.what", part = part, limit = limit)),
            (false, false) => Some(tr!("stock.what", part = part, limit = limit)),
        };
        if let Some(what) = what {
            out.push(hit(
                rules,
                HitSpec {
                    rule,
                    severity: None,
                    what,
                    detail: tr!("place.whole", at = p3(at)),
                    measure: Some((part, limit)),
                    extra: String::new(),
                    faces: Vec::new(),
                    at,
                },
            ));
        }
    }
    out
}
