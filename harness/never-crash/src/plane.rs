//! Targets: the 2D plane library of `camcraft-geometry` (loops, regions,
//! booleans, offsets, triangulation) and the path kernel's region stage.
//! Provenance: our own harness. The area oracles are the textbook set laws
//! (union is not smaller than either part, intersection not larger), with a
//! tolerance for CamCraft's micron lattice: the relative share of the areas
//! plus one lattice step times the boundary length (CamCraftLabs#536).

use crate::bytes::Bytes;
use camcraft_geometry::geo2d::{Loop, Point2, Region};
use camcraft_pathkernel::{Bounds, MaterialSide, Selection, ToolShape, WorkPlane, region};

/// Up to `n` loops of up to 12 points each; points that the loop law refuses
/// are dropped, and the refusal text is checked.
pub fn loops(b: &mut Bytes, n: usize) -> Result<Vec<Loop>, String> {
    let mut out = Vec::new();
    for _ in 0..b.count(n) {
        let pts: Vec<Point2> = (0..b.count(12))
            .map(|_| Point2::new(b.coord(), b.coord()))
            .collect();
        match Loop::new(pts) {
            Ok(l) => out.push(l),
            Err(e) if e.to_string().trim().is_empty() => {
                return Err("Loop::new: empty error text".into());
            }
            Err(_) => {}
        }
    }
    Ok(out)
}

fn finite_region(what: &str, r: &Region) -> Result<(), String> {
    let ok = r.loops().iter().all(|l| {
        l.points()
            .iter()
            .all(|p| p.x.is_finite() && p.y.is_finite())
    });
    if !ok {
        return Err(format!("{what}: a loop has a non-finite point"));
    }
    if !r.area().is_finite() {
        return Err(format!("{what}: the area is not finite"));
    }
    Ok(())
}

fn tol(a: f64, b: f64) -> f64 {
    1e-3 * (1.0 + a.abs() + b.abs())
}

/// CamCraft quantizes every boolean and offset to a fixed lattice: one
/// Clipper unit is one micron (`camcraft_geometry::geo2d::SCALE`), so one
/// lattice step is 1e-3 mm. A snapped result can differ from the exact real
/// one by about one lattice step along the boundary it moves, so an area can
/// move by about one lattice step times that boundary length (CamCraftLabs#536:
/// a sliver with a 2e9 mm boundary lost 45 mm^2 in a union, inside the bound).
const LATTICE_MM: f64 = 1e-3;

/// The total length of all the loops of a region, in mm. A loop of fewer than
/// two points has no length.
fn perimeter(r: &Region) -> f64 {
    r.loops()
        .iter()
        .filter(|l| l.points().len() >= 2)
        .map(|l| {
            let p = l.points();
            p.iter()
                .enumerate()
                .map(|(i, pt)| {
                    let q = p[(i + 1) % p.len()];
                    (q.x - pt.x).hypot(q.y - pt.y)
                })
                .sum::<f64>()
        })
        .sum()
}

/// The tolerance of a set law between the regions `a` and `b`: the relative
/// share of the two areas, plus the lattice term of both boundaries.
fn area_tol(a: &Region, b: &Region) -> f64 {
    tol(a.area(), b.area()) + LATTICE_MM * (perimeter(a) + perimeter(b))
}

