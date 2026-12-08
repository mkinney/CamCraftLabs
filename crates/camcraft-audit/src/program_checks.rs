//! The posted-program checks that compare the program with the project's own
//! settings: the unit the program states, the program number, and the comment
//! that names each operation section. Provenance: our own checks on the
//! project file and the posted program (RS-274 G20/G21 and the O word);
//! CamCraft's post format writes `(OPERATION: <name> - <comment>)`.

use findings::{Finding, Severity};
use serde_json::Value;

use crate::audit_project::{Spec, build};
use crate::nc::{Program, Unit};
use crate::posted::OpHeights;

/// The project's unit: the file states `"mm"` or `"in"` (absent means
/// millimeters, the unit of every pre-v8 file); a word neither of them is
/// states nothing the audit reads.
pub fn project_units(doc: &Value) -> Option<Unit> {
    match doc["units"].as_str() {
        None | Some("mm") => Some(Unit::Millimeter),
        Some("in") => Some(Unit::Inch),
        _ => None,
    }
}

/// The project's program number (the file's `program.number`, v61+);
/// absent states none, and the post then writes O0001.
pub fn project_program(doc: &Value) -> Option<u32> {
    doc["program"]["number"]
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
}

/// True when `section` is the posted section of operation `op`.
pub(crate) fn section_matches(section: &str, op: &str) -> bool {
    section == op
        || section
            .strip_prefix(op)
            .is_some_and(|rest| rest.starts_with(" - "))
}

/// The operation a posted section belongs to: the project operation with
/// the longest name the section matches. A short name that is a prefix of a
/// longer one (`Pocket` against `Pocket - Deep`) does not take the longer
/// one's section: that would hide the missing cut of the shorter name.
pub(crate) fn section_owner<'a>(section: &str, ops: &'a [OpHeights]) -> Option<&'a OpHeights> {
    ops.iter()
        .filter(|op| section_matches(section, &op.name))
        .max_by_key(|op| op.name.len())
}

/// The text a posted section carries after the operation's name, when it has
/// one. `None` is a section that is only the name.
fn section_comment<'a>(section: &'a str, op: &str) -> Option<&'a str> {
    section.strip_prefix(op)?.strip_prefix(" - ").map(str::trim)
}

/// The findings that compare the posted program with the project's settings.
pub fn check(
    label: &str,
    nc_label: &str,
    prog: &Program,
    ops: &[OpHeights],
    project_units: Option<Unit>,
    project_program: Option<u32>,
) -> Vec<Finding> {
    let mut out = Vec::new();
    if let (Some(project), Some(posted)) = (project_units, prog.units)
        && project != posted
    {
        out.push(both(
            build(label, unit_mismatch(project, posted)),
            label,
            nc_label,
        ));
    }
    if let Some(project) = project_program
        && let Some(posted) = prog.number.as_deref().and_then(|n| n.parse().ok())
        && project != posted
    {
        out.push(nc(build(label, program_number(project, posted)), nc_label));
    }
    for op in ops {
        let Some(section) = prog
            .sections
            .iter()
            .find(|s| section_owner(s, ops).is_some_and(|owner| owner.name == op.name))
        else {
            continue;
        };
        if section_comment(section, &op.name).is_none_or(str::is_empty) {
            out.push(nc(build(label, missing_comment(&op.name)), nc_label));
        }
    }
    out
}

fn nc(mut f: Finding, nc_label: &str) -> Finding {
    f.why.source.document = Some(format!("{nc_label} (the program the project posted)"));
    f
}

fn both(mut f: Finding, label: &str, nc_label: &str) -> Finding {
    f.why.source.document = Some(format!(
        "{label} (the project's own data) and {nc_label} (the program the project posted)"
    ));
    f
}

fn unit_mismatch(project: Unit, posted: Unit) -> Spec<'static> {
    let (project, posted) = (unit_word(project), unit_word(posted));
    Spec {
        rule: "PRJ-SET-06",
        severity: Severity::WillFail,
        what: format!("the project is in {project} but the posted program states {posted}"),
        detail: "posted program".into(),
        why: "The project's unit is the unit its dimensions, feeds and speeds are written in; a program that states the other unit runs every coordinate, feed and speed in the wrong scale.".into(),
        values: Some((format!("program states {posted}"), format!("project unit {project}"))),
        fixes: vec![("Post the program in the project's unit, or change the project to the unit the program states.", "A wrong unit scales the whole part, not only its display.")],
    }
}

fn unit_word(unit: Unit) -> &'static str {
    match unit {
        Unit::Inch => "inch",
        Unit::Millimeter => "millimeter",
    }
}

fn program_number(project: u32, posted: u32) -> Spec<'static> {
    Spec {
        rule: "PRJ-DOC-02",
        severity: Severity::Costly,
        what: format!("the project states program number {project} but the posted program is O{posted:04}"),
        detail: "posted program".into(),
        why: "The program number names the program on the control and in the setup sheet; when the project and the program disagree, the wrong program can be run or the wrong one looked up.".into(),
        values: Some((format!("posted O{posted:04}"), format!("project program {project}"))),
        fixes: vec![("Set the project's program number to the number the program posts, or post again with the project's number.", "The control's program directory changes with the number.")],
    }
}

fn missing_comment(op: &str) -> Spec<'static> {
    Spec {
        rule: "PRJ-DOC-03",
        severity: Severity::Costly,
        what: format!("operation `{op}` has no comment in its posted section"),
        detail: format!("operation {op}"),
        why: "The comment after the operation's name carries the operation type and work offset on the setup sheet and at the machine; a section that is only the name gives the operator nothing to check it against.".into(),
        values: None,
        fixes: vec![("Post with operation comments, or check the post option that writes them.", "Explanatory comments make the program longer.")],
    }
}
