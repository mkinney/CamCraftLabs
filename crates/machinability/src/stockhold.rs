//! One answer to "does the raw stock hold this setup", for the plan's line and the advice alike
//! (CamCraftLabs#1264): the jaws close on the stock that is still on the sides — plane faces that
//! a later setup cuts, sides of the outline that the mesh finds, or round stock that this setup
//! leaves — and the vise of the settings opens far enough for it. The plan and the advice ask this
//! one function, so they cannot disagree; stock wider than the vise is [`Stock::Wide`], as a pair
//! wider than the vise is `plan::Hold::WideVise`.
//! Provenance: our own geometry (docs/decisions/1084-hold-ways.md and
//! docs/decisions/1264-stock-one-answer.md).

use crate::brep::Brep;
use crate::geom::{Mesh, V};
use crate::holdgeo::round_stock;
use crate::outline;
use crate::pair;
use crate::sizes::extent;

/// The answer of the stock question, the same for the plan's line and the advice.
#[derive(Debug, Clone, PartialEq)]
pub enum Stock {
    /// The jaws close on the stock within the vise of the settings.
    Holds,
    /// The stock is there, but the vise must open to this many mm at least, as a pair wider than
    /// the vise is `plan::Hold::WideVise` (CamCraftLabs#1264): a way to hold with a larger vise,
    /// and no MACH-HOLD.
    Wide(f64),
    /// No stock the jaws could close on.
    None,
}

/// Does the raw stock hold the setup that cuts `cut`, when the setups after it cut `later`?
/// `pair_none` is whether no vise pair was found: the pair, and the soft jaws cut to it, own the
/// sides then, and the stock is asked only while they are gone. The outline is computed here, over
/// the mesh: the plan has no mesh of its own before this question (CamCraftLabs#1264), and the
/// advice computes the same outline for its other ways.
pub fn holds(
    brep: &Brep,
    mesh: &Mesh,
    d: V,
    (cut, later): (&[usize], &[usize]),
    grip: f64,
    vise: f64,
    pair_none: bool,
) -> Stock {
    if !pair_none {
        return Stock::None;
    }
    let opens = |w: Option<f64>| w.is_some_and(|w| w <= vise + 1e-6);
    let thin = extent(brep, d) < grip - 1e-6;
    let taken: Vec<usize> = [cut, later].concat();
    // The outline adjustment the advice makes before it matches the rows (CamCraftLabs#1084): the
    // closest two sides are the small pair that gave way, so no soft jaws on a boss either. With
    // no pair held, that adjustment empties the jaws, and the sides are the stock's.
    let mut outline = outline::outline(brep, mesh, d, (cut, later), grip);
    if !pair::too_low(brep, d, cut, grip) && pair::gave_way(brep, d, &taken, grip, None) {
        outline.jaws = None;
    }
    // The paths that see stock, and the opening each needs. The plane faces a later setup cuts:
    // the jaws close on the block and not on them, so they need not lie opposite each other
    // (`pair::stock_gap`). The outline and the round stock of the mesh, which the plane faces of
    // the plan do not reach: round, drafted and freeform sides.
    let faces = pair::stock_gap(brep, d, (cut, later), grip, vise);
    let round_left = round_stock(brep, d, cut, cut, grip).is_some();
    let round_gone = round_stock(brep, d, cut, &taken, grip).is_none();
    // The sides of the outline are the stock's only when no finished side and no round stock of
    // the whole setup is left for the other ways (soft jaws, V jaws, a chuck).
    let sides = round_gone && outline.jaws.is_none();
    let stock_jaws = if sides && !thin {
        outline.stock_jaws
    } else {
        None
    };
    // Round stock that this setup leaves holds by its round face at any width, as the chuck takes
    // a bar of any diameter (CamCraftLabs#1084); the watch of the way says to check the jaws.
    if opens(faces) || (sides && (round_left || opens(stock_jaws))) {
        return Stock::Holds;
    }
    let seen = faces.into_iter().chain(stock_jaws).min_by(f64::total_cmp);
    seen.map_or(Stock::None, Stock::Wide)
}
