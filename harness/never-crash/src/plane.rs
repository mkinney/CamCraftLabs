//! Targets: the 2D plane library of `camcraft-geometry` (loops, regions,
//! booleans, offsets, triangulation) and the path kernel's region stage.
//! Provenance: our own harness. The area oracles are the textbook set laws
//! (union is not smaller than either part, intersection not larger), with a
//! tolerance for CamCraft's integer lattice: a share of the area, plus one
//! lattice unit (`1 / geo2d::SCALE` mm) times the boundary length, because
//! each snapped point moves the boundary.

use crate::bytes::Bytes;
use crate::far::leaves_the_range;
use camcraft_geometry::geo2d::{Loop, Point2, Region, SCALE};
use camcraft_pathkernel::host::NO_USECASE;
use camcraft_pathkernel::{Bounds, Chain, MaterialSide, Selection, ToolShape, WorkPlane, region};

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

/// The area (mm^2) that the lattice can move: one unit along the whole
/// boundary. It matters only for long thin shapes.
fn lattice_slack(r: &Region) -> f64 {
    let length: f64 = r
        .loops()
        .iter()
        .flat_map(|l| {
            let p = l.points();
            p.iter().zip(p.iter().cycle().skip(1))
        })
        .map(|(a, b)| (b.x - a.x).hypot(b.y - a.y))
        .sum();
    length / SCALE
}

/// Growing a region never shrinks it; shrinking never grows it. `a1` is the
/// area of `input` offset by `d`. Only `input` was offset, so only its
/// boundary adds to the tolerance.
pub fn offset_law(what: &str, input: &Region, d: f64, a1: f64) -> Result<(), String> {
    let a0 = input.area();
    let allowed = tol(a0, a1) + lattice_slack(input);
    if (d > 0.0 && a1 + allowed < a0) || (d < 0.0 && a1 > a0 + allowed) {
        return Err(format!("{what} by {d}: area {a0} became {a1}"));
    }
    Ok(())
}

/// Region construction, booleans, offsets, triangulation and point tests. A
/// shape on which the polygon library leaves the integer range is a finding
/// (see `docs/never-crash.md`); this target skips it, so that the search goes
/// on.
pub fn region_ops(data: &[u8]) -> Result<(), String> {
    region_core(data, false)
}

/// [`region_ops`] with no shape skipped: the target of the stored finding.
pub fn region_ops_strict(data: &[u8]) -> Result<(), String> {
    region_core(data, true)
}

/// True when the loops, all together, are of the class of [`leaves_the_range`].
pub fn far_loops<'a>(loops: impl IntoIterator<Item = &'a Loop>) -> bool {
    let rings: Vec<&[Point2]> = loops.into_iter().map(Loop::points).collect();
    leaves_the_range(&rings)
}

