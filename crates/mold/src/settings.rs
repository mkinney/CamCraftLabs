//! Settings of a mold check: the pull direction, the flat parting plane, the material, the
//! texture, the side actions, the shut-off faces of a stepped parting line, the flow leaders,
//! the gates, show faces and load faces of the gate and weld-line hints, and the glass fill and
//! threaded holes of the hole-to-edge check.
//! Provenance: our own choices; the limits are in data/mold/rules.json and materials.json.

use crate::catalog::{f0, tr};
use crate::data::{id_in, name_of, names_of, processes};
use machinability::geom::{V, dot, len, scale, unit};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    /// The direction in which the moving half leaves the part (unit vector; default +Z).
    pub pull: V,
    /// Height of the flat parting plane along the pull, in mm. None: the lowest point of the
    /// part along the pull, so that the whole part sits in the half that moves along the pull, or
    /// for injection the top of a rounded or chamfered lower edge ([`crate::parting`]).
    pub parting: Option<f64>,
    /// Plastic, an id of data/mold/materials.json (default pp).
    pub material: String,
    /// Texture depth in mm on the textured faces (MOLD-DRAFT-TEXTURE); None: no texture.
    pub texture_depth: Option<f64>,
    /// The textured faces by id; empty means every face.
    pub texture_faces: Vec<usize>,
    /// Spacing of the surface sample points in mm; the check widens it on large parts.
    pub spacing: f64,
    /// A process id of data/mold/processes.json: `injection` (default), a gravity casting
    /// process (CamCraftLabs#235), whose material is a metal, `rotational`
    /// (CamCraftLabs#618) or `rubber` (CamCraftLabs#619).
    #[serde(default = "injection")]
    pub process: String,
    /// Gate points in mm for the weld-line hints (CamCraftLabs#571); empty: the suggested gate.
    #[serde(default)]
    pub gates: Vec<V>,
    /// Show (cosmetic) faces by id: no gate is suggested on them, and a weld line on one is
    /// costly.
    #[serde(default)]
    pub cosmetic_faces: Vec<usize>,
    /// Load-bearing faces by id (a hinge, a snap, a loaded wall): a weld line on one will fail.
    #[serde(default)]
    pub load_faces: Vec<usize>,
    /// The directions in which side actions (slides) leave the part (CamCraftLabs#569): an
    /// undercut that one of them frees is a costed MOLD-SIDE-ACTION, not MOLD-UNDERCUT. Empty:
    /// no side action.
    #[serde(default)]
    pub side_actions: Vec<V>,
    /// The shut-off faces of a stepped parting line by id (CamCraftLabs#623): where core and
    /// cavity steel meet across a step. The check measures each one's angle to the pull
    /// (MOLD-DRAFT-SHUTOFF) instead of its draft. Empty: a flat parting line, no shut-off.
    #[serde(default)]
    pub shutoff_faces: Vec<usize>,
    /// The hardness of a rubber in Shore A (CamCraftLabs#619); only the `rubber` process reads
    /// it. None: not given, so no hardness note.
    #[serde(default)]
    pub hardness: Option<f64>,
    /// The plastic carries glass fibre (MOLD-HOLE-EDGE, CamCraftLabs#613): a thin web beside a
    /// hole is costly, not a note. The glass-filled grades of the material table (`glass_filled`
    /// in their row) count as filled already; this flag is for a filled grade that is not there.
    #[serde(default)]
    pub glass_filled: bool,
    /// The wall faces of threaded holes by id (MOLD-HOLE-EDGE): such a hole needs a wider web.
    #[serde(default)]
    pub threaded_faces: Vec<usize>,
    /// Picked snap-fit arms (CamCraftLabs#615), each as the ids of its faces: MOLD-SNAP measures
    /// each and gives its bending strain against the plastic's limit. Empty: no arm.
    #[serde(default)]
    pub snap_arms: Vec<Vec<usize>>,
    /// Living hinges the user marks (CamCraftLabs#626), each a list of face ids: the flat face of
    /// the thin web and, best, the groove's walls and rounds. A marked hinge is exempt from
    /// MOLD-WALL and MOLD-THICK and is checked by MOLD-HINGE instead.
    #[serde(default)]
    pub hinges: Vec<Vec<usize>>,
    /// Molded threads the user marks (CamCraftLabs#644, MOLD-THREAD): injection only.
    #[serde(default)]
    pub threads: Vec<crate::thread::Thread>,
    /// Faces of intended flow leaders by id (a thicker channel from the gate): they are left out
    /// of the wall variation of MOLD-WALL-VAR (CamCraftLabs#649).
    #[serde(default)]
    pub flow_leaders: Vec<usize>,
    /// Length over wall that a test shot reached on the user's own press and plastic, for MOLD-FLOW
    /// of `mold make` (CamCraftLabs#1471). None: the material's production limit.
    #[serde(default)]
    pub measured_ratio: Option<f64>,
    /// The silicone, its values and the way of pouring, for the `resin-silicone` process
    /// (CamCraftLabs#961); no other process reads it.
    #[serde(default)]
    pub silicone: crate::silicone_ask::SiliconeAsk,
}

