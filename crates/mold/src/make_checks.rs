//! Helpers of `mold make` (CamCraftLabs#234): the part's triangles for the shot and clamp sums,
//! a point-in-part test, where the gate and the vent meet the part, and the dowel clearance
//! check, and which settings go together. Provenance: our own code.

use crate::catalog::{f1, t, tr};
use crate::data::{self, Row};
use crate::fit::known;
use crate::make::{Cut, MakeSettings};
use crate::make_gate::GateKind;
use crate::make_runner_shape::Runner;
use crate::mesh::Tri;
use machinability::brep::Brep;
use machinability::geom::{V, len, sub};

/// The settings with the ids of the process, the material and the machine, each of which may be
/// given by the name that a refusal offers (CamCraftLabs#1503). What no table knows stays as it is.
pub fn by_id(s: &MakeSettings) -> Result<MakeSettings, String> {
    let mut s = s.clone();
    let (procs, mats, machs) = (data::processes()?, data::materials()?, data::machines()?);
    for (table, field) in [
        (&procs, &mut s.process),
        (&procs, &mut s.check.process),
        (&mats, &mut s.check.material),
        (&machs, &mut s.machine),
    ] {
        if let Some(id) = data::find_id(table, field) {
            *field = id;
        }
    }
    Ok(s)
}

/// The row of the machine `id`, or a refusal that offers the machines by name.
pub fn machine<'a>(machs: &'a data::Table, id: &str) -> Result<&'a data::Row, String> {
    let row = machs.rows.get(id).filter(|r| r.kind == "machine");
    row.ok_or_else(|| {
        let ids: Vec<_> = machs.rows.keys().collect();
        tr!("make.machine", id = id, list = data::names_of(machs, &ids))
    })
}

/// The settings that `mold make` plans an injection mold for: no slide, the pull along +Z, and a
/// gate type, cavity count and runner section that go together.
pub fn choices_fit(s: &MakeSettings, run: &Runner) -> Result<(), String> {
    crate::rotational::refuse_make(&s.process)?;
    crate::rotational::refuse_make(&s.check.process)?;
    let pull = s.check.pull;
    if !s.check.side_actions.is_empty() {
        return Err(t("make.no_slide").into());
    }
    if !s.check.shutoff_faces.is_empty() {
        return Err(t("make.no_step").into());
    }
    if len(sub(machinability::geom::unit(pull), [0.0, 0.0, 1.0])) > 1e-9 {
        return Err(t("make.opens_z").into());
    }
    crate::make_cavities::valid(s.cavities, &s.process)?;
    crate::make_cavities::gate_choice_fits(s)?;
    // The balanced layout of CamCraftLabs#579 is built for the edge gate, the three-plate layout
    // of CamCraftLabs#608 for the pin gate.
    if s.cavities != 1 && ![GateKind::Edge, GateKind::Pin].contains(&s.gate) {
        return Err(tr!(
            "make.cavities_gate",
            n = s.cavities,
            gate = s.gate.name()
        ));
    }
    // The multi-cavity layout (CamCraftLabs#579) cuts a full-round runner in both halves only.
    if s.cavities != 1 && *run != Runner::default() {
        return Err(tr!("make.cavities_runner", n = s.cavities));
    }
    // A runner in one half (CamCraftLabs#580) meets the edge gate only: the fan, tab and tunnel
    // cuts of CamCraftLabs#577 lie in the moving half.
    if *run != Runner::default() && s.gate != GateKind::Edge {
        return Err(tr!("make.gate_runner", gate = s.gate.name()));
    }
    Ok(())
}

/// Refuses a part whose `check` has a core of one half that goes through the parting plane into the
/// other (CamCraftLabs#1670): a flat split would leave that core loose in the wrong half.
pub fn no_core_through(check: &crate::Check) -> Result<(), String> {
    if check.core_faces.is_empty() {
        return Ok(());
    }
    let faces = crate::hit::face_list(&check.core_faces);
    Err(tr!("make.no_core_through", faces = faces))
}

/// The plastic's own shrinkage (the middle of its range; None without a source) and the one the
/// cavity is scaled by, per cent: the user's, or the plastic's and the epoxy's `cure` shrinkage
/// (MOLD-SHRINK, Bryce vol. II p. 27).
pub fn shrinkage(
    s: &MakeSettings,
    material: &Row,
    id: &str,
    cure: f64,
) -> Result<(Option<f64>, f64), String> {
    let plastic = known(material, "shrink")
        .filter(|v| v.unit.as_deref() == Some("%"))
        .map(|v| {
            let lo = v.min.or(v.max).unwrap_or(0.0);
            let hi = v.max.or(v.min).unwrap_or(0.0);
            (lo + hi) / 2.0
        });
    match s.shrink_pct {
        Some(x) if x.is_finite() && (0.0..10.0).contains(&x) => Ok((plastic, x)),
        Some(x) => Err(tr!("make.shrink_range", percent = x)),
        None => {
            let x = plastic.ok_or_else(|| tr!("make.no_shrink", id = id))?;
            Ok((plastic, x + cure))
        }
    }
}

