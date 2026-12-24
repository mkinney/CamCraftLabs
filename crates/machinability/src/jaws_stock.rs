//! The round stock the V jaws close on (CamCraftLabs#1085): [`roundstock::find`]'s cylinder, kept
//! only when its axis lies along the tool or square to it and the setup does not cut its round
//! face, with the middle of its axis where the jaws centre the bar.
//! Provenance: our own geometry on the plan's setup and the `roundstock` round stock.

use crate::brep::Brep;
use crate::geom::{V, add, dot, scale, unit};
use crate::plan::Setup;
use crate::roundstock;
use crate::settings::Settings;

/// Axes within about 1 degree count as the same direction, as in `holdgeo` and `roundstock`.
const ALIGN: f64 = 0.9998;

/// The round stock the V jaws close on (CamCraftLabs#1085): the cylinder of
/// [`roundstock::find`], its axis lying along the tool or square to it, and, with
/// `machine_stock_faces`, not cut in this setup. [`None`] when the part is no round stock or the
/// setup cuts the round face.
pub fn round_stock(brep: &Brep, setup: &Setup, s: &Settings) -> Option<Stock> {
    let stock = roundstock::find(brep, s.min_grip)?;
    let along = dot(stock.axis, unit(setup.direction)).abs();
    let cut = s.machine_stock_faces && stock.faces.iter().any(|f| setup.faces.contains(f));
    if (0.02..ALIGN).contains(&along) || cut {
        return None;
    }
    // The middle of the axis: where the jaws centre the bar along the groove.
    let (lo, hi) = stock
        .faces
        .iter()
        .filter_map(|id| brep.faces.iter().find(|f| f.id == *id))
        .flat_map(|f| f.vertices.iter())
        .map(|v| dot(*v, stock.axis))
        .fold((f64::MAX, f64::MIN), |(a, b), t| (a.min(t), b.max(t)));
    Some(Stock {
        axis: stock.axis,
        center: add(
            stock.origin,
            scale(stock.axis, (lo + hi) / 2.0 - dot(stock.origin, stock.axis)),
        ),
        radius: stock.radius,
        length: stock.length,
        standing: along > 0.5,
        faces: stock.faces,
    })
}

/// The round stock of [`round_stock`]: the cylinder, whether it stands with its axis along the
/// tool, its middle on the axis, and its round faces.
pub struct Stock {
    pub axis: V,
    pub center: V,
    pub radius: f64,
    pub length: f64,
    pub standing: bool,
    pub faces: Vec<usize>,
}
