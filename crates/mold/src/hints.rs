//! Gate and weld-line hints (CamCraftLabs#571), advice only: a suggested gate in the thickest
//! section away from show faces and marked living hinges (MOLD-GATE), the weld lines where the
//! fronts of the fill estimate (`flow`) meet, round holes and boss cores or between two gates
//! (MOLD-WELD), and the last place to fill, where the air is trapped (MOLD-VENT). Each hint is a
//! finding in the shared form with its rule's source; the hints are kept apart from the part
//! check's findings.
//! Provenance: our own code; the rules and their sources (Bryce, Menges, Malloy, Rees and
//! Catoen, Campo) are in data/mold/rules.json, after the research notes of CamCraftLabs#571.

use crate::bosses::Boss;
use crate::catalog::{f0, f1, f2, sentences, t, tr};
use crate::flow::{self, Grid};
use crate::hinge::Hinge;
use crate::hit::{Hit, HitSpec, hit, p3};
use crate::rules::Rules;
use crate::sample::Field;
use crate::settings::Settings;
use findings::Severity;
use machinability::brep::Brep;
use machinability::cyl::{self, CylGroup};
use machinability::geom::{Mesh, V, len, scale, sub};

/// The rules of the hints.
pub const HINT_RULES: [&str; 3] = ["MOLD-GATE", "MOLD-WELD", "MOLD-VENT"];
/// A point within this share of the thickest section counts as the thickest (our own choice:
/// the sample measure scatters by a few percent).
const THICKEST_SHARE: f64 = 0.9;
/// Below this share of the part reached, the fill estimate is called incomplete.
const MIN_REACH: f64 = 0.9;

/// What the hints need from the check.
pub struct Part<'a> {
    pub brep: &'a Brep,
    pub mesh: &'a Mesh,
    pub field: &'a Field,
    pub nominal: Option<f64>,
    pub bosses: &'a [Boss],
    pub material: &'a str,
    /// The marked living hinges: no gate is suggested near one (CamCraftLabs#626).
    pub hinges: &'a [Hinge],
}

/// The text for a texture face that the part does not have.
const TEXTURE: &str = "hint.no_face.texture";

/// Each of `faces` must be a face of the part; `no_face` is the text that names one that is not.
fn on_part(brep: &Brep, no_face: &'static str, faces: &[usize]) -> Result<(), String> {
    let missing = |f: &&usize| !brep.faces.iter().any(|x| x.id == **f);
    match faces.iter().find(missing) {
        Some(f) => Err(tr!(no_face, face = f)),
        None => Ok(()),
    }
}

/// The texture faces must be faces of the part (CamCraftLabs#1415), for a process whose check
/// takes no other marks of [`validate`].
pub fn validate_texture(brep: &Brep, s: &Settings) -> Result<(), String> {
    on_part(brep, TEXTURE, &s.texture_faces)
}

/// The faces a setting names must be faces of the part; a gate must lie on the part.
pub fn validate(p: &Part, s: &Settings) -> Result<(), String> {
    for (no_face, list) in [
        ("hint.no_face.cosmetic", &s.cosmetic_faces),
        (TEXTURE, &s.texture_faces),
        ("hint.no_face.load", &s.load_faces),
        ("shutoff.no_face", &s.shutoff_faces),
        ("hint.no_face.flow_leader", &s.flow_leaders),
    ] {
        on_part(p.brep, no_face, list)?;
    }
    let near = 2.0 * p.field.spacing + p.nominal.unwrap_or(1.0);
    for g in &s.gates {
        let d = nearest_sample(p.field, *g).map_or(f64::MAX, |(_, d)| d);
        if d > near {
            return Err(tr!("hint.gate.off_part", at = p3(*g), d = f1(d.min(1e9))));
        }
    }
    Ok(())
}