fn injection() -> String {
    "injection".into()
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            pull: [0.0, 0.0, 1.0],
            parting: None,
            material: crate::material::DEFAULT.to_string(),
            texture_depth: None,
            texture_faces: Vec::new(),
            spacing: 1.0,
            process: injection(),
            gates: Vec::new(),
            cosmetic_faces: Vec::new(),
            load_faces: Vec::new(),
            side_actions: Vec::new(),
            shutoff_faces: Vec::new(),
            hardness: None,
            glass_filled: false,
            threaded_faces: Vec::new(),
            snap_arms: Vec::new(),
            hinges: Vec::new(),
            threads: Vec::new(),
            flow_leaders: Vec::new(),
            measured_ratio: None,
            silicone: crate::silicone_ask::SiliconeAsk::default(),
        }
    }
}

/// Refuses a material of the table that `process` does not take, with both names and the names of
/// the materials that it takes (CamCraftLabs#1503). `title` is the process as the user knows it. An
/// unknown process or material passes: what reads it says so.
pub fn goes_with(process: &str, material: &str, title: &str) -> Result<(), String> {
    let process = process_id(process)?;
    let table = crate::data::materials()?;
    let takes = if process == "injection" {
        crate::material::ids(&table)
    } else if crate::rotational::is_rotational(&process) {
        crate::rotational::materials()?
    } else if crate::rubber::is_rubber(&process) {
        crate::rubber::materials_of()?
    } else if crate::cast::is_casting(&process) {
        crate::cast::metals(&process)?
    } else if crate::silicone_check::is_silicone_check(&process) {
        crate::silicone_check::CAST.map(String::from).to_vec()
    } else {
        return Ok(());
    };
    let id = id_in(&table, material);
    if takes.contains(&id) || !table.rows.contains_key(&id) {
        return Ok(());
    }
    Err(tr!(
        "make.takes",
        name = name_of(&table, &id),
        process = title,
        list = names_of(&table, &takes)
    ))
}

/// The id of the process that `asked` names, by its id or its name in processes.json
/// (CamCraftLabs#1503); an unknown one comes back in lower case, for its reader to refuse.
pub fn process_id(asked: &str) -> Result<String, String> {
    Ok(id_in(&processes()?, asked))
}

/// [`goes_with`] with the name of the process in processes.json.
pub fn fits(process: &str, material: &str) -> Result<(), String> {
    goes_with(
        process,
        material,
        &name_of(&processes()?, &process_id(process)?),
    )
}