/// The part's triangles, in mm, for `fit::check`.
pub fn tris(brep: &Brep) -> Vec<Tri> {
    brep.faces
        .iter()
        .flat_map(|f| {
            f.triangles.iter().filter_map(|t| {
                Some([
                    *f.vertices.get(t[0])?,
                    *f.vertices.get(t[1])?,
                    *f.vertices.get(t[2])?,
                ])
            })
        })
        .collect()
}

/// True when `p` lies inside the closed mesh: a ray along a slightly tilted +Z crosses it an
/// odd number of times (the tilt keeps the ray off edges that line up with the axes).
pub fn inside(tris: &[Tri], p: V) -> bool {
    let d = [0.000_123_7, 0.000_271_3, 1.0];
    let mut n = 0;
    for t in tris {
        if ray_hits(p, d, t) {
            n += 1;
        }
    }
    n % 2 == 1
}

/// Möller-Trumbore: does the ray from `o` along `d` cross the triangle (t > 0)?
fn ray_hits(o: V, d: V, t: &Tri) -> bool {
    use machinability::geom::{cross, dot, sub};
    let (e1, e2) = (sub(t[1], t[0]), sub(t[2], t[0]));
    let h = cross(d, e2);
    let a = dot(e1, h);
    if a.abs() < 1e-14 {
        return false;
    }
    let f = 1.0 / a;
    let s = sub(o, t[0]);
    let u = f * dot(s, h);
    if !(0.0..=1.0).contains(&u) {
        return false;
    }
    let q = cross(s, e1);
    let v = f * dot(d, q);
    if v < 0.0 || u + v > 1.0 {
        return false;
    }
    f * dot(e2, q) > 1e-12
}

/// Where a gate (`sign` -1, the -X side) or a vent (+1, the +X side) meets the part at the
/// parting plane `p`: the part's extreme along X among its surface points of height p to
/// `top`, at the middle of the points that share that extreme, if that middle is on the part.
pub fn edge_point(brep: &Brep, tris: &[Tri], p: f64, top: f64, sign: f64) -> Option<V> {
    let pts: Vec<V> = brep
        .faces
        .iter()
        .flat_map(|f| f.vertices.iter().copied())
        .filter(|v| v[2] >= p - 1e-9 && v[2] <= top + 1e-9)
        .collect();
    let ext = pts.iter().map(|v| sign * v[0]).fold(f64::MIN, f64::max);
    let at: Vec<&V> = pts.iter().filter(|v| sign * v[0] >= ext - 1e-3).collect();
    let first = **at.first()?;
    let (y0, y1) = at
        .iter()
        .fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v[1]), b.max(v[1])));
    let mid = [first[0], (y0 + y1) / 2.0, p];
    let probe = [mid[0] - sign * 0.2, mid[1], p + ((top - p) / 2.0).min(0.1)];
    Some(if inside(tris, probe) { mid } else { first })
}

fn overlap_xy(a: (V, V), b: (V, V)) -> bool {
    (0..2).all(|k| a.0[k] < b.1[k] && b.0[k] < a.1[k])
}

/// A dowel hole must clear the cavity and every other cut, seen along the pull.
pub fn dowels_clear(cuts: &[Cut], cavity: (V, V)) -> Result<(), String> {
    for d in cuts.iter().filter(|c| c.rule == "MOLD-ALIGN") {
        let db = d.shape.bounds();
        let hits = overlap_xy(db, cavity)
            || cuts
                .iter()
                .filter(|c| c.rule != "MOLD-ALIGN")
                .any(|c| overlap_xy(db, c.shape.bounds()));
        if hits {
            return Err(tr!(
                "make.dowel_meets",
                x = f1((db.0[0] + db.1[0]) / 2.0),
                y = f1((db.0[1] + db.1[1]) / 2.0)
            ));
        }
    }
    Ok(())
}

/// The name of the file `file`: a script or a stored plan carries no local folder.
pub(crate) fn file_name(file: &str) -> String {
    std::path::Path::new(file)
        .file_name()
        .map_or_else(|| file.to_string(), |n| n.to_string_lossy().into_owned())
}
