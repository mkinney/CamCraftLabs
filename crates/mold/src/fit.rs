//! Shot, clamp and machine fit (CamCraftLabs#233): the part's volume and projected area from its
//! own mesh, plus the feed system, against the machine and material tables. Fires MOLD-SHOT,
//! MOLD-CLAMP, MOLD-FLOW and MOLD-SIZE of data/mold/rules.json in the shared findings form.
//! Provenance: our own code; every limit is read from data/mold/*.json with its source and page.

use crate::data::{Row, Table, Value, machines, materials, processes};
use crate::mesh::{Tri, V, extents, projected_area, volume};
use crate::rules::{Rule, Rules, is_web, rules};
use findings::{Confidence, Finding, Location, Severity, Source, Suggestion, Why};

/// One inch in mm: the international inch, exactly 25.4 mm.
pub const MM_PER_IN: f64 = 25.4;

/// The feed system of one shot (sprue, runners and gates), which the part mesh does not hold.
#[derive(Debug, Clone, Copy, Default)]
pub struct Feed {
    pub volume_mm3: f64,
    /// Its area on the parting plane.
    pub projected_mm2: f64,
}

/// The gate and the nominal wall, for MOLD-FLOW.
#[derive(Debug, Clone, Copy)]
pub struct Flow {
    /// The gate, in the part's frame, in mm.
    pub gate: V,
    pub wall_mm: f64,
}

/// What to check: a part (one cavity) on a machine, in a material, by a process.
#[derive(Debug, Clone)]
pub struct Job {
    /// A process id of processes.json that runs on the injection machines of machines.json.
    pub process: String,
    pub material: String,
    pub machine: String,
    /// The direction in which the mold opens; the parting plane is normal to it.
    pub pull: V,
    pub cavities: u32,
    pub feed: Feed,
    /// The mold block in mm: two sizes across the pull, then the size along it. Without a
    /// block the part's own extents are checked, so only a part too large for the machine is found.
    pub block_mm: Option<[f64; 3]>,
    pub flow: Option<Flow>,
}

/// The sums of the check, and its findings.
#[derive(Debug, Clone, Default)]
pub struct Fit {
    pub part_volume_mm3: f64,
    pub part_projected_mm2: f64,
    /// Every cavity plus the feed system.
    pub shot_mm3: f64,
    pub projected_mm2: f64,
    pub shot_capacity_mm3: Option<f64>,
    pub shot_fraction: Option<f64>,
    /// True when the shot is above the process's share of the barrel (MOLD-SHOT).
    pub shot_over: bool,
    /// The clamp force the material needs on this area, low and high end of its range, in t.
    pub clamp_needed_t: Option<(f64, f64)>,
    pub flow_ratio: Option<f64>,
    pub findings: Vec<Finding>,
    /// What the check could not do, in words.
    pub notes: Vec<String>,
}

/// The four mold tables.
pub struct Tables {
    pub rules: Rules,
    pub processes: Table,
    pub materials: Table,
    pub machines: Table,
}

impl Tables {
    pub fn shipped() -> Result<Tables, String> {
        Ok(Tables {
            rules: rules()?,
            processes: processes()?,
            materials: materials()?,
            machines: machines()?,
        })
    }
}

/// The rows and rules that one check reads.
pub(crate) struct Ctx<'a> {
    pub t: &'a Tables,
    pub job: &'a Job,
    pub process: &'a Row,
    pub material: &'a Row,
    pub machine: &'a Row,
}

impl Ctx<'_> {
    /// The rule, when it applies to the job's process.
    pub fn rule(&self, id: &str) -> Option<&Rule> {
        self.t
            .rules
            .rules
            .get(id)
            .filter(|r| r.processes.contains(&self.job.process))
    }

    pub fn where_(&self) -> Location {
        Location {
            detail: Some(format!(
                "{} on the {}, {} cavit{}, pull {:?}",
                self.material.name,
                self.machine.name,
                self.job.cavities,
                if self.job.cavities == 1 { "y" } else { "ies" },
                self.job.pull
            )),
            ..Location::default()
        }
    }

    /// A value's source as a finding shows it: cite, then page.
    pub fn cite(&self, v: &Value) -> String {
        cite(&self.t.rules, v)
    }
}

/// A value's source as a finding shows it: cite, then page.
pub(crate) fn cite(rules: &Rules, v: &Value) -> String {
    let cite = v
        .src
        .as_ref()
        .and_then(|s| rules.sources.get(s))
        .map_or("no source", |s| s.cite.as_str());
    let page = v.page.as_deref().unwrap_or("").trim();
    if is_web(cite) || page.starts_with("PDF") {
        format!("{cite}, {page}")
    } else if page.contains(['-', ',']) {
        format!("{cite}, pp. {page}")
    } else {
        format!("{cite}, p. {page}")
    }
}

/// A sourced number of a row: the value when a checked source gives it.
pub(crate) fn known<'a>(row: &'a Row, key: &str) -> Option<&'a Value> {
    row.values.get(key).filter(|v| v.is_known() && v.checked)
}

/// A length value in mm.
pub(crate) fn mm(v: &Value) -> Option<f64> {
    let x = v.max.or(v.min)?;
    match v.unit.as_deref() {
        Some("in") => Some(x * MM_PER_IN),
        Some("mm") => Some(x),
        _ => None,
    }
}

