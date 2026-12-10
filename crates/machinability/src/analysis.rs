//! Runs all checks on a part and scores it. Provenance: our own scoring (data/machinability/rules.json weights).

use crate::access::{self, Access};
use crate::brep::Brep;
use crate::geom::{Mesh, V};
use crate::near::{self, Envelope};
use crate::rules::{Hit, Rules, rules};
use crate::settings::{Settings, label, setups_text};
use crate::{
    angles, corners, holes, material, small, stock, summary, threads, tubes, walls, workhold,
};
use findings::{Finding, Report, Severity};
use serde::Serialize;
use std::collections::BTreeMap;

/// What the picture marks for one finding (same order as the findings).
#[derive(Debug, Clone, Serialize)]
pub struct Mark {
    pub rule_id: String,
    pub faces: Vec<usize>,
    pub at: V,
}

#[derive(Debug, Clone, Serialize)]
pub struct Deduction {
    pub rule_id: String,
    pub count: usize,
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
    /// The titles of the rules that ran (CamCraftLabs#261).
    pub checks: Vec<String>,
    /// The plain summary; shown when there are no findings, for example `No problems found: all
    /// faces reachable in 1 setup (top). Checked: ... Not checked: see the notes below.`
    pub summary: String,
    pub bbox_size: V,
    pub volume: f64,
    /// The work material (an id of materials.json) and the factor the score was multiplied by.
    pub material: String,
    pub material_factor: f64,
    pub deductions: Vec<Deduction>,
    pub report: Report,
    pub marks: Vec<Mark>,
    /// The part in the machine travel, when a travel is given (MACH-NEAR-TRAVEL, the envelope
    /// drawing of the page).
    pub envelope: Option<Envelope>,
}

pub fn analyze(file: &str, brep: &Brep, s: &Settings) -> Result<Analysis, String> {
    let rules = rules()?;
    let mesh = Mesh::from_brep(brep);
    if mesh.tris.is_empty() {
        return Err(format!("{file}: the part has no surface mesh"));
    }
    let (mat_id, mat) = material::lookup(&s.material)?;
    let s = &material::apply(s, &mat);
    let (lo, hi) = brep.bbox();
    let size = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
    let middle = [
        (lo[0] + hi[0]) / 2.0,
        (lo[1] + hi[1]) / 2.0,
        (lo[2] + hi[2]) / 2.0,
    ];
    let acc: Access = access::compute(&mesh, s);
    let set = acc.setups(brep, s);
    let mut hits: Vec<Hit> = Vec::new();
    hits.extend(corners::sharp(&rules, brep, &mesh, &acc, s));
    hits.extend(corners::radii(&rules, brep, s));
    hits.extend(access::undercuts(&rules, brep, &acc, s));
    hits.extend(access::setups_hit(&rules, brep, &set, s));
    hits.extend(walls::deep(&rules, brep, &mesh, &acc, s));
    hits.extend(walls::thin(&rules, brep, &mesh, &acc, s));
    hits.extend(tubes::thin(&rules, brep, &mesh, &acc, s));
    let small_hits = small::check(&rules, brep, &mesh, &acc, s);
    // A tool cannot get beside the walls of a feature that is narrower than the tool: the small
    // feature finding says it, so the same faces are not also reported as an undercut.
    let small_faces: Vec<usize> = small_hits.iter().flat_map(|h| h.faces.clone()).collect();
    hits.retain(|h| {
        h.finding.rule_id != "MACH-UNDERCUT" || !h.faces.iter().all(|f| small_faces.contains(f))
    });
    hits.extend(small_hits);
    hits.extend(holes::check(&rules, brep, s));
    let size_hits = stock::check(&rules, brep, s);
    let travel_failed = size_hits.iter().any(|h| h.finding.rule_id == "MACH-TRAVEL");
    hits.extend(size_hits);
    hits.extend(near::check(&rules, brep, s, travel_failed));
    hits.extend(angles::check(&rules, brep));
    hits.extend(workhold::thin(&rules, brep, s));
    hits.extend(workhold::clamp(&rules, brep, s));
    for t in &s.threads {
        hits.extend(threads::check(&rules, t, &mat, middle)?);
    }
    let factor = material::factor(&mat, rules.weights.material_floor);
    hits.extend(material::check(&rules, &mat_id, &mat, factor, middle));
    for h in &mut hits {
        h.finding.location.file = Some(file.to_string());
    }
    hits.sort_by_key(|h| h.finding.severity);
    // The material finding explains the factor and takes no points of its own.
    let (score, mut deductions) = score(
        &rules,
        hits.iter()
            .filter(|h| h.finding.rule_id != MATERIAL)
            .map(|h| (&h.finding, h.points)),
    );
    let lost = score * (1.0 - factor);
    if lost > 0.0 {
        deductions.push(Deduction {
            rule_id: MATERIAL.into(),
            count: 1,
            points: lost,
        });
    }
    let score = score - lost;
    let impossible = hits
        .iter()
        .any(|h| h.finding.severity == Severity::WillFail);
    let setup_directions: Vec<String> = set.iter().map(|&k| label(s.directions[k])).collect();
    let marks = hits
        .iter()
        .map(|h| Mark {
            rule_id: h.finding.rule_id.clone(),
            faces: h.faces.clone(),
            at: h.at,
        })
        .collect();
    let checks = summary::checks(&rules, s);
    Ok(Analysis {
        summary: summary::summary(hits.len(), &setup_directions, &checks),
        checks,
        file: file.into(),
        score: if impossible {
            score.min(rules.weights.impossible_score_cap)
        } else {
            score
        },
        verdict: verdict(impossible, score),
        setups: set.len(),
        setups_text: setups_text(&setup_directions),
        setup_directions,
        bbox_size: size,
        volume: brep.volume,
        material: mat_id,
        material_factor: factor,
        deductions,
        report: Report::new(hits.into_iter().map(|h| h.finding).collect()),
        marks,
        envelope: near::envelope(size, s),
    })
}

