//! Part size against a stock block and against the machine travel.
//! Provenance: our own rule (the part must fit, in some orientation).

use crate::brep::Brep;
use crate::geom::{V, add, scale, sub};
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::settings::Settings;
use crate::text::tr;

/// True when the sorted sizes of the part each fit the sorted sizes of the box.
fn fits(part: V, boxed: V) -> bool {
    let (mut a, mut b) = (part, boxed);
    a.sort_by(f64::total_cmp);
    b.sort_by(f64::total_cmp);
    (0..3).all(|k| a[k] <= b[k] + 1e-6)
}

pub fn check(rules: &Rules, brep: &Brep, s: &Settings) -> Vec<Hit> {
    let (lo, hi) = brep.bbox();
    let size = sub(hi, lo);
    let at = scale(add(lo, hi), 0.5);
    let mut out = Vec::new();
    for (rule, limit, what) in [
        ("MACH-STOCK", s.stock, "stock.what"),
        ("MACH-TRAVEL", s.travel, "stock.travel.what"),
    ] {
        let Some(l) = limit else { continue };
        if !fits(size, l) {
            out.push(hit(
                rules,
                HitSpec {
                    rule,
                    severity: None,
                    what: tr!(what, part = p3(size), limit = p3(l)),
                    detail: tr!("place.whole", at = rules.at(at)),
                    measure: Some((p3(size), p3(l))),
                    extra: String::new(),
                    faces: Vec::new(),
                    at,
                },
            ));
        }
    }
    out
}
