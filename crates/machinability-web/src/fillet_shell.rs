//! The shell changes of the fillet (fillet.rs, CamCraftLabs#264): the new edges, the round face
//! and the end faces' boundaries. Provenance: our own B-rep code on the shell types of
//! monstertruck-io (Apache-2.0).

use super::{End, Plan, Shell, pt};
use machinability::geom::{V, add, cross, dot, scale, sub, unit};
use monstertruck_io::step::load::step_geometry::{
    Conic3D, Curve3D, ElementarySurface, Invertible, Line, Matrix4, Processor, RevolutionSurface,
    Surface, Transformed, TrimmedCurve, UnitCircle, Vector3, Vector4,
};
use monstertruck_topology::compress::{CompressedEdge, CompressedEdgeIndex, CompressedFace};

/// The side of the round face: its cylinder is built as the STEP reader builds one, and the
/// face is turned so that its normal points to the axis (the material lies outside the arc).
const FILLET_SIDE: bool = false;

fn push_edge(cs: &mut Shell, a: usize, b: usize, curve: Curve3D) -> usize {
    cs.edges.push(CompressedEdge {
        vertices: (a, b),
        curve,
    });
    cs.edges.len() - 1
}

/// The circle arc from `a` to `b` round `c`. The circle's parameter 0 (its reference direction)
/// lies opposite the arc, so that a reader that finds the end points on the circle cannot
/// take 0 for 2 pi; the arc runs from pi - phi/2 to pi + phi/2.
fn arc(c: V, a: V, b: V, r: f64) -> Curve3D {
    let z = unit(cross(sub(a, c), sub(b, c)));
    let x = scale(unit(sub(scale(add(a, b), 0.5), c)), -1.0);
    let y = cross(z, x);
    let phi = dot(unit(sub(a, c)), unit(sub(b, c)))
        .clamp(-1.0, 1.0)
        .acos();
    let pi = std::f64::consts::PI;
    let m = Matrix4::from_cols(
        Vector4::new(x[0] * r, x[1] * r, x[2] * r, 0.0),
        Vector4::new(y[0] * r, y[1] * r, y[2] * r, 0.0),
        Vector4::new(z[0], z[1], z[2], 0.0),
        Vector4::new(c[0], c[1], c[2], 1.0),
    );
    let circle = Processor::new(TrimmedCurve::new(
        UnitCircle::new(),
        (pi - phi / 2.0, pi + phi / 2.0),
    ))
    .transformed(m);
    Curve3D::Conic(Conic3D::Ellipse(circle))
}

/// Changes the shell for one corner; gives the straight edges whose ends moved.
pub(super) fn apply(cs: &mut Shell, pl: &Plan) -> Result<Vec<usize>, String> {
    let mut arcs = Vec::new();
    let mut nbs = Vec::new();
    let mut lines = vec![pl.e];
    for end in &pl.ends {
        let slot = cs.vertices.get_mut(end.v).ok_or("a broken vertex index")?;
        *slot = pt(end.ta);
        cs.vertices.push(pt(end.tb));
        let nb = cs.vertices.len() - 1;
        let eb = cs.edges.get_mut(end.eb).ok_or("a broken edge index")?;
        if eb.vertices.0 == end.v {
            eb.vertices.0 = nb;
        } else {
            eb.vertices.1 = nb;
        }
        let a = push_edge(cs, end.v, nb, arc(end.centre, end.ta, end.tb, pl.r));
        insert_arc(cs, end, a)?;
        arcs.push(a);
        nbs.push(nb);
        lines.extend([end.ea, end.eb]);
    }
    let (n0, n1) = (nbs[0], nbs[1]);
    let lb = push_edge(
        cs,
        n0,
        n1,
        Curve3D::Line(Line(pt(pl.ends[0].tb), pt(pl.ends[1].tb))),
    );
    lines.push(lb);
    for ei in cs
        .faces
        .get_mut(pl.fb)
        .ok_or("a face is missing")?
        .boundaries
        .iter_mut()
        .flatten()
    {
        if ei.index == pl.e {
            ei.index = lb;
        }
    }
    // `use_` takes the direction in which the round face runs the edge.
    let use_ = |index: usize, forward: bool| CompressedEdgeIndex {
        index,
        orientation: forward == FILLET_SIDE,
    };
    let mut boundary = if pl.oa {
        vec![
            use_(pl.e, false),
            use_(arcs[0], true),
            use_(lb, true),
            use_(arcs[1], false),
        ]
    } else {
        vec![
            use_(pl.e, true),
            use_(arcs[1], true),
            use_(lb, false),
            use_(arcs[0], false),
        ]
    };
    // A stored boundary is a chain on the surface's own side: for a turned face it runs the
    // other way round, so the order turns as well as each edge's direction.
    if !FILLET_SIDE {
        boundary.reverse();
    }
    let c = pl.ends[0].centre;
    let z = unit(sub(pl.ends[1].centre, c));
    // The cylinder's seam (its parameter 0) goes opposite the arc, so that the arc does not
    // start on the seam and the face's parameter range is one piece.
    let x = scale(
        unit(sub(scale(add(pl.ends[0].ta, pl.ends[0].tb), 0.5), c)),
        -1.0,
    );
    let o = pt(c);
    let (zv, ring) = (Vector3::new(z[0], z[1], z[2]), pt(add(c, scale(x, pl.r))));
    let mut cyl = Processor::new(RevolutionSurface::by_revolution(
        Line(ring, ring + zv),
        o,
        zv,
    ));
    cyl.invert();
    cs.faces.push(CompressedFace {
        boundaries: vec![boundary],
        orientation: FILLET_SIDE,
        surface: Surface::ElementarySurface(ElementarySurface::CylindricalSurface(cyl)),
    });
    Ok(lines)
}

/// Puts the arc between the two wall edges where they meet in the end face's boundary.
fn insert_arc(cs: &mut Shell, end: &End, arc: usize) -> Result<(), String> {
    for f in cs.faces.iter_mut() {
        for bd in f.boundaries.iter_mut() {
            let n = bd.len();
            for i in 0..n {
                let (here, next) = (bd[i].index, bd[(i + 1) % n].index);
                let orientation = if here == end.ea && next == end.eb {
                    true
                } else if here == end.eb && next == end.ea {
                    false
                } else {
                    continue;
                };
                bd.insert(
                    i + 1,
                    CompressedEdgeIndex {
                        index: arc,
                        orientation,
                    },
                );
                return Ok(());
            }
        }
    }
    Err("the end face does not hold the two wall edges one after the other".into())
}

/// Every edge of a closed shell is used once in each direction.
pub(super) fn check_uses(cs: &Shell) -> Result<(), String> {
    let mut count = vec![(0, 0); cs.edges.len()];
    for f in &cs.faces {
        for ei in f.boundaries.iter().flatten() {
            let c = count.get_mut(ei.index).ok_or("a broken edge index")?;
            if ei.orientation == f.orientation {
                c.0 += 1
            } else {
                c.1 += 1
            }
        }
    }
    if count.iter().any(|c| *c != (1, 1)) {
        return Err("the changed shell would not be closed; nothing was written".into());
    }
    Ok(())
}