pub(crate) fn nearest_sample(field: &Field, p: V) -> Option<(usize, f64)> {
    field
        .samples
        .iter()
        .enumerate()
        .map(|(i, s)| (i, len(sub(s.p, p))))
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// Every hint for the part, the most serious first. `suggested` takes the place of the
/// suggested gate, when one is found.
pub fn hints(
    rules: &Rules,
    p: &Part,
    s: &Settings,
    suggested: &mut Option<V>,
) -> Result<Vec<Hit>, String> {
    let meld = rules.limit("MOLD-WELD", "meld_angle_deg")?;
    let pp_share = rules.limit("MOLD-WELD", "pp_strength_share")?;
    let mut out = Vec::new();
    let holes: Vec<CylGroup> = cyl::groups(p.brep)
        .into_iter()
        .filter(CylGroup::is_hole)
        .collect();
    let gate_ratio = rules.limit("MOLD-HINGE", "gate_land_ratio")?;
    let skip = |i: usize| {
        let sm = &p.field.samples[i];
        s.cosmetic_faces.contains(&sm.face)
            || s.textured(sm.face)
            || p.hinges.iter().any(|h| h.too_near(sm.p, gate_ratio))
    };
    let mut h = p.nominal.map_or(p.field.spacing, |t| t / 2.0);
    if let Some(r) = holes.iter().map(|c| c.radius).min_by(f64::total_cmp) {
        h = h.min(r / 2.0);
    }
    let grid = Grid::build(p.mesh, Grid::size_for(p.mesh, h.max(0.05)));
    let Some((gate, section_at, thickest)) = suggest_gate(&grid, p.field, &skip) else {
        out.push(not_made(rules, t("hint.none.no_gate")));
        return Ok(out);
    };
    let g = &p.field.samples[gate];
    *suggested = Some(g.p);
    let wall = p.nominal.map_or_else(
        || t("hint.gate.wall.none").into(),
        |x| tr!("hint.gate.wall", t = f2(x)),
    );
    let mut extra = vec![t("hint.gate.why").to_string()];
    if !s.cosmetic_faces.is_empty() || s.texture_depth.is_some() {
        extra.push(t("hint.gate.left_out.show").into());
    }
    if !p.hinges.is_empty() {
        extra.push(t("hint.gate.left_out.hinge").into());
    }
    let place = |face: usize, at: V| tr!("place.face", face = face, at = p3(at));
    out.push(hint(
        rules,
        "MOLD-GATE",
        Severity::Note,
        tr!(
            "hint.gate.what",
            place = place(g.face, g.p),
            section = f1(section_at),
            wall = wall
        ),
        place(g.face, g.p),
        Some((
            tr!("hint.gate.measure", section = f2(section_at)),
            tr!("hint.gate.limit", max = f2(thickest)),
        )),
        sentences(&extra),
        vec![g.face],
        g.p,
    ));
    for (k, gp) in s.gates.iter().enumerate() {
        if let Some((i, _)) = nearest_sample(p.field, *gp) {
            let sec = sample_section(&grid, p.field, i);
            let face = p.field.samples[i].face;
            let thin = sec < THICKEST_SHARE * thickest;
            out.push(hint(
                rules,
                "MOLD-GATE",
                if thin {
                    Severity::Costly
                } else {
                    Severity::Note
                },
                tr!(
                    if thin {
                        "hint.gate.set.thin.what"
                    } else {
                        "hint.gate.set.what"
                    },
                    n = k + 1,
                    face = face,
                    section = f2(sec),
                    max = f2(thickest)
                ),
                place(face, *gp),
                Some((
                    tr!("hint.gate.measure", section = f2(sec)),
                    tr!("hint.gate.set.limit", max = f2(thickest)),
                )),
                String::new(),
                vec![face],
                *gp,
            ));
        }
    }
    let points: Vec<V> = if s.gates.is_empty() {
        vec![g.p]
    } else {
        s.gates.clone()
    };
    let sources: Vec<usize> = points
        .iter()
        .filter_map(|q| grid.nearest(*q).map(|(i, _)| i))
        .collect();
    if sources.is_empty() {
        out.push(not_made(rules, t("hint.none.no_voxel")));
        return Ok(sorted(out));
    }
    let f = flow::fill(grid, &sources, p.nominal.unwrap_or(1.0));
    let reach = f.reach();
    if reach < MIN_REACH {
        out.push(not_made(
            rules,
            &tr!(
                "hint.none.reach",
                percent = f0(100.0 * reach),
                voxel = f2(f.grid.h)
            ),
        ));
        return Ok(sorted(out));
    }
    let longest = f.longest().max(1e-9);
    let meets = f.meetings();
    for line in flow::lines(&f, &meets) {
        out.extend(crate::weld::weld(
            rules,
            p,
            s,
            &f,
            &line,
            &holes,
            longest,
            (meld, pp_share),
        ));
    }
    if let Some(last) = f.last() {
        let at = f.grid.centre(last);
        if let Some((i, _)) = nearest_sample(p.field, at) {
            let sm = p.field.samples[i];
            out.push(hint(
                rules,
                "MOLD-VENT",
                Severity::Note,
                tr!(
                    "hint.vent.what",
                    place = place(sm.face, sm.p),
                    flow = f1(f.length[last])
                ),
                place(sm.face, sm.p),
                None,
                t("hint.vent.why").into(),
                vec![sm.face],
                sm.p,
            ));
        }
    }
    Ok(sorted(out))
}

fn sorted(mut v: Vec<Hit>) -> Vec<Hit> {
    v.sort_by_key(|h| h.finding.severity);
    v
}

/// The section at sample `i`, from the voxels: twice the largest depth met on the way into the
/// part along its inward normal, in mm. 0 when the way meets no inside voxel.
fn sample_section(grid: &Grid, field: &Field, i: usize) -> f64 {
    let sm = &field.samples[i];
    let reach = field.ray[i].map_or(4.0 * grid.h, |(t, _)| t);
    let steps = ((reach / (0.5 * grid.h)).ceil() as usize).clamp(1, 2000);
    let mut best: f64 = 0.0;
    for k in 1..=steps {
        let q = sub(sm.p, scale(sm.n, 0.5 * grid.h * k as f64));
        if let Some(v) = grid.at(q) {
            best = best.max(grid.thickness(v));
        }
    }
    best
}

/// The sample of the suggested gate, its section and the thickest section: of the samples in
/// the thickest section (by the voxels, within THICKEST_SHARE), without those to `skip`, the one
/// nearest the middle of the part's volume.
fn suggest_gate(
    grid: &Grid,
    field: &Field,
    skip: &dyn Fn(usize) -> bool,
) -> Option<(usize, f64, f64)> {
    let sections: Vec<(usize, f64)> = (0..field.samples.len())
        .filter(|&i| !skip(i))
        .map(|i| (i, sample_section(grid, field, i)))
        .filter(|(_, t)| *t > 0.0)
        .collect();
    let thickest = sections.iter().map(|(_, t)| *t).fold(0.0, f64::max);
    if thickest <= 0.0 {
        return None;
    }
    let inside: Vec<usize> = (0..grid.len()).filter(|&i| grid.inside[i]).collect();
    let n = inside.len().max(1) as f64;
    let mut mid = [0.0; 3];
    for &v in &inside {
        let c = grid.centre(v);
        for (k, m) in mid.iter_mut().enumerate() {
            *m += c[k] / n;
        }
    }
    let (best, t) = sections
        .into_iter()
        .filter(|(_, t)| *t >= THICKEST_SHARE * thickest)
        .min_by(|a, b| {
            let da = len(sub(field.samples[a.0].p, mid));
            let db = len(sub(field.samples[b.0].p, mid));
            da.total_cmp(&db).then(a.0.cmp(&b.0))
        })?;
    Some((best, t, thickest))
}

fn not_made(rules: &Rules, why: &str) -> Hit {
    hint(
        rules,
        "MOLD-WELD",
        Severity::Note,
        tr!("hint.none.what", why = why),
        t("hint.none.place").into(),
        None,
        String::new(),
        Vec::new(),
        [0.0; 3],
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn hint(
    rules: &Rules,
    rule: &str,
    severity: Severity,
    what: String,
    detail: String,
    measure: Option<(String, String)>,
    extra: String,
    faces: Vec<usize>,
    at: V,
) -> Hit {
    let label = t(match rule {
        "MOLD-GATE" => "hint.gate.label",
        "MOLD-VENT" => "hint.vent.label",
        _ => "hint.weld.label",
    });
    let mut h = hit(
        rules,
        HitSpec {
            rule,
            severity: Some(severity),
            what: what.clone(),
            detail,
            measure,
            extra,
            first_fix: None,
            faces,
            at,
        },
    );
    // The rule titles name a problem ("Gate in the wrong place"); a hint is advice.
    h.finding.what = format!("{label}: {what}");
    h
}
