//! The two reference offsets: Clipper2 (`clipper2-rust`, a port of the Boost
//! licensed library) and `i_overlay` (the engine under `geo`'s buffer), both
//! with round joins. Source: the libraries' public documentation.

use clipper2_rust::{EndType, JoinType, PathD, PathsD, PointD, inflate_paths_d};
use i_overlay::mesh::float::outline::offset::OutlineOffset;
use i_overlay::mesh::float::style::{LineJoin, OutlineStyle};

use crate::geom::{Loop, P2, area, reversed};

/// A region of the plane: an outer boundary and islands inside it.
#[derive(Debug, Clone)]
pub struct Region {
    pub outer: Loop,
    pub holes: Vec<Loop>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reference {
    Clipper2,
    IOverlay,
}

impl Reference {
    pub const ALL: [Reference; 2] = [Reference::Clipper2, Reference::IOverlay];

    pub fn name(self) -> &'static str {
        match self {
            Reference::Clipper2 => "clipper2",
            Reference::IOverlay => "i_overlay",
        }
    }
}

impl Region {
    /// Outer counterclockwise, islands clockwise.
    fn oriented(&self) -> Vec<Loop> {
        let mut v = vec![if area(&self.outer) >= 0.0 {
            self.outer.clone()
        } else {
            reversed(&self.outer)
        }];
        v.extend(self.holes.iter().map(|h| {
            if area(h) <= 0.0 {
                h.clone()
            } else {
                reversed(h)
            }
        }));
        v
    }
}

/// Offsets the region by `delta` (positive grows it, negative shrinks it:
/// the tool centre path of a pocket is `-radius`, of an outside contour
/// `+radius`). The result has outer loops counterclockwise and the loops
/// around holes clockwise. `sag` is the largest chord sag of rounded joins.
pub fn offset(r: &Region, delta: f64, sag: f64, with: Reference) -> Result<Vec<Loop>, String> {
    if !delta.is_finite() || !sag.is_finite() || sag <= 0.0 {
        return Err("offset distance and sag must be finite and positive".into());
    }
    let loops = r.oriented();
    let mut out = match with {
        Reference::Clipper2 => clipper(&loops, delta, sag),
        Reference::IOverlay => ioverlay(&loops, delta, sag),
    };
    out.retain(|l| l.len() >= 3);
    Ok(out)
}

fn clipper(loops: &[Loop], delta: f64, sag: f64) -> Vec<Loop> {
    let paths: PathsD = loops
        .iter()
        .map(|l| -> PathD { l.iter().map(|p| PointD::new(p[0], p[1])).collect() })
        .collect();
    // Clipper2 counts a counterclockwise outer loop as positive: its delta
    // has the same sign as ours.
    inflate_paths_d(
        &paths,
        delta,
        JoinType::Round,
        EndType::Polygon,
        2.0,
        6,
        sag,
    )
    .iter()
    .map(|p| p.iter().map(|q| [q.x, q.y]).collect())
    .collect()
}

fn ioverlay(loops: &[Loop], delta: f64, sag: f64) -> Vec<Loop> {
    // The largest segment length over the radius of the arc join, so that
    // the sag is at most `sag` on a radius of |delta|.
    let r = delta.abs().max(sag);
    let step = 2.0 * (1.0 - (sag / r).min(1.0)).acos();
    let style = OutlineStyle::<f64>::new(delta).line_join(LineJoin::Round(step));
    let shapes: Vec<Vec<Vec<P2>>> = vec![loops.to_vec()];
    shapes.outline(&style).into_iter().flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(s: f64) -> Region {
        Region {
            outer: vec![[0.0, 0.0], [s, 0.0], [s, s], [0.0, s]],
            holes: vec![],
        }
    }

    fn total_area(l: &[Loop]) -> f64 {
        l.iter().map(|x| area(x)).sum()
    }

    #[test]
    fn grow_and_shrink_agree_in_sign_for_both_references() {
        for r in Reference::ALL {
            let grown = offset(&square(10.0), 1.0, 0.002, r).unwrap();
            let shrunk = offset(&square(10.0), -1.0, 0.002, r).unwrap();
            assert!(total_area(&grown) > 100.0, "{}", r.name());
            assert!((total_area(&shrunk) - 64.0).abs() < 0.01, "{}", r.name());
        }
    }

    #[test]
    fn island_loop_runs_clockwise() {
        let reg = Region {
            outer: square(30.0).outer,
            holes: vec![vec![[10.0, 10.0], [20.0, 10.0], [20.0, 20.0], [10.0, 20.0]]],
        };
        for r in Reference::ALL {
            let o = offset(&reg, -2.0, 0.002, r).unwrap();
            assert_eq!(o.len(), 2, "{}", r.name());
            assert_eq!(
                o.iter().filter(|l| area(l) < 0.0).count(),
                1,
                "{}",
                r.name()
            );
        }
    }

    #[test]
    fn offset_larger_than_the_feature_leaves_nothing() {
        for r in Reference::ALL {
            assert!(offset(&square(4.0), -3.0, 0.002, r).unwrap().is_empty());
        }
    }
}