fn region_core(data: &[u8], strict: bool) -> Result<(), String> {
    let mut b = Bytes::new(data);
    let la = loops(&mut b, 4)?;
    let lb = loops(&mut b, 4)?;
    if !strict && far_loops(la.iter().chain(&lb)) {
        return Ok(());
    }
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
    let slack = lattice_slack(&ra) + lattice_slack(&rb);
    match ra.union(&rb) {
        Ok(u) => {
            finite_region("union", &u)?;
            let m = ra.area().max(rb.area());
            if u.area() + tol(u.area(), m) + slack < m {
                return Err(format!("union area {} is below a part {}", u.area(), m));
            }
        }
        Err(e) => named(&e.to_string(), "union")?,
    }
    match ra.intersect(&rb) {
        Ok(i) => {
            finite_region("intersect", &i)?;
            let m = ra.area().min(rb.area());
            if i.area() > m + tol(i.area(), m) + slack {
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
                offset_law(what, &ra, d, o.area())?;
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
/// bounds record in; a region or a named refusal out. It skips the same class
/// of shapes as [`region_ops`]. Since CamCraft closed its region stage to
/// other programs (CamCraftLabs#1627), the last step is the refusal that
/// [`kernel_is_closed`] names while the kernel is closed to this program,
/// and only what runs before it is searched.
pub fn kernel_region(data: &[u8]) -> Result<(), String> {
    kernel_core(data, false)
}

/// [`kernel_region`] with no shape skipped, for the test of the filter.
pub fn kernel_region_strict(data: &[u8]) -> Result<(), String> {
    kernel_core(data, true)
}

fn kernel_core(data: &[u8], strict: bool) -> Result<(), String> {
    let Some(k) = kernel_input(data)? else {
        return Ok(());
    };
    if !strict && k.leaves_the_range() {
        return Ok(());
    }
    let (r, cr, plunge, flute) = k.disc;
    let tool = match ToolShape::disc(r, cr, plunge, flute) {
        Ok(t) => t,
        Err(e) => return named(&e.to_string(), "ToolShape"),
    };
    let plane = match WorkPlane::setup_xy(k.top) {
        Ok(p) => p,
        Err(e) => return named(&e.to_string(), "WorkPlane"),
    };
    let bounds = match Bounds::new(None, Region::empty(), k.top, k.bottom) {
        Ok(x) => x,
        Err(e) => return named(&e.to_string(), "Bounds"),
    };
    match region(&k.sel, k.material, &bounds, plane, tool, k.leave) {
        Ok(_) => Ok(()),
        Err(e) => named(&e.to_string(), "region"),
    }
}

/// True when the path kernel refuses a plain 10 mm square with the text of
/// its `host` module: this program is not CamCraft, so the region stage is
/// closed to it (CamCraftLabs#1627). The harness does not open that gate;
/// whether this program may run the kernel (its cargo feature `tests`) is
/// the owner's decision, with CamCraft's maintainer.
pub fn kernel_is_closed() -> Result<bool, String> {
    let points = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]
        .map(|(x, y)| Point2::new(x, y))
        .to_vec();
    let chain = Chain::closed(points).map_err(|e| e.to_string())?;
    let sel = Selection::new(vec![chain]).map_err(|e| e.to_string())?;
    let tool = ToolShape::disc(3.0, 0.0, true, 10.0).map_err(|e| e.to_string())?;
    let plane = WorkPlane::setup_xy(0.0).map_err(|e| e.to_string())?;
    let bounds = Bounds::new(None, Region::empty(), 0.0, -1.0).map_err(|e| e.to_string())?;
    match region(&sel, MaterialSide::Inside, &bounds, plane, tool, 0.0) {
        Ok(_) => Ok(false),
        Err(e) if e.reason() == NO_USECASE => Ok(true),
        Err(e) => Err(format!(
            "the kernel refuses a plain square with another text: {e}"
        )),
    }
}

/// True when [`kernel_region`] skips this input: its chains are the ones the
/// target parses, and they are of the class of [`leaves_the_range`]. `false`
/// also when the selection is refused, because the target then stops before
/// the filter.
pub fn kernel_skips(data: &[u8]) -> Result<bool, String> {
    Ok(kernel_input(data)?.is_some_and(|k| k.leaves_the_range()))
}

/// The first geometry of the kernel's region stage, made by
/// `camcraft-geometry` itself, with no shape skipped: a `Loop` per chain the
/// selection holds, the region they build, and the cutter-centre area of the
/// Inside side (the region less the tool radius and the leave), the same
/// first steps the kernel's `region` makes. While the kernel is closed to
/// this program (CamCraftLabs#1627), this is where the fixed input of the
/// filter still shows its panic; the kernel itself must panic on it again as
/// soon as it accepts a plain square here.
pub fn kernel_outline_strict(data: &[u8]) -> Result<(), String> {
    let Some(k) = kernel_input(data)? else {
        return Ok(());
    };
    let mut outline = Vec::new();
    for c in k.sel.chains() {
        match Loop::new(c.points().to_vec()) {
            Ok(l) => outline.push(l),
            Err(e) => return named(&e.to_string(), "Loop"),
        }
    }
    let area = match Region::new(outline) {
        Ok(r) => r,
        Err(e) => return named(&e.to_string(), "Region build"),
    };
    finite_region("outline", &area)?;
    let (r, _, _, _) = k.disc;
    match area.offset(-(r + k.leave)) {
        Ok(o) => finite_region("outline less the cutter", &o),
        Err(e) => named(&e.to_string(), "offset"),
    }
}

/// What the bytes of a kernel target decode to: the selection the kernel
/// would get, and the tool, Z range, leave and material side read after the
/// chains.
struct KernelInput {
    sel: Selection,
    disc: (f64, f64, bool, f64),
    top: f64,
    bottom: f64,
    leave: f64,
    material: MaterialSide,
}

impl KernelInput {
    /// True when the chains are of the class of [`leaves_the_range`].
    fn leaves_the_range(&self) -> bool {
        let rings: Vec<&[Point2]> = self.sel.chains().iter().map(Chain::points).collect();
        leaves_the_range(&rings)
    }
}

/// `None` when the selection is refused, with its text checked.
fn kernel_input(data: &[u8]) -> Result<Option<KernelInput>, String> {
    let mut b = Bytes::new(data);
    let chains = (0..=b.count(3))
        .map(|_| {
            let pts: Vec<Point2> = (0..b.count(10))
                .map(|_| Point2::new(b.coord(), b.coord()))
                .collect();
            (pts, b.flag())
        })
        .collect::<Vec<_>>();
    let disc = (b.dim(), b.dim(), b.flag(), b.dim());
    let (top, bottom, leave) = (b.coord(), b.coord(), b.coord());
    let material = if b.flag() {
        MaterialSide::Inside
    } else {
        MaterialSide::Outside
    };
    let mut sel_chains = Vec::new();
    for (pts, closed) in chains {
        let c = if closed {
            Chain::closed(pts)
        } else {
            Chain::open(pts)
        };
        match c {
            Ok(c) => sel_chains.push(c),
            // Only here: a refused chain is dropped, so the kernel gets the
            // others without it. `Chain` and `Selection` have then seen
            // every shape.
            Err(e) => named(&e.to_string(), "Chain")?,
        }
    }
    let sel = match Selection::new(sel_chains) {
        Ok(s) => s,
        Err(e) => return named(&e.to_string(), "Selection").map(|()| None),
    };
    Ok(Some(KernelInput {
        sel,
        disc,
        top,
        bottom,
        leave,
        material,
    }))
}