const MATERIAL: &str = "MACH-MATERIAL";

fn verdict(impossible: bool, score: f64) -> String {
    if impossible {
        "impossible on 3-axis as designed".into()
    } else if score >= 90.0 {
        "easy".into()
    } else if score >= 70.0 {
        "moderate".into()
    } else {
        "hard".into()
    }
}

/// 100 minus the weight of each finding by severity; a repeat of the same rule counts a
/// quarter, and the total of one rule is at most twice its weight. A finding with its own
/// points (a graded rule, MACH-NEAR-TRAVEL) adds those instead, under the same cap.
pub fn score<'a>(
    r: &Rules,
    findings: impl Iterator<Item = (&'a Finding, Option<f64>)>,
) -> (f64, Vec<Deduction>) {
    let w = &r.weights;
    // count, weight, sum of graded points (None: the rule is not graded)
    let mut by_rule: BTreeMap<&str, (usize, f64, Option<f64>)> = BTreeMap::new();
    for (f, own) in findings {
        let weight = match f.severity {
            Severity::Unsafe | Severity::WillFail => w.will_fail,
            Severity::Costly => w.costly,
            Severity::Note => w.note,
        };
        let e = by_rule
            .entry(f.rule_id.as_str())
            .or_insert((0, weight, None));
        e.0 += 1;
        e.1 = e.1.max(weight);
        if let Some(p) = own {
            e.2 = Some(e.2.unwrap_or(0.0) + p);
        }
    }
    let mut total = 0.0;
    let mut list = Vec::new();
    for (id, (n, weight, graded)) in by_rule {
        let points = match graded {
            Some(sum) => sum,
            None => weight * (1.0 + w.repeat_factor * (n as f64 - 1.0)),
        }
        .min(weight * w.repeat_cap);
        total += points;
        list.push(Deduction {
            rule_id: id.into(),
            count: n,
            points,
        });
    }
    ((100.0 - total).max(0.0), list)
}
