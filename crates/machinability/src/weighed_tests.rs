//! Three pairs that each give way to the next one still leave a grip (CamCraftLabs#1262).
//! Provenance: our own test.

use super::*;
use crate::pair::every;

/// A pair that this vise takes, with this much contact that fills this much of its box.
fn weighed(pair: &Pair, area: f64, fill: f64, firm: bool) -> Weighed<'_> {
    Weighed {
        pair,
        when: When::Now,
        area,
        high: 10.0,
        stretch: 10.0,
        low: firm,
        whole: false,
        hollow: false,
        firm,
        fill,
    }
}

#[test]
fn three_pairs_in_a_circle_leave_the_one_that_counts_most() {
    let root = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/machinability/parts"
    );
    let b = crate::reader::load(&format!("{root}/machinability_demo.brep.json")).expect("load");
    let pairs = every(&b, [1.0, 0.0, 0.0], &[], 3.0);
    let pair = pairs.first().expect("a pair");
    // The firm rim keeps its place against the emptier tips, the tips have more contact than the
    // boss, and the boss is fuller than the rim and has more contact.
    let rim = weighed(pair, 100.0, 0.2, true);
    let tips = weighed(pair, 150.0, 0.1, false);
    let boss = weighed(pair, 120.0, 0.9, false);
    assert!(tips.gives_way(&rim, true) && boss.gives_way(&tips, true));
    assert!(rim.gives_way(&boss, true));
    for left in [[&rim, &tips, &boss], [&boss, &tips, &rim]] {
        assert!(best(&left).is_some_and(|p| p.firm));
    }
    // Without the tips there is no circle: the boss is the grip.
    assert!(best(&[&rim, &boss]).is_some_and(|p| !p.firm));
}