/// Region construction, booleans, offsets, triangulation and point tests.
pub fn region_ops(data: &[u8]) -> Result<(), String> {
    let mut b = Bytes::new(data);
    let la = loops(&mut b, 4)?;
    let lb = loops(&mut b, 4)?;
    let d = b.coord();
    let probe = Point2::new(b.coord(), b.coord());
    let build = |l: Vec<Loop>, how: u8| match how % 3 {
        0 => Region::new(l),
        1 => Region::from_slices(l),
        _ => Region::union_all(l),
    };
    let how = b.u8();
    let (ra, rb) = match (build(la, how), build(lb, how)) {
        (Ok(a), Ok(b)) => (a, b),
        (Err(e), _) | (_, Err(e)) => return named(&e.to_string(), "Region build"),
    };
    finite_region("region a", &ra)?;
    finite_region("region b", &rb)?;
    let _ = ra.contains(probe);
    let _ = ra.bounds();
    if let Ok(t) = ra.triangles()
        && t.iter()
            .any(|tri| tri.iter().any(|p| !p.x.is_finite() || !p.y.is_finite()))
    {
        return Err("triangles: a non-finite vertex".into());
    }
    match ra.union(&rb) {
        Ok(u) => {
            finite_region("union", &u)?;
            let m = ra.area().max(rb.area());
            if u.area() + area_tol(&ra, &rb) < m {
                return Err(format!("union area {} is below a part {}", u.area(), m));
            }
        }
        Err(e) => named(&e.to_string(), "union")?,
    }
    match ra.intersect(&rb) {
        Ok(i) => {
            finite_region("intersect", &i)?;
            let m = ra.area().min(rb.area());
            if i.area() > m + area_tol(&ra, &rb) {
                return Err(format!(
                    "intersection area {} is above a part {}",
                    i.area(),
                    m
                ));
            }
        }
        Err(e) => named(&e.to_string(), "intersect")?,
    }
    match ra.difference(&rb) {
        Ok(x) => finite_region("difference", &x)?,
        Err(e) => named(&e.to_string(), "difference")?,
    }
    for (what, r) in [
        ("offset", ra.offset(d)),
        ("offset_sharp", ra.offset_sharp(d)),
    ] {
        match r {
            Ok(o) => {
                finite_region(what, &o)?;
                // Growing a region never shrinks it; shrinking never grows it.
                let (a0, a1) = (ra.area(), o.area());
                let t = tol(a0, a1) + LATTICE_MM * (perimeter(&ra) + perimeter(&o));
                if (d > 0.0 && a1 + t < a0) || (d < 0.0 && a1 > a0 + t) {
                    return Err(format!("{what} by {d}: area {a0} became {a1}"));
                }
            }
            Err(e) => named(&e.to_string(), what)?,
        }
    }
    Ok(())
}

fn named(text: &str, what: &str) -> Result<(), String> {
    if text.trim().is_empty() {
        Err(format!("{what}: the error text is empty"))
    } else {
        Ok(())
    }
}

/// The region stage of the path kernel: a selection of chains, a tool and a
/// bounds record in; a region or a named refusal out.
pub fn kernel_region(data: &[u8]) -> Result<(), String> {
    let mut b = Bytes::new(data);
    let chains = (0..=b.count(3))
        .map(|_| {
            let pts: Vec<Point2> = (0..b.count(10))
                .map(|_| Point2::new(b.coord(), b.coord()))
                .collect();
            (pts, b.flag())
        })
        .collect::<Vec<_>>();
    let (r, cr, plunge, flute) = (b.dim(), b.dim(), b.flag(), b.dim());
    let (top, bottom, leave) = (b.coord(), b.coord(), b.coord());
    let material = if b.flag() {
        MaterialSide::Inside
    } else {
        MaterialSide::Outside
    };
    let mut sel_chains = Vec::new();
    for (pts, closed) in chains {
        let c = if closed {
            camcraft_pathkernel::Chain::closed(pts)
        } else {
            camcraft_pathkernel::Chain::open(pts)
        };
        match c {
            Ok(c) => sel_chains.push(c),
            Err(e) => named(&e.to_string(), "Chain")?,
        }
    }
    let sel = match Selection::new(sel_chains) {
        Ok(s) => s,
        Err(e) => return named(&e.to_string(), "Selection"),
    };
    let tool = match ToolShape::disc(r, cr, plunge, flute) {
        Ok(t) => t,
        Err(e) => return named(&e.to_string(), "ToolShape"),
    };
    let plane = match WorkPlane::setup_xy(top) {
        Ok(p) => p,
        Err(e) => return named(&e.to_string(), "WorkPlane"),
    };
    let bounds = match Bounds::new(None, Region::empty(), top, bottom) {
        Ok(x) => x,
        Err(e) => return named(&e.to_string(), "Bounds"),
    };
    match region(&sel, material, &bounds, plane, tool, leave) {
        Ok(_) => Ok(()),
        Err(e) => named(&e.to_string(), "region"),
    }
}
