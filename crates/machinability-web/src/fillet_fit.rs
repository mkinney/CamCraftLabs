//! How large a fillet fits (CamCraftLabs#334), and the read-back check of the changed part
//! (fillet.rs, CamCraftLabs#264). A fillet of radius r moves each end of its corner r / tan(a/2)
//! along both wall edges there (a: the angle between the walls); a wall edge keeps a length only
//! while the moves at its two ends add up to less than it. Provenance: our own code; a circle
//! tangent to two lines is plane geometry.

use super::{Shell, ends_of, load, plans, step};
use machinability::geom::{V, len, sub};

/// Shortest wall edge left after the fillets, mm; fillet.rs refuses a shorter one.
const MIN_EDGE_MM: f64 = 1e-3;

/// The radius (mm) below which the fillets of all `corners` fit on their walls together: every
/// fillet of a smaller radius leaves each wall edge at least `MIN_EDGE_MM` long. Refuses what
/// `fillet` refuses for any radius (a corner it does not round), with the same reason.
pub fn largest_radius(
    text: &str,
    before: &machinability::brep::Brep,
    corners: &[V],
) -> Result<f64, String> {
    let (cs, k, _) = load(text)?;
    // The plan's geometry checks; a radius this small fits on any wall.
    let plans = plans(&cs, before, corners, 1e-9 / k, k)?;
    // Per edge: how far its ends move per mm of radius, both ends together.
    let mut per_r = vec![0.0; cs.edges.len()];
    for end in plans.iter().flat_map(|p| p.ends.iter()) {
        for e in [end.ea, end.eb] {
            if let Some(x) = per_r.get_mut(e) {
                *x += end.per_r;
            }
        }
    }
    Ok(limit(&cs, &per_r, k))
}

fn limit(cs: &Shell, per_r: &[f64], k: f64) -> f64 {
    cs.edges
        .iter()
        .zip(per_r)
        .filter(|(_, m)| **m > 0.0)
        .map(|(e, m)| {
            let (a, b) = ends_of(cs, e);
            ((len(sub(b, a)) * k - MIN_EDGE_MM) / m).max(0.0)
        })
        .fold(f64::INFINITY, f64::min)
}

/// The reader's own checks on the changed part: one new cylinder face of the radius for each
/// corner, and the volume grown by the fillets within the mesh tolerance. Gives that tolerance.
pub(super) fn verify(
    before: &machinability::brep::Brep,
    after: &machinability::brep::Brep,
    corners: usize,
    r: f64,
    added: f64,
) -> Result<f64, String> {
    let cyl = |b: &machinability::brep::Brep| {
        b.faces
            .iter()
            .filter(|f| {
                f.kind == "cylinder"
                    && f.radius.is_some_and(|x| (x - r).abs() < 1e-6)
                    && f.concave == Some(true)
            })
            .count()
    };
    if after.faces.len() != before.faces.len() + corners || cyl(after) != cyl(before) + corners {
        return Err("the changed part does not read back with one round face per corner; nothing was written".into());
    }
    // The mesh of a round face lies within the deflection of the true surface.
    let slack: f64 = after
        .faces
        .iter()
        .skip(before.faces.len())
        .map(|f| f.area * step::DEFLECTION)
        .sum::<f64>()
        + 1e-6 * before.volume;
    let grown = after.volume - before.volume;
    if (grown - added).abs() > slack {
        return Err(format!(
            "the changed part's volume grew by {grown:.3} mm^3, not the {added:.3} mm^3 of the fillets; nothing was written"
        ));
    }
    Ok(slack)
}
