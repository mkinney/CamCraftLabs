//! A part check on a chosen injection press (CamCraftLabs#972): `mold check --machine ID` adds the
//! shot, clamp and size findings of `fit::check` (MOLD-SHOT, MOLD-CLAMP, MOLD-SIZE) for one cavity
//! of the part alone, before any mold is made, and folds them into the score.
//! Provenance: our own code; the limits are the sourced rows of data/mold/machines/.

use crate::catalog::{f1, f2, t, tr};
use crate::check::{Check, Mark};
use crate::fit::{self, Feed, Job, Tables};
use crate::make_checks::tris;
use crate::score::{Rating, Verdict, rate, weights};
use findings::{Finding, Report, Severity};
use machinability::brep::Brep;
use serde::Serialize;

/// What the press check measured, beside the findings it adds to the check.
#[derive(Debug, Clone, Serialize)]
pub struct OnPress {
    /// The machine id of data/mold/machines/.
    pub machine: String,
    /// The machine's name.
    pub name: String,
    /// One cavity of the part, without sprue, runner or gate, in mm3.
    pub shot_mm3: f64,
    /// The machine's shot capacity in mm3, when a source gives it as a volume.
    pub shot_capacity_mm3: Option<f64>,
    /// The shot as a share of the capacity (1.0 is the whole barrel).
    pub shot_fraction: Option<f64>,
    /// What the press check could not do, in words.
    pub notes: Vec<String>,
}

impl OnPress {
    /// One line: the machine and the shot of one cavity, with its share of the capacity when a
    /// source gives the capacity as a volume.
    pub fn line(&self) -> String {
        let shot = f2(self.shot_mm3 / 1000.0);
        match (self.shot_capacity_mm3, self.shot_fraction) {
            (Some(cap), Some(share)) => tr!(
                "press.line.capacity",
                name = self.name,
                machine = self.machine,
                shot = shot,
                share = f1(share * 100.0),
                capacity = f2(cap / 1000.0)
            ),
            _ => tr!(
                "press.line",
                name = self.name,
                machine = self.machine,
                shot = shot
            ),
        }
    }

    /// The notes, one line each.
    pub fn note_lines(&self) -> Vec<String> {
        self.notes
            .iter()
            .map(|n| tr!("press.note", note = n))
            .collect()
    }
}

/// The machines that `--machine` takes: the ids of the injection machines, sorted.
pub fn machine_ids() -> Result<Vec<String>, String> {
    let machines = crate::data::machines()?;
    Ok(machines
        .rows
        .iter()
        .filter(|(_, r)| r.kind == "machine")
        .map(|(id, _)| id.clone())
        .collect())
}

/// Reads a part, checks it and then checks it on the machine `machine`.
pub fn check_file(
    path: &str,
    s: &crate::Settings,
    machine: &str,
) -> Result<(Check, OnPress), String> {
    let b = machinability::reader::load(path)?;
    check(path, &b, s, machine)
}

/// Checks the part as `mold check` does, then on the machine `machine`.
pub fn check(
    file: &str,
    brep: &Brep,
    s: &crate::Settings,
    machine: &str,
) -> Result<(Check, OnPress), String> {
    let mut c = crate::check::check(file, brep, s)?;
    if c.process != "injection" {
        return Err(tr!("press.process", process = c.process));
    }
    let tables = Tables::shipped()?;
    // By its id or the name that the refusals of `mold make` offer (CamCraftLabs#1503).
    let id = crate::data::find_id(&tables.machines, machine);
    let machine = id.as_deref().unwrap_or(machine);
    if !tables.machines.rows.contains_key(machine) {
        return Err(tr!(
            "press.unknown",
            id = machine,
            ids = machine_ids()?.join(", ")
        ));
    }
    let part = tris(brep);
    let job = Job {
        process: c.process.clone(),
        material: c.material.clone(),
        machine: machine.to_string(),
        pull: c.pull,
        cavities: 1,
        feed: Feed::default(),
        block_mm: None,
        flow: None,
    };
    let fitted = fit::check(&part, &job, &tables)?;
    let mut notes = vec![t("press.no_feed").to_string()];
    notes.extend(fitted.notes);
    let at = centre(&part);
    let mut found = fitted.findings;
    for f in &mut found {
        f.location.file = Some(file.to_string());
        // The sprue and runner only add to the shot: a shot above the range stays above it, but
        // one below it may reach it once mold make adds them, so it is a note here.
        if f.rule_id == "MOLD-SHOT" && fitted.shot_fraction.is_some() && !fitted.shot_over {
            f.severity = Severity::Note;
            notes.push(t("press.short").to_string());
        }
    }
    c.rating = with(&c.rating, &found)?;
    add(&mut c, found, at);
    let name = tables
        .machines
        .rows
        .get(machine)
        .map_or_else(|| machine.to_string(), |r| r.name.clone());
    Ok((
        c,
        OnPress {
            machine: machine.to_string(),
            name,
            shot_mm3: fitted.shot_mm3,
            shot_capacity_mm3: fitted.shot_capacity_mm3,
            shot_fraction: fitted.shot_fraction,
            notes,
        },
    ))
}

