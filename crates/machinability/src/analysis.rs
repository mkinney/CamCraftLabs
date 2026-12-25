//! Runs all checks on a part and scores it. Provenance: our own scoring (data/machinability/rules.json weights).

use crate::access::{self, Access};
use crate::brep::Brep;
use crate::geom::{Mesh, V};
use crate::groups::{self, Group};
use crate::near::{self, Envelope};
use crate::other_ways::{self, OtherWay};
use crate::rules::{Hit, Rules, rules};
use crate::settings::{Settings, label, setups_text};
use crate::text::{sentences, tr};
use crate::{
    angles, cbore, chamfers, checks, coolant, corners, edges, finish, freeform, harden, hints,
    hold, holdways, hole_cross, hole_edge, hole_small, holes, material, plan, questions, radii,
    sheet, sheet_bend, small, specs, stock, summary, tapped, threads, tubes, walls, workhold,
};
use findings::{Report, Severity};
use serde::Serialize;
use std::collections::BTreeMap;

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
pub struct Deduction {
    pub rule_id: String,
    /// The rule's title from rules.json (CamCraftLabs#282: the score table shows it).
    pub title: String,
    /// The worst severity of the rule's findings (the colour dot of the score table).
    pub severity: Severity,
    /// The number of places (findings) of the rule.
    pub count: usize,
    /// The number of problems (groups) of the rule.
    pub problems: usize,
    pub points: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Analysis {
    pub file: String,
    /// 0 to 100. Capped when the part cannot be made as designed.
    pub score: f64,
    pub verdict: String,
    pub setups: usize,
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
    pub bbox_size: V,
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
    crate::bore::validate(brep, s)?;
    let rules = rules()?;
    let mesh = Mesh::from_brep(brep);
    if mesh.tris.is_empty() {
        return Err(tr!("part.no_mesh", file = file));
    }
    let (mat_id, mat) = material::lookup(&s.material)?;
    let (s, spec) = specs::settle(s)?;
    let s = &material::apply(&s, &mat);
    let (lo, hi) = brep.bbox();
    let size = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
    let middle = [0, 1, 2].map(|i| (lo[i] + hi[i]) / 2.0);
    let acc: Access = access::compute(&mesh, s);
    let set = acc.setups(brep, s);
    let mut hits: Vec<Hit> = Vec::new();
    hits.extend(corners::sharp(&rules, brep, &mesh, &acc, s));
    let round = radii::check(&rules, brep, &mesh, &acc, &set, s);
    hits.extend(round.hits);
    hits.extend(access::undercuts(&rules, brep, &acc, s));
    // The plan: the faces and the hold of each setup (CamCraftLabs#336).
    let setup_plan = plan::plan(brep, &mesh, &acc, &set, s);
    // The ways to hold each setup (CamCraftLabs#1084): advice from the geometry the plan has.
    let hold_ways = holdways::advices(brep, &mesh, &setup_plan, s)?;
    let mut setup_hints = hints::hints(brep, &mesh, &setup_plan, &hold_ways, s);
    let extra = hold::setups_extra(&setup_plan, &hold::overhangs(&acc, &setup_plan));
    hits.extend(access::setups_hit(&rules, brep, &set, s, extra));
    hits.extend(hold::check(&rules, brep, &setup_plan, s));
    hits.extend(crate::slot_depth::check(&rules, brep, &mesh, &acc, s, &mat));
    hits.extend(walls::deep(&rules, brep, &mesh, &acc, s));
    hits.extend(walls::thin(&rules, brep, &mesh, &acc, s));
    let tube_hits = tubes::thin(&rules, brep, &mesh, &acc, s);
    // A tube's wall is MACH-THIN-CYL-WALL's, so its bore gets no MACH-HOLE-EDGE (#612).
    let tube_faces: Vec<usize> = tube_hits.iter().flat_map(|h| h.faces.clone()).collect();
    hits.extend(tube_hits);
    hits.extend(hole_edge::check(&rules, brep, &mesh, s, &tube_faces));
    let small_hits = small::check(&rules, brep, &mesh, &acc, s);
    // A tool cannot get beside the walls of a feature that is narrower than the tool: the small
    // feature finding says it, so the same faces are not also reported as an undercut.
    let small_faces: Vec<usize> = small_hits.iter().flat_map(|h| h.faces.clone()).collect();
    hits.retain(|h| {
        h.finding.rule_id != "MACH-UNDERCUT" || !h.faces.iter().all(|f| small_faces.contains(f))
    });
    hits.extend(small_hits);
    // The walls and the fold of a closed fold (the inside of a hem) are MACH-CLOSED-FOLD's: no
    // tool enters the gap, so they are not also reported as an undercut (CamCraftLabs#314).
    let folds = sheet::folds(brep, s);
    let fold_faces: Vec<usize> = folds.iter().flat_map(|f| f.faces.clone()).collect();
    hits.retain(|h| {
        h.finding.rule_id != "MACH-UNDERCUT" || !h.faces.iter().all(|f| fold_faces.contains(f))
    });
    hits.extend(sheet::fold_hits(&rules, brep, &folds, s));
    // One look for a sheet serves both: its rays are a good part of the work on a large part.
    let strip = sheet::detect(brep, &mesh, &acc, other_ways::bend::THIN);
    let other_ways = other_ways::find(brep, &mesh, strip.as_ref(), s, (&mat_id, &mat))?;
    let sheet = strip.filter(|sh| sheet::is_thin(brep, sh.thickness, sheet::SHEET_THIN));
    if let Some(sh) = &sheet {
        hits.extend(sheet_bend::sheet_hits(&rules, brep, &mesh, sh, &mat));
    }
    hits.extend(checks::run(&checks::Part {
        rules: &rules,
        brep,
        mesh: &mesh,
        access: &acc,
        setups: &set,
        settings: s,
        material: (&mat_id, &mat),
    })?);
    hits.extend(holes::check(&rules, brep, &mesh, s)?);
    hits.extend(hole_cross::check(&rules, brep, &mesh));
    hits.extend(hole_small::check(&rules, brep, s, &mat));
    let size_hits = stock::check(&rules, brep, s);
    let travel_failed = size_hits.iter().any(|h| h.finding.rule_id == "MACH-TRAVEL");
    hits.extend(size_hits);
    hits.extend(near::check(&rules, brep, s, travel_failed));
    hits.extend(edges::check(&rules, brep, &acc, &set, s));
    let cham = chamfers::check(&rules, brep, &acc, &set, s);
    hits.extend(cham.hits);
    // A chamfer is MACH-EDGE-CHAMFER's (a stock chamfer tool, or a tilt or 3D passes at an odd
    // angle), not also MACH-ODD-ANGLE's (a tilted face). A sloped flat face stays MACH-ODD-ANGLE's
    // (tilt it, or finish it in 3D); its finding gets the 3D estimate of MACH-FREEFORM-FINISH,
    // which does not report it again (CamCraftLabs#335). A wall drafted at a stock taper angle is
    // MACH-DRAFT's: a tapered end mill, no 3D estimate.
    for mut h in angles::check(&rules, brep, s)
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
    hits.extend(tapped::check(&rules, (brep, &mesh), s, &tapped, &mat)?);
    hits.extend(cbore::check(&rules, brep, &tapped)?);
    hits.extend(finish::check(
        &rules,
        brep,
        s.finish_ra,
        (&mat_id, &mat),
        middle,
    )?);
    hits.extend(harden::check(&rules, brep, &mesh, &acc, s, &mat));
    let factor = material::factor(&mat, rules.weights.material_floor);
    hits.extend(material::check(&rules, &mat_id, &mat, factor, middle));
    if s.coolant < mat.coolant.need {
        let deep = coolant::deep_features(brep, &mesh, &acc, s);
        hits.extend(coolant::check(
            &rules, &mat_id, &mat, s.coolant, &deep, middle,
        ));
    }
    if let Some(m) = &spec {
        specs::cite(&mut hits, m);
        hits.extend(specs::spindle(&rules, m, s, (&mat_id, &mat), middle)?);
    }
    let seen = (&round.floor[..], &setup_plan[..]);
    crate::advice::add(&rules, (brep, &mesh), s, seen, &mut hits);
    // The one tight spot (CamCraftLabs#1292) is silent beside some findings, so it comes last.
    let part = (brep, &mesh, &acc);
    crate::one_tool::add(&mut setup_hints, part, &setup_plan, &hits, s);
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
    let impossible = hits
        .iter()
        .any(|h| h.finding.severity == Severity::WillFail);
    let mut score = if impossible {
        score.min(rules.weights.impossible_score_cap)
    } else {
        score
    };
    // A bent sheet part is better made another way: its milling score is capped (CamCraftLabs#314).
    if sheet.is_some() {
        score = score.min(rules.weights.sheet_score_cap);
    }
    let setup_directions: Vec<String> = set.iter().map(|&k| label(s.directions[k])).collect();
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
        summary: summary::summary(hits.len(), &problems, &setup_directions, &checks),
        checks,
        file: file.into(),
        score,
        verdict: crate::verdict::verdict(impossible, sheet.is_some(), score),
        setups: set.len(),
        setups_text: setups_text(&setup_directions),
        setup_plan_text: plan::text(&setup_plan),
        hold_ways,
        setup_hints,
        other_ways,
        setup_plan,
        setup_directions,
        bbox_size: size,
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
        envelope: near::drawn(size, s, travel_failed),
        machine: spec,
        questions,
        tapped,
    })
}

