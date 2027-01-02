//! The small bubbles that stay in a silicone or a casting resin (CamCraftLabs#961): which size
//! rises out of the poured depth before the pot life ends, and how narrow a gap the liquid still
//! runs down through from its surface in that time. An estimate for one Newtonian liquid of constant viscosity, not
//! a flow simulation. The air that the shape traps is `air`.
//! Provenance: the terminal speed of a small sphere, g d^2 rho / (18 mu) with a surface that does
//! not move and g d^2 rho / (12 mu) for a gas bubble with a free surface, from the drags 6 pi mu R u
//! (D. Duque, Notes on Fluid Mechanics, "Creeping flow past a sphere") and 4 pi mu R u (MFC
//! equations reference, section 6.2, row "Drag"); the mean speed of a liquid that runs down between
//! two upright plates, g w^2 rho / (12 mu) (Duque, "Poiseuille flow", "Planar flow"); Boyle's law.
//! Standard gravity: NIST, CODATA value "standard acceleration of gravity" (exact).
//! A gap under a layer of the liquid has the head of that layer too: the same flow between two
//! plates with the pressure of the layer at its top. A bubble under a vacuum is larger by Boyle's
//! law and rises with the same speeds.
//! Links and assumptions: docs/decisions/961-bubble-estimate.md.

use crate::air::{ATMOSPHERE_BAR, pressed};
use serde::Serialize;

const GRAVITY: f64 = 9.80665;
/// 18 and 12 of the two speeds, see above. A gap has the 12 too.
const STILL_SURFACE: f64 = 18.0;
const FREE_SURFACE: f64 = 12.0;
/// The formulas hold for slow flow only: a Reynolds number over 1 is refused (our own cut; the
/// silicones and resins of the table are a thousand times under it).
const MOST_REYNOLDS: f64 = 1.0;
const PA_S_PER_CP: f64 = 1e-3;
const KG_M3_PER_G_CM3: f64 = 1000.0;
const S_PER_MIN: f64 = 60.0;
const MM_PER_M: f64 = 1000.0;
const MBAR_PER_BAR: f64 = 1000.0;

/// A mixed liquid. Every value is above 0.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Liquid {
    pub viscosity_cp: f64,
    pub pot_life_min: f64,
    pub density_g_cm3: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Estimate {
    /// A bubble under this diameter does not get up from the bottom in the pot life, however clean
    /// its surface is, mm.
    pub stays_under_mm: f64,
    /// A bubble over this diameter gets out from the bottom if the liquid stays as thin as when
    /// mixed, mm.
    pub leaves_over_mm: f64,
    /// An upright gap that starts at the surface of the liquid and goes down the whole depth is not
    /// run through in the pot life when it is narrower than this, mm. Only the liquid in the gap
    /// pushes here: with liquid standing over the gap, a narrower one can fill.
    pub gap_mm: f64,
}

/// What rises through `depth_mm` of the liquid in its pot life. None when the bubble would rise
/// too fast for the formulas.
pub fn estimate(liquid: &Liquid, depth_mm: f64) -> Option<Estimate> {
    let mu = liquid.viscosity_cp * PA_S_PER_CP;
    let rho = liquid.density_g_cm3 * KG_M3_PER_G_CM3;
    let speed = depth_mm / MM_PER_M / (liquid.pot_life_min * S_PER_MIN);
    // speed = g d^2 rho / (factor mu), solved for d.
    let size = |factor: f64| (factor * mu * speed / (rho * GRAVITY)).sqrt();
    let (still, free) = (size(STILL_SURFACE), size(FREE_SURFACE));
    let reynolds = rho * speed * still / mu;
    // Not `>`: a value that is no number is refused too.
    (reynolds <= MOST_REYNOLDS).then_some(Estimate {
        stays_under_mm: free * MM_PER_M,
        leaves_over_mm: still * MM_PER_M,
        gap_mm: free * MM_PER_M,
    })
}

/// The diameter in open air of a bubble that has `mm` at `bar` above the atmosphere.
pub fn in_open_air(mm: f64, bar: f64) -> f64 {
    mm / pressed(1.0, bar).cbrt()
}

/// The narrowest upright gap of `length_mm` that the liquid runs through in its pot life when
/// `over_mm` of the liquid stands over its top, mm. The front at the depth x moves at
/// k (1 + over / x) with k = g w^2 rho / (12 mu), so the time to the length L is
/// (L - over ln(1 + L / over)) / k. With nothing over it this is [`Estimate::gap_mm`]. None when
/// a value is not above 0, or `over_mm` is below 0.
pub fn gap_under(liquid: &Liquid, length_mm: f64, over_mm: f64) -> Option<f64> {
    let (l, h) = (length_mm / MM_PER_M, over_mm / MM_PER_M);
    let way = if h > 0.0 { l - h * (l / h).ln_1p() } else { l };
    let k = way / (liquid.pot_life_min * S_PER_MIN);
    let mu = liquid.viscosity_cp * PA_S_PER_CP;
    let rho = liquid.density_g_cm3 * KG_M3_PER_G_CM3;
    let w = (FREE_SURFACE * mu * k / (rho * GRAVITY)).sqrt() * MM_PER_M;
    (h >= 0.0 && w.is_finite() && w > 0.0).then_some(w)
}

/// What a vacuum takes out of the mixed liquid before it is poured.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Degassed {
    /// How many times wider a bubble is at this pressure than in open air.
    pub wider: f64,
    /// A bubble that is larger than this in open air gets out from the bottom while the vacuum
    /// holds, if the liquid stays as thin as when mixed, mm.
    pub leaves_over_mm: f64,
}

/// `minutes` at `left_mbar` of absolute pressure over `depth_mm` of the liquid. The bubble has
/// Boyle's size there and the slower of the two speeds. None when the pressure is not between 0
/// and the atmosphere, or the bubble would rise too fast for the formulas.
pub fn degassed(liquid: &Liquid, depth_mm: f64, minutes: f64, left_mbar: f64) -> Option<Degassed> {
    let share = left_mbar / MBAR_PER_BAR / ATMOSPHERE_BAR;
    if !(share > 0.0 && share <= 1.0) {
        return None;
    }
    let held = Liquid {
        pot_life_min: minutes,
        ..*liquid
    };
    let there = estimate(&held, depth_mm)?.leaves_over_mm;
    Some(Degassed {
        wider: 1.0 / share.cbrt(),
        leaves_over_mm: there * share.cbrt(),
    })
}
