//! The two ways up of a silicone mold (CamCraftLabs#961): up while the silicone is poured over
//! the master, and up while the mold is filled with what is cast. Each is chosen by itself. With
//! all six axes asked for, each pour is worked out with each axis up, and each has its own best.
//! Provenance: our own code; the air is `air`.

use crate::air::{Air, AirSettings, air};
use crate::catalog::{f2, tr};
use crate::rules::Rules;
use crate::settings::label;
use machinability::brep::Brep;
use machinability::geom::{V, dot};
use serde::Serialize;

/// The six ways up that are tried.
const AXES: [V; 6] = [
    [0.0, 0.0, 1.0],
    [0.0, 0.0, -1.0],
    [0.0, 1.0, 0.0],
    [0.0, -1.0, 0.0],
    [1.0, 0.0, 0.0],
    [-1.0, 0.0, 0.0],
];

/// The trapped air of each pour with one axis up: the silicone poured with it up, and the mold
/// filled with it up. The two are apart: neither depends on the other.
#[derive(Debug, Clone, Serialize)]
pub struct Direction {
    pub up: V,
    pub label: String,
    /// Pockets and their air in cm3: the silicone pour, then the casting.
    pub pockets: [usize; 2],
    pub air_cm3: [f64; 2],
    /// Space under the master that the board closes with this way up of the silicone pour, cm3:
    /// no trapped air, but the mold does not form it.
    pub board_cm3: f64,
}

/// The air of both pours as numbers. From 0.0, so that no pocket is 0 and not -0.
pub fn counted(a: &Air) -> ([usize; 2], [f64; 2]) {
    let volume = |p: &crate::air::Pour| p.pockets.iter().fold(0.0, |s, k| s + k.volume_cm3);
    (
        [a.silicone.pockets.len(), a.fill.pockets.len()],
        [volume(&a.silicone), volume(&a.fill)],
    )
}

/// The trapped air with each of the six axes up, the rest of `settings` as it is. A way up along
/// which the part cannot be measured is left out.
pub fn directions(rules: &Rules, brep: &Brep, settings: &AirSettings) -> Vec<Direction> {
    let one = |up: V| {
        let s = AirSettings {
            silicone_up: up,
            fill_up: Some(up),
            ..settings.clone()
        };
        let a = air(rules, brep, &s).ok()?;
        let (pockets, air_cm3) = counted(&a);
        Some(Direction {
            up,
            label: label(up),
            pockets,
            air_cm3,
            board_cm3: a.silicone.board_cm3,
        })
    };
    AXES.into_iter().filter_map(one).collect()
}

/// The lowest point of the part along `up`, and its height that way, mm.
pub fn span(brep: &Brep, up: V) -> (f64, f64) {
    let heights = brep.faces.iter().flat_map(|f| f.vertices.iter());
    let (lo, hi) = heights.fold((f64::MAX, f64::MIN), |(lo, hi), v| {
        let h = dot(*v, up);
        (lo.min(h), hi.max(h))
    });
    (lo, (hi - lo).max(0.0))
}

/// The sentence of the two ways up that the check was made for.
pub fn chosen_line(silicone_up: V, fill_up: V) -> String {
    tr!(
        "silicone.check.ways",
        silicone = label(silicone_up),
        cast = label(fill_up)
    )
}

/// The sentences of the six ways up, one for each pour, each with its own best. For the silicone
/// the best loses the least trapped air and space that the board closes together, since the mold
/// forms neither; for the casting it traps the least air.
pub fn directions_lines(all: &[Direction]) -> Vec<String> {
    let best =
        |lost: &dyn Fn(&Direction) -> f64| all.iter().min_by(|a, b| lost(a).total_cmp(&lost(b)));
    let silicone = |d: &Direction| match d.board_cm3 > 0.0 {
        true => tr!(
            "silicone.check.direction.board",
            up = d.label,
            volume = f2(d.air_cm3[0]),
            board = f2(d.board_cm3)
        ),
        false => tr!(
            "silicone.check.direction",
            up = d.label,
            volume = f2(d.air_cm3[0])
        ),
    };
    let cast = |d: &Direction| {
        tr!(
            "silicone.check.direction",
            up = d.label,
            volume = f2(d.air_cm3[1])
        )
    };
    let list = |item: &dyn Fn(&Direction) -> String| {
        let items: Vec<String> = all.iter().map(item).collect();
        items.join(", ")
    };
    let mut out = Vec::new();
    if let Some(b) = best(&|d| d.air_cm3[0] + d.board_cm3) {
        out.push(tr!(
            "silicone.check.directions.silicone",
            list = list(&silicone),
            best = b.label
        ));
    }
    if let Some(b) = best(&|d| d.air_cm3[1]) {
        out.push(tr!(
            "silicone.check.directions.cast",
            list = list(&cast),
            best = b.label
        ));
    }
    out
}