/// The rating of the check with the press findings `extra` added. Their rules are not among
/// those of the part check, so their points add to the part's.
pub fn with(r: &Rating, extra: &[Finding]) -> Result<Rating, String> {
    let more = rate(extra, &weights()?);
    let score = match (r.score, more.score) {
        (Some(a), Some(b)) => (a + b).saturating_sub(100),
        _ => {
            return Ok(if more.score.is_none() {
                more
            } else {
                r.clone()
            });
        }
    };
    if r.verdict == Verdict::Ready && more.verdict == Verdict::Ready {
        return Ok(r.clone());
    }
    Ok(Rating {
        verdict: Verdict::Costly,
        score: Some(score),
        text: tr!("score.costly", score = score),
    })
}

/// Adds `found` to the findings of `c` with a mark at `at` each, and keeps both lists sorted by
/// severity in the same order.
fn add(c: &mut Check, found: Vec<Finding>, at: [f64; 3]) {
    let mut pairs: Vec<(Finding, Mark)> = std::mem::take(&mut c.report.findings)
        .into_iter()
        .zip(std::mem::take(&mut c.marks))
        .collect();
    pairs.extend(found.into_iter().map(|f| {
        let mark = Mark {
            rule_id: f.rule_id.clone(),
            faces: Vec::new(),
            at,
        };
        (f, mark)
    }));
    pairs.sort_by_key(|(f, _)| f.severity);
    let (findings, marks): (Vec<_>, Vec<_>) = pairs.into_iter().unzip();
    c.report = Report::new(findings);
    c.marks = marks;
}

/// The middle of the part's bounding box.
fn centre(part: &[[[f64; 3]; 3]]) -> [f64; 3] {
    let mut lo = [f64::MAX; 3];
    let mut hi = [f64::MIN; 3];
    for p in part.iter().flatten() {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    if lo[0] > hi[0] {
        return [0.0; 3];
    }
    [0, 1, 2].map(|k| (lo[k] + hi[k]) / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rating(verdict: Verdict, score: Option<u32>) -> Rating {
        Rating {
            verdict,
            score,
            text: String::new(),
        }
    }

    #[test]
    fn a_ready_press_keeps_the_rating_of_the_part() {
        let r = rating(Verdict::Costly, Some(80));
        let got = with(&r, &[]).expect("rating");
        assert_eq!((got.verdict, got.score), (Verdict::Costly, Some(80)));
    }

    #[test]
    fn a_part_that_cannot_be_made_stays_so() {
        let r = rating(Verdict::CannotBeMade, None);
        let got = with(&r, &[]).expect("rating");
        assert_eq!(got.verdict, Verdict::CannotBeMade);
    }

    #[test]
    fn the_centre_of_no_triangle_is_the_origin() {
        assert_eq!(centre(&[]), [0.0; 3]);
        let t = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 4.0, 6.0]];
        assert_eq!(centre(&[t]), [1.0, 2.0, 3.0]);
    }
}
