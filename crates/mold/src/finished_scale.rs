//! The scale of the master beside the shrinkage (CamCraftLabs#961, RESIN-SCALE), from the two
//! volumes and from the lengths along X, Y and Z.
//! Provenance: our own arithmetic. The two ways to count a shrinkage (from the size of the
//! casting, or from the size of the mold) are plain sums; so is the most that a mesh within the
//! reader's deflection can be off.

use crate::catalog::tr;
use crate::finished::{Body, SCALE_RULE, TOUCH_MM, mesh_of};
use crate::hit::{HitSpec, hit};
use crate::make_checks::tris;
use crate::mesh::volume;
use crate::rules::Rules;
use findings::Finding;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, sub};
use serde::Serialize;
use std::collections::HashSet;

/// The scale by volume may be off by this much when the volumes are exact (our own cut).
const SCALE_OFF: f64 = 0.0005;
/// The mesh of the reader lies at most this far off a round face, mm.
const DEFLECTION_MM: f64 = TOUCH_MM / 2.0;
/// A length between flat ends may be off by this share and this much, mm: the rounding of a file.
const FLAT_OFF: (f64, f64) = (1e-6, 0.001);
/// A triangle of a round face that faces less than this much along an axis (60 degrees off it or
/// more) is not where the face is highest along that axis.
const FACES_ALONG: f64 = 0.5;

/// The master beside the part; 1 is the same size.
#[derive(Debug, Clone, Serialize)]
pub struct Scale {
    /// The cube root of the two volumes' ratio.
    pub by_volume: f64,
    /// False when a file gave no volume and the mesh of a round body was measured instead.
    pub volume_exact: bool,
    /// How far `by_volume` may be off.
    pub volume_off: f64,
    pub along_xyz: V,
    pub shrink_pct: f64,
    /// What the shrinkage asks for, counted from the casting's size and from the mold's.
    pub asked: [f64; 2],
}

/// The faces that the reader calls a plane. Their mesh is the face itself.
fn flat(b: &Brep) -> HashSet<usize> {
    let planes = b.faces.iter().filter(|f| f.kind == "plane");
    planes.map(|f| f.id).collect()
}

/// The volume, and the share by which its cube root may be off.
///
/// A file that gives no volume (the web STEP reader) leaves the volume of the mesh. The mesh of a
/// round face of the area A lies up to d = 0.1 mm off it, so the volume V is off by at most d * A,
/// and its cube root by a third of that share: d * A / (3 * V). A rod of 10 mm across: A / V =
/// 2 / 5, so 0.1 * 0.4 / 3 = 0.013. A body of planes alone has an exact mesh.
fn size(b: &Brep, mesh: &Mesh, flat: &HashSet<usize>) -> (f64, f64) {
    if b.volume > 0.0 {
        return (b.volume, 0.0);
    }
    let v = volume(&tris(b));
    let round = mesh.tris.iter().filter(|t| !flat.contains(&t.face));
    let round: f64 = round.map(|t| t.area).sum();
    (v, DEFLECTION_MM * round / (3.0 * v))
}

/// True when the mesh ends where the body does along the axis `k`, at both ends.
///
/// A corner of the mesh lies on its face, so the mesh ends short of a round face only where that
/// face bulges between its corners, and there its triangles face along the axis. So each triangle
/// of a round face near an end must face well away from the axis, like the side of a rod along it.
fn ends_exact(mesh: &Mesh, flat: &HashSet<usize>, k: usize) -> bool {
    let near = |p: &V| p[k] < mesh.lo[k] + TOUCH_MM || p[k] > mesh.hi[k] - TOUCH_MM;
    mesh.tris.iter().all(|t| {
        flat.contains(&t.face) || t.n[k].abs() < FACES_ALONG || ![t.a, t.b, t.c].iter().any(near)
    })
}

/// The scale of the master, and the finding when it does not agree with the shrinkage.
pub(crate) fn scaled(
    rules: &Rules,
    master: (&Body, &Mesh),
    part: &Body,
    pct: f64,
) -> Result<(Scale, Option<Finding>), String> {
    let mesh = mesh_of(part)?;
    let long = |m: &Mesh| sub(m.hi, m.lo);
    let (big, small) = (long(master.1), long(&mesh));
    let asked = [1.0 + pct / 100.0, 1.0 / (1.0 - pct / 100.0)];
    let flats = (flat(&master.0.brep), flat(&part.brep));
    let (v_big, off_big) = size(&master.0.brep, master.1, &flats.0);
    let (v_small, off_small) = size(&part.brep, &mesh, &flats.1);
    let by_volume = (v_big / v_small).cbrt();
    let volume_off = SCALE_OFF + off_big + off_small;
    let s = Scale {
        by_volume,
        volume_exact: off_big + off_small == 0.0,
        volume_off,
        along_xyz: [0, 1, 2].map(|k| big[k] / small[k]),
        shrink_pct: pct,
        asked,
    };
    let volume_fits = by_volume >= asked[0] - volume_off && by_volume <= asked[1] + volume_off;
    let lengths_fit = (0..3).all(|k| {
        let exact = ends_exact(master.1, &flats.0, k) && ends_exact(&mesh, &flats.1, k);
        let off = if exact {
            FLAT_OFF.0 * big[k] + FLAT_OFF.1
        } else {
            TOUCH_MM
        };
        big[k] >= small[k] * asked[0] - off && big[k] <= small[k] * asked[1] + off
    });
    if volume_fits && lengths_fit {
        return Ok((s, None));
    }
    let (scale, along) = (factor(by_volume), along(&s));
    let what = if volume_fits && s.volume_exact {
        tr!("finished.scale.uneven", along = along)
    } else if volume_fits {
        tr!("finished.scale.lengths", along = along)
    } else {
        tr!("finished.scale.what", scale = scale)
    };
    let limit = tr!(
        "finished.scale.limit",
        asked = factor(asked[0]),
        other = factor(asked[1]),
        pct = pct
    );
    let measured = if s.volume_exact {
        tr!("finished.scale.measure", scale = scale, along = along)
    } else {
        let off = factor(volume_off);
        tr!(
            "finished.scale.mesh",
            scale = scale,
            off = off,
            along = along
        )
    };
    let mut f = hit(
        rules,
        HitSpec {
            rule: SCALE_RULE,
            severity: None,
            what,
            detail: tr!("finished.scale.place", part = part.name),
            measure: Some((measured, limit)),
            extra: String::new(),
            first_fix: None,
            faces: Vec::new(),
            at: master.1.lo,
        },
    )
    .finding;
    f.location.file = Some(master.0.name.clone());
    Ok((s, Some(f)))
}

pub(crate) fn factor(x: f64) -> String {
    format!("{x:.4}")
}

/// `X 1.0200, Y 1.0200, Z 1.0200`.
pub(crate) fn along(s: &Scale) -> String {
    let [x, y, z] = s.along_xyz.map(factor);
    format!("X {x}, Y {y}, Z {z}")
}