const MATERIAL: &str = "MACH-MATERIAL";

/// The title of a rule in rules.json; the id when the table has no such rule.
fn title(r: &Rules, id: &str) -> String {
    r.rules
        .get(id)
        .map_or_else(|| id.to_string(), |rule| rule.title.clone())
}

/// The order of the score table (CamCraftLabs#282): most points off first, then the worst
/// severity, then the rule id, so that equal rows always come in the same order.
pub fn sort_deductions(d: &mut [Deduction]) {
    d.sort_by(|a, b| {
        b.points
            .total_cmp(&a.points)
            .then(a.severity.cmp(&b.severity))
            .then(a.rule_id.cmp(&b.rule_id))
    });
}

/// 100 minus the points of each rule (`groups::rule_points`): the first problem of a rule
/// costs its weight by severity, a further problem of the rule a quarter, a further place of
/// one problem a small share up to a cap; one rule costs at most twice its weight. A group with
/// its own points (a graded rule, MACH-NEAR-TRAVEL) adds those instead, under the same cap.
fn score<'a>(
    r: &Rules,
    groups: impl Iterator<Item = (&'a Group, Option<f64>)>,
) -> (f64, Vec<Deduction>) {
    let w = &r.weights;
    // rule -> (places of each problem, the largest weight, the worst severity, sum of graded points)
    type Rule = (Vec<usize>, f64, Severity, Option<f64>);
    let mut by_rule: BTreeMap<&str, Rule> = BTreeMap::new();
    for (g, own) in groups {
        let weight = groups::weight(g.severity, w);
        let e = by_rule
            .entry(g.rule_id.as_str())
            .or_insert((Vec::new(), weight, g.severity, None));
        e.0.push(g.count);
        e.1 = e.1.max(weight);
        e.2 = e.2.min(g.severity);
        if let Some(p) = own {
            e.3 = Some(e.3.unwrap_or(0.0) + p);
        }
    }
    let mut total = 0.0;
    let mut list = Vec::new();
    for (id, (places, weight, severity, graded)) in by_rule {
        let points = match graded {
            Some(sum) => sum.min(weight * w.repeat_cap),
            None => groups::rule_points(weight, &places, w),
        };
        total += points;
        list.push(Deduction {
            rule_id: id.into(),
            title: title(r, id),
            severity,
            count: places.iter().sum(),
            problems: places.len(),
            points,
        });
    }
    ((100.0 - total).max(0.0), list)
}