/// Reads `--process` and `--material` together: the process id, and the material checked
/// against it (a plastic for injection, a metal the casting process takes). Both are taken by id
/// or by name, as the refusals offer them (CamCraftLabs#1503); the ids come back.
pub fn process_and_material(
    process: Option<&str>,
    material: Option<&str>,
) -> Result<(String, String), String> {
    let p = process_id(process.unwrap_or("injection"))?;
    if p == "injection" {
        let m = material.unwrap_or(crate::material::DEFAULT);
        let (id, _) = crate::material::lookup(m)?;
        return Ok((p, id));
    }
    // Rotational molding (CamCraftLabs#618) takes a plastic of its own row.
    if crate::rotational::is_rotational(&p) {
        let m = material.unwrap_or(crate::rotational::DEFAULT_MATERIAL);
        let (id, _) = crate::rotational::material(m)?;
        return Ok((p, id));
    }
    // Molded rubber (CamCraftLabs#619) takes its one generic rubber when none is named.
    if crate::rubber::is_rubber(&p) {
        let m = material.unwrap_or(crate::rubber::DEFAULT_MATERIAL);
        let (id, _) = crate::rubber::material(m)?;
        return Ok((p, id));
    }
    // A silicone mold (CamCraftLabs#961) takes a casting resin or a filled mix.
    if crate::silicone_check::is_silicone_check(&p) {
        let m = material.unwrap_or(crate::silicone_check::DEFAULT_MATERIAL);
        return Ok((p, crate::silicone_check::material(m)?));
    }
    let metals = crate::cast::metals(&p)?.join(", ");
    let m = material.ok_or_else(|| tr!("settings.metal", process = p, list = metals))?;
    let (id, _) = crate::cast::metal(&p, m)?;
    Ok((p, id))
}

impl Settings {
    /// Hinge (CamCraftLabs#626), thread (CamCraftLabs#644) and shut-off (CamCraftLabs#623) marks
    /// are checked for injection molding only: another process refuses them rather than drop them
    /// unchecked. `part` is what that process makes.
    pub fn refuse_injection_marks(&self, part: &str) -> Result<(), String> {
        if !self.shutoff_faces.is_empty() {
            return Err(tr!("check.shutoff"));
        }
        if !self.hinges.is_empty() {
            return Err(tr!("check.hinge", part = part));
        }
        if !self.threads.is_empty() {
            return Err(tr!("check.threads"));
        }
        Ok(())
    }

    /// True when face `id` carries the texture.
    pub fn textured(&self, id: usize) -> bool {
        self.texture_depth.is_some_and(|d| d > 0.0)
            && (self.texture_faces.is_empty() || self.texture_faces.contains(&id))
    }

    /// The draft in degrees that the texture adds to `base`, at `per_mm` degrees for each mm of its
    /// depth. A depth whose draft comes to 90 degrees is refused: a face with that much draft lies
    /// across the pull, so the depth is a slip, most often of the unit.
    pub fn texture_draft(&self, base: f64, per_mm: f64) -> Result<f64, String> {
        let depth = self.texture_depth.unwrap_or(0.0);
        let more = depth * per_mm;
        if base + more < 90.0 {
            return Ok(more);
        }
        let most = ((90.0 - base) / per_mm * 100.0).floor() / 100.0;
        Err(tr!(
            "settings.texture.steep",
            depth = depth,
            deg = f0(base + more),
            most = most
        ))
    }

    /// The parting height for a part whose extent along the pull starts at `low`.
    pub fn parting_at(&self, low: f64) -> f64 {
        self.parting.unwrap_or(low)
    }
}

/// Reads `+z`, `-x`, `y` (an axis) or `x,y,z` (any direction; made a unit vector).
pub fn parse_pull(text: &str) -> Result<V, String> {
    let t = text.trim().to_ascii_lowercase();
    let axis = |sign: f64, a: &str| -> Option<V> {
        let k = ["x", "y", "z"].iter().position(|n| *n == a)?;
        let mut d = [0.0; 3];
        d[k] = sign;
        Some(d)
    };
    let named = match t.as_bytes() {
        [b'+', _] => axis(1.0, &t[1..]),
        [b'-', _] => axis(-1.0, &t[1..]),
        [_] => axis(1.0, &t),
        _ => None,
    };
    if let Some(d) = named {
        return Ok(d);
    }
    let n: Vec<f64> = t
        .split(',')
        .map(|x| x.trim().parse::<f64>())
        .collect::<Result<_, _>>()
        .map_err(|_| tr!("settings.direction", text = text))?;
    match n.as_slice() {
        [x, y, z] => direction([*x, *y, *z]),
        _ => None,
    }
    .ok_or_else(|| tr!("settings.direction.zero", text = text))
}

