//! Runs all checks on a part and scores it. Provenance: our own scoring (data/machinability/rules.json weights).

use crate::access::{self, Access, Touch};
use crate::brep::Brep;
use crate::geom::{Mesh, V};
use crate::groups::{self, Group};
use crate::look;
use crate::material::Material;
use crate::near::{self, Envelope};
use crate::other_ways::{self, OtherWay};
use crate::outlook::{self, Outlook};
use crate::rules::{Hit, rules};
pub use crate::scoring::{Deduction, sort_deductions};
use crate::scoring::{score, title};
use crate::settings::{Settings, label, setups_text};
use crate::text::{sentences, tr};
use crate::{
    angles, cbore, chamfers, checks, coolant, corners, edges, finish, freeform, harden, hints,
    hold, holdways, hole_cross, hole_edge, hole_small, hole_tube, holes, material, plan, questions,
    radii, sheet, sheet_bend, specs, stock, summary, tapped, threads, tubes, walls, workhold,
};
use findings::{Report, Severity};
use serde::Serialize;

/// What the picture marks for one finding (same order as the findings).
#[derive(Debug, Clone, Serialize)]
pub struct Mark {
    pub rule_id: String,
    pub faces: Vec<usize>,
    pub at: V,
    /// The group of the finding: its index in `Analysis::groups`.
    pub group: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct Analysis {
    pub file: String,
    /// 0 to 100. Capped when the part cannot be made as designed. Not a number (`null` in JSON) when a
    /// face could not be read: see `unread`.
    pub score: f64,
    pub verdict: String,
    /// Whether and how a part with a finding that says "cannot be made" can still be made
    /// (CamCraftLabs#1644). Absent without such a finding.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outlook: Option<Outlook>,
    /// None when a face could not be read, as `bbox_size`.
    pub setups: Option<usize>,
    /// The faces that could not be read (CamCraftLabs#1630). With one, nothing that needs the whole part
    /// is given, and `setups_text` says so.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unread: Vec<usize>,
    /// The sides the setups come from, in plain words (`top`, `bottom`, `top-front` ...).
    pub setup_directions: Vec<String>,
    /// The setups for the score line, for example `2 setups: top, bottom`.
    pub setups_text: String,
    /// Each setup with the faces it cuts and how the part is held in it (CamCraftLabs#336).
    pub setup_plan: Vec<plan::Setup>,
    /// The plan in words: `top: cuts faces 0 and 3; held in a vise on faces 1 and 2 | right: ...`.
    pub setup_plan_text: String,
    /// The ways to hold each setup, best first (CamCraftLabs#1084); parallel to `setup_plan`.
    /// Information, not a finding: the score does not change.
    pub hold_ways: Vec<Vec<holdways::Way>>,
    /// The hints for the work in each setup, the most useful first (CamCraftLabs#1290); parallel to
    /// `setup_plan`. A report shows `hints::SHOWN` of them at once.
    pub setup_hints: Vec<Vec<hints::Hint>>,
    /// How to rotate a part that cannot be made from the top (CamCraftLabs#1642); `rotate::rate`
    /// fills it. Absent when the part can be made from there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rotate: Option<crate::rotate::Rotation>,
    /// Other ways to make the part, the best first (CamCraftLabs#1296): advice above the findings,
    /// no finding. Absent when milling is right.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub other_ways: Vec<OtherWay>,
    /// The titles of the rules that ran (CamCraftLabs#261).
    pub checks: Vec<String>,
    /// The plain summary; shown when there are no findings, for example `No problems found: all
    /// faces reachable in 1 setup (top). Checked: ... Not checked: see the notes below.` With
    /// findings it starts with `problems`: `2 problems in 73 places. Checked: ...`.
    pub summary: String,
    /// What a check could not measure, each a whole sentence with the reason (CamCraftLabs#1618):
    /// no finding and no points, but the part is not fully checked. Absent when there is nothing.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub not_measured: Vec<String>,
    pub bbox_size: Option<V>,
    /// Not a number when a face could not be read, as `score`.
    pub volume: f64,
    /// The number of B-rep faces read, and the smallest tool radius the checks used (mm).
    pub faces: usize,
    pub tool_min_radius: f64,
    /// The work material (an id of materials.json) and the factor the score was multiplied by.
    pub material: String,
    pub material_factor: f64,
    /// The machine's coolant of the settings (CamCraftLabs#290).
    pub coolant: coolant::Coolant,
    pub deductions: Vec<Deduction>,
    /// The tools the part needs that are no finding: a stock chamfer tool for each chamfer at its
    /// angle (MACH-EDGE-CHAMFER, CamCraftLabs#425).
    pub tools: Vec<chamfers::ToolLine>,
    /// The problems and the number of their places, for example "1 problem in 72 places", or
    /// "no findings" (CamCraftLabs#263).
    pub problems: String,
    pub report: Report,
    pub marks: Vec<Mark>,
    /// Findings of one rule with the same measured value, limit and reason, as one problem.
    pub groups: Vec<Group>,
    /// The part in the machine travel, when a travel is given (MACH-NEAR-TRAVEL, the envelope
    /// drawing of the page).
    pub envelope: Option<Envelope>,
    /// The picked machine's limits with the manual page of each (CamCraftLabs#572), when a machine
    /// with specs is picked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub machine: Option<specs::Spec>,
    /// The tap drill holes by thread (CamCraftLabs#616): proposals to confirm, and the confirmed
    /// or feature-named threads that were checked.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tapped: Vec<tapped::Tapped>,
    /// What the file cannot say and the drawing must (CamCraftLabs#1293): threads, fits, edges, a
    /// later treatment. The shop report ends with these questions; no finding and no points.
    pub questions: Vec<questions::Question>,
}

pub fn analyze(file: &str, brep: &Brep, s: &Settings) -> Result<Analysis, String> {
    if crate::unread::faces(brep).is_empty() {
        whole(file, brep, s)
    } else {
        crate::unread::analyze(file, brep, s)
    }
}

/// The analysis of a part whose faces are all known.
pub(crate) fn whole(file: &str, brep: &Brep, s: &Settings) -> Result<Analysis, String> {
    crate::bore::validate(brep, s)?;
    analyze_on(file, brep, &mesh_of(file, brep)?, None, s)
}

/// The mesh of the part; an error when it has no triangle.
pub(crate) fn mesh_of(file: &str, brep: &Brep) -> Result<Mesh, String> {
    let mesh = Mesh::from_brep(brep);
    if mesh.tris.is_empty() {
        return Err(tr!("part.no_mesh", file = file));
    }
    Ok(mesh)
}

/// The settings as the checks use them, with the machine of the settings and the material.
pub(crate) fn applied(
    s: &Settings,
) -> Result<(Settings, Option<specs::Spec>, String, Material), String> {
    let (id, mat) = material::lookup(&s.material)?;
    let (s, spec) = specs::settle(s)?;
    Ok((material::apply(&s, &mat), spec, id, mat))
}

/// [`analyze`] on the part's mesh; `touch` is what a tool touches from the sides of `s` and others, when
/// it is known already (look.rs).
pub(crate) fn analyze_on(
    file: &str,
    brep: &Brep,
    mesh: &Mesh,
    touch: Option<&Touch>,
    s: &Settings,
) -> Result<Analysis, String> {
    let rules = rules()?;
    let asked = s;
    let (s, spec, mat_id, mat) = applied(s)?;
    let s = &s;
    let (lo, hi) = brep.bbox();
    let size = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
    let middle = [0, 1, 2].map(|i| (lo[i] + hi[i]) / 2.0);
    let known = touch.and_then(|t| t.from(&s.directions));
    let acc: Access = known.unwrap_or_else(|| access::compute(brep, mesh, s));
    let set = acc.setups(brep, s);
    let mut hits: Vec<Hit> = Vec::new();
    hits.extend(corners::sharp(&rules, brep, mesh, &acc, s));
    let round = radii::check(&rules, brep, mesh, &acc, &set, s);
    hits.extend(round.hits);
    // One look for the floors serves three checks: its probes are a good part of the work on a part
    // with many pockets.
    let floors = walls::pocket_floors(brep, mesh, &acc, s);
    let open = look::open(&rules, brep, &floors, &acc, s);
    hits.extend(open.undercuts);
    // The plan: the faces and the hold of each setup (CamCraftLabs#336).
    let setup_plan = plan::plan(brep, mesh, &acc, &set, s);
    // The ways to hold each setup (CamCraftLabs#1084): advice from the geometry the plan has.
    let hold_ways = holdways::advices(brep, mesh, &setup_plan, s)?;
    let mut setup_hints = hints::hints(brep, mesh, &setup_plan, &hold_ways, s);
    let extra = hold::setups_extra(&setup_plan, &hold::overhangs(&acc, &setup_plan));
    hits.extend(access::setups_hit(&rules, brep, &set, s, extra));
    hits.extend(hold::check(&rules, brep, &setup_plan, s));
    hits.extend(crate::slot_depth::check(&rules, brep, &floors, s, &mat));
    hits.extend(walls::deep(&rules, &floors, s));
    let flat_hits = walls::thin(&rules, brep, mesh, &acc, s);
    let flats: Vec<Vec<usize>> = flat_hits.iter().map(|h| h.faces.clone()).collect();
    let tube_hits = tubes::thin(&rules, brep, mesh, &acc, s);
    // A tube's wall is MACH-THIN-CYL-WALL's, so its bore gets MACH-HOLE-EDGE (#612) only for a wall
    // thinner than that finding tells (CamCraftLabs#1618).
    let tubes: Vec<Vec<usize>> = tube_hits.iter().map(|h| h.faces.clone()).collect();
    let fold_faces: Vec<usize> = open.folds.iter().flat_map(|f| f.faces.clone()).collect();
    let edges = hole_edge::check(&rules, (brep, mesh), s, (&tubes, &flats), &fold_faces);
    // A thin wall over a floor or a step of a hole is told by the least wall beside it (CamCraftLabs#1660).
    let thin = tr!("limit.mm", limit = s.min_wall);
    hits.extend(hole_edge::left_to_holes(flat_hits, &edges.told, &thin));
    let once = |h: &Hit| !hole_tube::told_better(h, &edges.hits, s);
    hits.extend(tube_hits.into_iter().filter(once));
    hits.extend(edges.hits);
    hits.extend(open.small);
    hits.extend(sheet::fold_hits(&rules, brep, &open.folds, s));
    // One look for a sheet serves both: its rays are a good part of the work on a large part.
    let strip = sheet::detect(brep, mesh, &acc, other_ways::bend::THIN);
    let skin = strip.as_ref().map(|sh| other_ways::skin(brep, sh));
    let strip = strip.zip(skin.transpose()?);
    let seen = strip.as_ref().map(|(sh, skin)| (sh, *skin));
    let other_ways = other_ways::find(brep, mesh, seen, s, (&mat_id, &mat))?;
    // Bent sheet is only what one flat piece bends to (CamCraftLabs#1629).
    let sheet = strip.filter(|(_, skin)| skin.is_one_piece());
    let sheet = sheet.map(|(sh, _)| sh);
    let sheet = sheet.filter(|sh| sheet::is_thin(brep, sh.thickness, sheet::SHEET_THIN));
    if let Some(sh) = &sheet {
        hits.extend(sheet_bend::sheet_hits(&rules, brep, mesh, sh, &mat));
    }
    hits.extend(checks::run(&checks::Part {
        rules: &rules,
        brep,
        mesh,
        access: &acc,
        setups: &set,
        settings: s,
        material: (&mat_id, &mat),
    })?);
    hits.extend(holes::check(&rules, brep, mesh, s)?);
    hits.extend(hole_cross::check(&rules, brep, mesh));
    hits.extend(hole_small::check(&rules, brep, s));
    // The part stands in the machine as its setups have it.
    let mut placed = s.clone();
    placed.directions = set.iter().map(|&k| s.directions[k]).collect();
    let size_hits = stock::check(&rules, brep, &placed);
    let travel_failed = size_hits.iter().any(|h| h.finding.rule_id == "MACH-TRAVEL");
    hits.extend(size_hits);
    hits.extend(near::check(&rules, brep, &placed, travel_failed));
    hits.extend(edges::check(&rules, brep, &acc, &set, s));
    let cham = chamfers::check(&rules, brep, &acc, &set, s);
    hits.extend(cham.hits);
    // A chamfer is MACH-EDGE-CHAMFER's (a stock chamfer tool, or a tilt or 3D passes at an odd
    // angle), not also MACH-ODD-ANGLE's (a tilted face). A sloped flat face stays MACH-ODD-ANGLE's
    // (tilt it, or finish it in 3D); its finding gets the 3D estimate of MACH-FREEFORM-FINISH,
    // which does not report it again (CamCraftLabs#335). A wall drafted at a stock taper angle is
    // MACH-DRAFT's: a tapered end mill, no 3D estimate.
    for mut h in angles::check(&rules, (brep, mesh, &acc), &set, s)
        .into_iter()
        .filter(|h| !chamfers::only_chamfers(&h.faces, &cham.faces))
    {
        if h.finding.rule_id == "MACH-ODD-ANGLE" {
            let note = freeform::odd_angle_note(brep, &acc, &set, s, &h.faces);
            let why = &mut h.finding.why.text;
            *why = sentences(&[std::mem::take(why), note]);
        }
        hits.push(h);
    }
    let freeform_hits = freeform::check(&rules, brep, &acc, &set, s, (&mat_id, &mat))?;
    hits.extend(freeform_hits);
    hits.extend(workhold::thin(&rules, brep, s));
    hits.extend(workhold::clamp(&rules, brep, s));
    for t in &s.threads {
        hits.extend(threads::check(&rules, t, &mat, middle)?);
    }
    // Tap drill holes (CamCraftLabs#616): a proposal costs nothing until it is confirmed.
    let tapped = tapped::find(brep, s)?;
    hits.extend(tapped::check(&rules, (brep, mesh), s, &tapped, &mat)?);
    hits.extend(cbore::check(&rules, brep, &tapped)?);
    hits.extend(finish::check(
        &rules,
        brep,
        s.finish_ra,
        (&mat_id, &mat),
        middle,
    )?);
    hits.extend(harden::check(&rules, brep, mesh, &acc, s, &mat));
    let factor = material::factor(&mat, rules.weights.material_floor);
    hits.extend(material::check(&rules, &mat_id, &mat, factor, middle));
    if s.coolant < mat.coolant.need {
        let deep = coolant::deep_features(brep, mesh, &acc, s);
        hits.extend(coolant::check(
            &rules, &mat_id, &mat, s.coolant, &deep, middle,
        ));
    }
    if let Some(m) = &spec {
        specs::cite(&mut hits, m);
        hits.extend(specs::spindle(&rules, m, s, (&mat_id, &mat), middle)?);
    }
    let seen = (&round.floor[..], &setup_plan[..]);
    crate::advice::add(&rules, (brep, mesh), s, seen, &mut hits);
    // The one tight spot (CamCraftLabs#1292) is silent beside some findings, so it comes last.
    let part = (brep, mesh, &acc);
    hints::add_after_findings(&mut setup_hints, part, &setup_plan, &hits, s)?;
    for h in &mut hits {
        h.finding.location.file = Some(file.to_string());
    }
    hits.sort_by_key(|h| h.finding.severity);
    let found: Vec<findings::Finding> = hits.iter().map(|h| h.finding.clone()).collect();
    let (groups, group_of) = groups::group(&found);
    // The material finding explains the factor and takes no points of its own.
    // The graded points of a group: the sum of its findings' own points (MACH-NEAR-TRAVEL).
    let graded = |g: &Group| {
        g.findings
            .iter()
            .filter_map(|&i| hits.get(i).and_then(|h| h.points))
            .fold(None, |a: Option<f64>, p| Some(a.unwrap_or(0.0) + p))
    };
    let (score, mut deductions) = score(
        &rules,
        groups
            .iter()
            .filter(|g| g.rule_id != MATERIAL)
            .map(|g| (g, graded(g))),
    );
    let lost = score * (1.0 - factor);
    if lost > 0.0 {
        deductions.push(Deduction {
            rule_id: MATERIAL.into(),
            title: title(&rules, MATERIAL),
            // The worst, as score() takes for the other rules.
            severity: hits
                .iter()
                .filter(|h| h.finding.rule_id == MATERIAL)
                .map(|h| h.finding.severity)
                .min()
                .unwrap_or(Severity::Costly),
            count: 1,
            problems: 1,
            points: lost,
        });
    }
    sort_deductions(&mut deductions);
    let score = score - lost;
    let setup_directions: Vec<String> = set.iter().map(|&k| label(s.directions[k])).collect();
    let outlook = outlook::of((brep, mesh), s, &hits, &mat, &setup_directions);
    let outlook = outlook::within(outlook, (file, brep, mesh), asked, s.travel)?;
    let cap = outlook.as_ref().map(|o| o.cap(&rules.weights));
    let mut score = cap.map_or(score, |cap| score.min(cap));
    // A bent sheet part is better made another way: its milling score is capped (CamCraftLabs#314).
    if sheet.is_some() {
        score = score.min(rules.weights.sheet_score_cap);
    }
    let marks = hits
        .iter()
        .zip(&group_of)
        .map(|(h, &group)| Mark {
            rule_id: h.finding.rule_id.clone(),
            faces: h.faces.clone(),
            at: h.at,
            group,
        })
        .collect();
    let checks = summary::checks(&rules, s);
    let problems = groups::summary(&groups);
    let questions = questions::ask(brep, s, &tapped, (&mat_id, &mat))?;
    Ok(Analysis {
        summary: summary::summary_with(
            hits.len(),
            &problems,
            &setup_directions,
            &checks,
            &edges.not_measured,
        ),
        not_measured: edges.not_measured,
        checks,
        file: file.into(),
        score,
        verdict: crate::verdict::verdict(outlook.as_ref(), sheet.is_some(), score),
        outlook,
        setups: Some(set.len()),
        unread: Vec::new(),
        setups_text: setups_text(&setup_directions),
        setup_plan_text: plan::text(&setup_plan),
        hold_ways,
        setup_hints,
        rotate: None,
        other_ways,
        setup_plan,
        setup_directions,
        bbox_size: Some(size),
        volume: brep.volume,
        faces: brep.faces.len(),
        tool_min_radius: s.tool_min_radius,
        material: mat_id,
        material_factor: factor,
        coolant: s.coolant,
        deductions,
        tools: round.tools.into_iter().chain(cham.tools).collect(),
        problems,
        report: Report::new(found),
        marks,
        groups,
        envelope: near::drawn(size, &placed, travel_failed),
        machine: spec,
        questions,
        tapped,
    })
}

const MATERIAL: &str = "MACH-MATERIAL";
