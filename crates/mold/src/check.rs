//! Runs every part check along the pull and gathers the findings, the marked faces and the
//! offered draft steps, the shut-off faces the user marks (CamCraftLabs#623), and the gate and
//! weld-line hints (CamCraftLabs#571) apart from them.
//! Provenance: our own code.

use crate::catalog::{t, tr};
use crate::hit::Hit;
use crate::rules::rules;
use crate::sample::Field;
use crate::score::{Rating, rate, weights};
use crate::settings::{Settings, label};
use crate::{
    boss_gaps, bosses, corner_out, corners, draft, gussets, hinge, hints, hole_edge, material,
    parting, ribs, text, text_find, thread, undercut, wall_var, walls,
};
use findings::Report;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, dot, len, unit};
use serde::Serialize;
use serde_json::{Value, json};

/// What a picture marks for one finding (same order as the findings).
#[derive(Debug, Clone, Serialize)]
pub struct Mark {
    pub rule_id: String,
    pub faces: Vec<usize>,
    pub at: V,
}

#[derive(Debug, Clone, Serialize)]
pub struct Check {
    pub file: String,
    pub pull: V,
    pub pull_label: String,
    /// Height of the flat parting plane along the pull, in mm.
    pub parting: f64,
    /// The default parting plane was raised over the part's lower edge rounding or chamfer
    /// (CamCraftLabs#971); None when the plane stands where the settings or the part put it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parting_raised: Option<parting::Raised>,
    /// The process that was checked: injection, rotational or a casting process
    /// (CamCraftLabs#618).
    pub process: String,
    pub material: String,
    /// The nominal wall in mm (the median wall measure), when the part has walls.
    pub nominal_wall: Option<f64>,
    /// Spacing of the sample points, in mm.
    pub spacing: f64,
    pub report: Report,
    /// The score and verdict of the report (CamCraftLabs#567).
    pub rating: Rating,
    pub marks: Vec<Mark>,
    /// The offered draft as a SolidCraft command script (`solid.draft` steps), when a draft
    /// finding offers one. Run it on the part's design, or add its steps to the part's script.
    pub draft_script: Option<Value>,
    /// What the casting check measured (CamCraftLabs#235); None for injection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cast: Option<crate::cast::CastFacts>,
    /// Gate, weld-line and vent hints (CamCraftLabs#571): advice from a fill estimate, in the
    /// shared finding form, kept apart from the findings; empty for casting.
    pub hints: Vec<findings::Finding>,
    /// What a picture marks for each hint (same order as the hints).
    pub hint_marks: Vec<Mark>,
    /// What was measured on each marked living hinge against its limits (CamCraftLabs#626), on
    /// one that passes too; left out when no hinge is marked.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub hinges: Vec<hinge::Facts>,
}

/// Hinge (CamCraftLabs#626), thread (CamCraftLabs#644) and shut-off (CamCraftLabs#623) marks are
/// checked for injection molding only: another process refuses them rather than drop them
/// unchecked.
fn refuse_injection_marks(s: &Settings, part: &str) -> Result<(), String> {
    if !s.shutoff_faces.is_empty() {
        return Err(tr!("check.shutoff"));
    }
    if !s.hinges.is_empty() {
        return Err(tr!("check.hinge", part = part));
    }
    if !s.threads.is_empty() {
        return Err(tr!("check.threads"));
    }
    Ok(())
}