/// The unit vector along `v`, or nothing when `v` has no direction. The square of a very large
/// number is infinite, so such a vector is made smaller first.
pub fn direction(v: V) -> Option<V> {
    let most = v.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
    let v = if len(v).is_finite() {
        v
    } else {
        v.map(|x| x / most)
    };
    (v.iter().all(|x| x.is_finite()) && len(v) > 1e-9).then(|| unit(v))
}

/// Reads a point `X,Y,Z` in mm (a gate).
pub fn parse_point(text: &str) -> Result<V, String> {
    let n: Vec<f64> = text
        .split(',')
        .map(|x| x.trim().parse::<f64>())
        .collect::<Result<_, _>>()
        .map_err(|_| tr!("settings.point", text = text))?;
    match n.as_slice() {
        [x, y, z] if [x, y, z].iter().all(|v| v.is_finite()) => Ok([*x, *y, *z]),
        _ => Err(tr!("settings.point.three", text = text)),
    }
}

/// Reads a face list `F3,F7` or `3,7`.
pub fn parse_faces(text: &str) -> Result<Vec<usize>, String> {
    text.split(',')
        .map(|x| x.trim().trim_start_matches(['F', 'f']).parse::<usize>())
        .collect::<Result<_, _>>()
        .map_err(|_| tr!("settings.faces", text = text))
}

/// Reads side-action directions, each as `--pull` takes it, separated by `;`: `+y`, `+y;-x` or
/// `0,1,0;-x`. An empty text is no side action.
pub fn parse_side_actions(text: &str) -> Result<Vec<V>, String> {
    text.split(';')
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(|t| parse_pull(t).map_err(|e| tr!("settings.side_action", error = e)))
        .collect()
}

/// Reads snap-fit arms, each as a face list as `parse_faces` takes it, separated by `;`:
/// `F3,F4,F5` or `F3,F4;F9,F10`. An empty text is no arm.
pub fn parse_snap_arms(text: &str) -> Result<Vec<Vec<usize>>, String> {
    text.split(';')
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(|t| parse_faces(t).map_err(|e| tr!("settings.snap_arm", error = e)))
        .collect()
}

/// Reads `DEPTH` (every face) or `DEPTH:F1,F2` (those faces), depth in mm.
pub fn parse_texture(text: &str) -> Result<(f64, Vec<usize>), String> {
    let (depth, faces) = match text.split_once(':') {
        Some((d, f)) => (d, Some(f)),
        None => (text, None),
    };
    let depth: f64 = depth
        .trim()
        .parse()
        .ok()
        .filter(|d: &f64| d.is_finite() && *d > 0.0)
        .ok_or_else(|| tr!("settings.texture.depth", text = text))?;
    let faces = match faces {
        None => Vec::new(),
        Some(f) => f
            .split(',')
            .map(|x| x.trim().trim_start_matches(['F', 'f']).parse::<usize>())
            .collect::<Result<_, _>>()
            .map_err(|_| tr!("settings.texture.faces", text = text))?,
    };
    Ok((depth, faces))
}

/// `+Z`, `-X` ... or the three components for another direction. Kept here: machinability's
/// `label` names the sides in plain words (`top`, `front`) since CamCraftLabs#261, and a pull
/// direction is an axis.
pub fn label(d: V) -> String {
    for (k, name) in ["X", "Y", "Z"].iter().enumerate() {
        if d[k].abs() > 0.9999 {
            return format!("{}{name}", if d[k] > 0.0 { '+' } else { '-' });
        }
    }
    format!("({:.2}, {:.2}, {:.2})", d[0], d[1], d[2])
}

/// Height of a point along the pull.
pub fn height(p: V, pull: V) -> f64 {
    dot(p, pull)
}

/// A point on the parting plane (for the solid.draft step).
pub fn plane_origin(pull: V, h: f64) -> V {
    scale(pull, h)
}