/// A volume value in mm3; None for a shot given as a mass.
pub(crate) fn mm3(v: &Value) -> Option<f64> {
    let x = v.max.or(v.min)?;
    match v.unit.as_deref() {
        Some("in3") => Some(x * MM_PER_IN.powi(3)),
        Some("cm3") => Some(x * 1000.0),
        _ => None,
    }
}

/// One finding of a rule of the table, with the rule's source and the data values it used.
#[allow(clippy::too_many_arguments)]
pub(crate) fn finding(
    c: &Ctx,
    id: &str,
    rule: &Rule,
    severity: Severity,
    what: String,
    measured: Option<String>,
    limit: Option<String>,
    values: &[&Value],
    sure: bool,
) -> Finding {
    let mut f = sourced(&c.t.rules, id, rule, severity, what, values, sure);
    f.location = c.where_();
    f.why.measured = measured;
    f.why.limit = limit;
    f
}

/// One finding of a rule of the table with the rule's source and the data values it used, and
/// no location, measure or limit yet.
pub(crate) fn sourced(
    rules: &Rules,
    id: &str,
    rule: &Rule,
    severity: Severity,
    what: String,
    values: &[&Value],
    sure: bool,
) -> Finding {
    let mut document = rule.document();
    for v in values {
        document.push_str("; ");
        document.push_str(&cite(rules, v));
    }
    let confidence = if sure {
        Confidence::Sure
    } else {
        Confidence::Unsure
    };
    Finding {
        tool: "mold".into(),
        rule_id: id.into(),
        severity,
        what,
        location: Location::default(),
        why: Why {
            text: rule.why.clone(),
            measured: None,
            limit: None,
            source: Source {
                document: Some(document),
                page: None,
                ncfact: None,
            },
        },
        suggestions: rule
            .suggestions
            .iter()
            .map(|s| Suggestion {
                fix: s.fix.clone(),
                trade_off: s.trade_off.clone(),
                confidence,
            })
            .collect(),
        no_safe_suggestion: None,
    }
}

fn row<'a>(t: &'a Table, name: &str, id: &str) -> Result<&'a Row, String> {
    t.rows
        .get(id)
        .ok_or_else(|| format!("mold fit: no {name} {id} in {name}s"))
}

/// Shot, clamp, flow and size of one part on one machine.
pub fn check(tris: &[Tri], job: &Job, t: &Tables) -> Result<Fit, String> {
    let process = row(&t.processes, "process", &job.process)?;
    let material = row(&t.materials, "material", &job.material)?;
    let machine = row(&t.machines, "machine", &job.machine)?;
    if machine.kind != "machine" {
        return Err(format!("mold fit: {} is not a machine", job.machine));
    }
    if !["injection", "epoxy-tooling"].contains(&job.process.as_str()) {
        return Err(format!(
            "mold fit: machines.json holds injection machines; process {} has none (gravity uses CAST-MELT)",
            job.process
        ));
    }
    if !process.materials.contains(&job.material) {
        return Err(format!(
            "mold fit: process {} does not take {}",
            job.process, job.material
        ));
    }
    if job.cavities == 0 {
        return Err("mold fit: at least one cavity".into());
    }
    let feed_ok = |x: f64| x.is_finite() && x >= 0.0;
    if !feed_ok(job.feed.volume_mm3) || !feed_ok(job.feed.projected_mm2) {
        return Err("mold fit: the feed volume and area are numbers of zero or more".into());
    }
    let part_volume_mm3 = volume(tris);
    let part_projected_mm2 = projected_area(tris, job.pull)?;
    if part_volume_mm3 <= 0.0 || part_projected_mm2 <= 0.0 {
        return Err("mold fit: the mesh encloses no volume".into());
    }
    let n = f64::from(job.cavities);
    let mut fit = Fit {
        part_volume_mm3,
        part_projected_mm2,
        shot_mm3: part_volume_mm3 * n + job.feed.volume_mm3,
        projected_mm2: part_projected_mm2 * n + job.feed.projected_mm2,
        ..Fit::default()
    };
    let c = Ctx {
        t,
        job,
        process,
        material,
        machine,
    };
    crate::fit_checks::shot(&c, &mut fit)?;
    crate::fit_checks::clamp(&c, &mut fit)?;
    crate::fit_checks::flow(&c, tris, &mut fit)?;
    let block = match job.block_mm {
        Some(b) => b,
        None => {
            fit.notes.push(
                "MOLD-SIZE: no block given, so the part's own extents are checked (the steel of MOLD-BLOCK is not added)".into(),
            );
            extents(tris, job.pull)?
        }
    };
    crate::fit_checks::size(&c, block, &mut fit);
    Ok(fit)
}

/// Why the layout does not fit: a shot above the barrel's share, a clamp or a block that the
/// machine cannot take (a finding of MOLD-SHOT, MOLD-CLAMP or MOLD-SIZE that will fail).
pub fn refusal(f: &Fit) -> Option<String> {
    f.findings
        .iter()
        .filter(|x| {
            matches!(
                x.severity,
                findings::Severity::WillFail | findings::Severity::Unsafe
            )
        })
        .find(|x| match x.rule_id.as_str() {
            "MOLD-SHOT" => f.shot_over,
            id => id == "MOLD-CLAMP" || id == "MOLD-SIZE",
        })
        .map(|x| format!("{} ({})", x.what, x.rule_id))
}