pub fn check(file: &str, brep: &Brep, s: &Settings) -> Result<Check, String> {
    crate::rubber::refuse_hardness(s)?;
    if crate::cast::is_casting(&s.process) {
        refuse_injection_marks(s, t("check.part.casting"))?;
        return crate::cast::check(file, brep, s);
    }
    if crate::rotational::is_rotational(&s.process) {
        refuse_injection_marks(s, t("check.part.rotational"))?;
        return crate::rotational::check(file, brep, s);
    }
    if crate::rubber::is_rubber(&s.process) {
        refuse_injection_marks(s, t("check.part.rubber"))?;
        return crate::rubber::check(file, brep, s);
    }
    if s.process != "injection" {
        return Err(tr!(
            "check.process",
            process = s.process,
            casting = crate::cast::CASTING.join(", "),
            rotational = crate::rotational::PROCESS,
            rubber = crate::rubber::PROCESS
        ));
    }
    let rules = rules()?;
    let (mat_id, mat) = material::lookup(&s.material)?;
    if len(s.pull) < 1e-9 || s.pull.iter().any(|x| !x.is_finite()) {
        return Err(tr!("check.no_pull"));
    }
    if !(s.spacing.is_finite() && s.spacing > 0.0) {
        return Err(tr!("check.no_spacing"));
    }
    let mut s = s.clone();
    s.pull = unit(s.pull);
    s.side_actions = crate::side_action::checked(&s.side_actions, s.pull)?;
    let mesh = Mesh::from_brep(brep);
    if mesh.tris.is_empty() {
        return Err(tr!("check.no_mesh", file = file));
    }
    let low = brep
        .faces
        .iter()
        .flat_map(|f| f.vertices.iter())
        .map(|v| dot(*v, s.pull))
        .fold(f64::MAX, f64::min);
    let field = Field::compute(&mesh, s.spacing);
    // The default parting plane goes to the top of the lower edge rounding or chamfer when that
    // is the only thing under the first vertical wall (CamCraftLabs#971); a parting the user gave
    // stands as it is.
    let (parting, parting_raised) = match s.parting {
        Some(p) => (p, None),
        None => parting::default(brep, &mesh, &field, s.pull, low),
    };
    let nominal = field.nominal();
    let mut held = undercut::held(brep, &mesh, &field, s.pull, parting);
    // A marked thread has its own rule (MOLD-THREAD): its faces are not judged as an undercut
    // or for draft.
    let threads = thread::find(brep, &s.threads)?;
    let thread_faces: Vec<usize> = threads.iter().flat_map(|t| t.faces.clone()).collect();
    for (sm, h) in field.samples.iter().zip(held.iter_mut()) {
        *h &= !thread_faces.contains(&sm.face);
    }
    let mut held_faces = undercut::held_faces(brep, &field, &held);
    held_faces.extend(&thread_faces);
    // A marked shut-off face is measured against MOLD-DRAFT-SHUTOFF, not the draft of a wall.
    // A textured one keeps its texture draft check (MOLD-DRAFT-TEXTURE), which can ask more.
    let shutoff_plain = s.shutoff_faces.iter().filter(|f| !s.textured(**f));
    let not_drafted: Vec<usize> = held_faces.iter().chain(shutoff_plain).copied().collect();

    // The marked living hinges (CamCraftLabs#626), measured early so a bad mark is refused.
    let hinges = hinge::measure_all(brep, &s.hinges)?;
    let hinge_faces: Vec<usize> = hinges
        .iter()
        .flat_map(|h| h.faces.iter().copied())
        .collect();
    let found = bosses::find(brep);
    let part = hints::Part {
        brep,
        mesh: &mesh,
        field: &field,
        nominal,
        bosses: &found,
        material: &mat_id,
        hinges: &hinges,
    };
    hints::validate(&part, &s)?;
    hole_edge::validate(brep, &s)?;
    let mut suggested = None;
    let mut hints = hints::hints(&rules, &part, &s, &mut suggested)?;
    let mut hits: Vec<Hit> = Vec::new();
    hits.extend(undercut::check(
        &rules,
        brep,
        &mesh,
        &field,
        &held,
        s.pull,
        parting,
        (&mat_id, &mat),
        &s.side_actions,
    )?);
    hits.extend(thread::check(&rules, brep, &threads, s.pull, parting)?);
    hits.extend(crate::shutoff::check(
        &rules,
        brep,
        &s.shutoff_faces,
        s.pull,
    )?);
    let draft_without =
        |skip: &[usize]| draft::check(&rules, brep, &mesh, &field, skip, &s, parting, &mat);
    // Molded lettering (CamCraftLabs#620): one MOLD-TEXT note for each logo or label that breaks
    // a limit. The draft and corner findings on its faces are folded into the note, which takes
    // their worst severity; the score still counts them as found on every face.
    let mut notes: Vec<Hit> = Vec::new();
    let mut covered: Vec<usize> = Vec::new();
    let lettering = text_find::find(brep);
    for (mut note, faces) in text::check(&rules, &lettering)? {
        let others: Vec<usize> = (0..brep.faces.len())
            .filter(|f| !faces.contains(f))
            .chain(not_drafted.iter().copied())
            .collect();
        let mut hidden = draft_without(&others)?.0;
        hidden.extend(corners::on_faces(&rules, brep, nominal, &faces)?);
        text::fold(&mut note, &hidden);
        notes.push(note);
        covered.extend(faces);
    }
    let no_draft: Vec<usize> = not_drafted.iter().chain(&covered).copied().collect();
    let (draft_hits, steps) = draft_without(&no_draft)?;
    let mut corner_hits = corners::check(&rules, brep, nominal, &covered)?;
    let scored_dc: Vec<Hit> = if covered.is_empty() {
        draft_hits.iter().chain(&corner_hits).cloned().collect()
    } else {
        let mut all = draft_without(&not_drafted)?.0;
        all.extend(corners::check(&rules, brep, nominal, &[])?);
        all
    };
    // A glass-filled grade closes an L or U section inward at a tight inside bend
    // (CamCraftLabs#609): its note goes with each sharp inside corner.
    if let Some(b) = &mat.bend {
        let note = tr!(
            "check.bend",
            material = mat.name,
            text = b.text.as_deref().unwrap_or_default(),
            source = b.cite(&rules)
        );
        for h in &mut corner_hits {
            h.finding.why.text.push_str(&note);
        }
    }
    hits.extend(crate::checks::run(&crate::checks::Part {
        rules: &rules,
        brep,
        mesh: &mesh,
        field: &field,
        nominal,
        bosses: &found,
        settings: &s,
        parting,
        material: (&mat_id, &mat),
        hints: &hints,
    })?);
    // A boss's core hole is MOLD-BOSS's: its web to the boss's outside is not judged here.
    let boss_holes: Vec<usize> = found.iter().flat_map(|b| b.hole_faces.clone()).collect();
    let lim = hole_edge::limits(&rules, nominal)?;
    // The plastic is filled when the user says so or when its row is a glass-filled grade.
    let mut edge_settings = s.clone();
    edge_settings.glass_filled |= mat.glass_filled;
    hits.extend(hole_edge::check(
        &rules,
        brep,
        &mesh,
        &edge_settings,
        &lim,
        &boss_holes,
    ));
    hits.extend(crate::snap::check(&rules, brep, &s.snap_arms, &mat_id)?);
    let gating = crate::warp::Gating {
        set: &s.gates,
        suggested,
        wall: nominal,
    };
    hits.extend(crate::warp::check(&rules, brep, &mat, &gating, s.pull)?);
    if let Some(t) = nominal {
        hits.extend(walls::wall(
            &rules,
            brep,
            &field,
            t,
            (&mat_id, &mat),
            &hinge_faces,
        ));
        hits.extend(walls::uniform(&rules, &field, t)?);
        hits.extend(wall_var::check(
            &rules,
            &wall_var::Part {
                brep,
                field: &field,
                nominal: t,
                bosses: &found,
                mesh: &mesh,
                settings: &s,
                needs: draft::Needs::of(&rules, &s, &mat)?,
            },
            (&mat_id, &mat),
            &s.flow_leaders,
            &wall_var::gates(&s, &hints),
        )?);
        // A boss's wall, and its joint with a wall or rib (CamCraftLabs#568), are its own
        // findings: a thick section that takes in a boss is not reported again as MOLD-THICK.
        let boss_faces: Vec<usize> = found
            .iter()
            .flat_map(|b| b.faces.iter().chain(&b.hole_faces).copied())
            .collect();
        hits.extend(
            walls::thick(&rules, brep, &field, t)?
                .into_iter()
                .filter(|h| !h.faces.iter().any(|f| boss_faces.contains(f)))
                .filter(|h| !h.faces.iter().any(|f| hinge_faces.contains(f))),
        );
        // The outside corner behind a rounded inside corner (CamCraftLabs#614); a rounding at a
        // rib or a boss is a joint, not a corner between two walls.
        let joints = corner_out::joints(brep, &field, &found, s.pull);
        let frame = corner_out::Frame {
            wall: t,
            pull: s.pull,
            parting,
        };
        hits.extend(corner_out::check(&rules, brep, &mesh, &frame, &joints)?);
        let limits = crate::rib_limits::Limits {
            material: &mat,
            settings: &s,
            field: &field,
        };
        hits.extend(bosses::check(&rules, &found, t, brep, &limits)?);
        hits.extend(bosses::joints(&rules, &field, &found, t, &limits, brep)?);
        // The round strokes of lettering are MOLD-TEXT's, not bosses with a deep blade between.
        let apart = boss_gaps::outside_lettering(&found, &lettering);
        hits.extend(boss_gaps::check(&rules, brep, &apart, t)?);
        hits.extend(ribs::check(&rules, brep, &field, t, s.pull, &limits)?);
        hits.extend(crate::rib_tip::check(
            &rules,
            (brep, &mesh, &field),
            s.pull,
            (&mat_id, &mat),
        )?);
        hits.extend(gussets::check(&rules, brep, &field, t, s.pull)?);
    }
    let holes: Vec<_> = machinability::cyl::groups(brep)
        .into_iter()
        .filter(|g| g.is_hole())
        .collect();
    crate::hole_floors::check(
        &rules,
        brep,
        &mesh,
        &holes,
        &crate::hole_floors::Context {
            pull: s.pull,
            nominal,
            spacing: s.spacing,
            material: &mat,
        },
        &mut hits,
    )?;
    let roots = crate::snap_root::check(&rules, brep, &mesh, &s.snap_arms, &hits)?;
    hits.extend(roots);
    let (hinge_hits, hinge_facts) = hinge::check(&rules, &hinges, &s, &mat_id, &hints)?;
    hits.extend(hinge_hits);
    // The score is taken as if no note stood for anything: a folded finding never makes it
    // better (CamCraftLabs#620).
    let scored: Vec<findings::Finding> = hits
        .iter()
        .chain(&scored_dc)
        .map(|h| h.finding.clone())
        .collect();
    hits.extend(draft_hits);
    hits.extend(corner_hits);
    hits.extend(notes);
    for h in hits.iter_mut().chain(hints.iter_mut()) {
        h.finding.location.file = Some(file.to_string());
    }
    hits.sort_by_key(|h| h.finding.severity);
    let marks = marks_of(&hits);
    let hint_marks = marks_of(&hints);
    let report = Report::new(hits.into_iter().map(|h| h.finding).collect());
    let rating = rate(&scored, &weights()?);
    let draft_script = (!steps.is_empty()).then(|| {
        json!({
            "note": tr!("check.draft", file = file, pull = label(s.pull), parting = format!("{parting:.3}")),
            "commands": steps
        })
    });
    Ok(Check {
        file: file.into(),
        pull: s.pull,
        pull_label: label(s.pull),
        parting,
        parting_raised,
        process: s.process.clone(),
        material: mat_id,
        nominal_wall: nominal,
        spacing: field.spacing,
        report,
        rating,
        marks,
        draft_script,
        cast: None,
        hints: hints.into_iter().map(|h| h.finding).collect(),
        hint_marks,
        hinges: hinge_facts,
    })
}

fn marks_of(hits: &[Hit]) -> Vec<Mark> {
    hits.iter()
        .map(|h| Mark {
            rule_id: h.finding.rule_id.clone(),
            faces: h.faces.clone(),
            at: h.at,
        })
        .collect()
}
