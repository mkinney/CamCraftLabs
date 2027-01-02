//! What keeps a part from "Ready to make" though the rating found nothing (CamCraftLabs#1386): each
//! part of the check that the user asked for and that could not run, each place that a check could
//! not measure, and each hole that could not be judged, as a whole sentence. The requirement of the
//! design is in requirement.rs.
//! Provenance: our own code; the checks are the machinability crate's.

use crate::faces::ScFace;
use crate::tapped::thread_in_name;
use crate::text::{t, tf};
use machinability::checks::not_judged;
use machinability::tapped::key;
use machinability::text::full_stop;
use machinability::{Analysis, Settings, freeform, groups, harden, material};
use serde_json::Value;

/// Whether the names of some faces were not read: a `model.faces` call failed (`null`), or the
/// design has more bodies than were asked. No reply at all is a caller that names no faces.
pub fn unread(bodies: usize, model_faces: &[Value]) -> bool {
    model_faces.iter().any(Value::is_null)
        || (!model_faces.is_empty() && model_faces.len() < bodies)
}

/// The sentences for the rating `a` with the settings `s`; `sc` are SolidCraft's faces and
/// `unread` says that some of them are missing.
pub fn open(
    a: &Analysis,
    s: &Settings,
    sc: &[ScFace],
    unread: bool,
) -> Result<Vec<String>, String> {
    // What a check met and could not measure (CamCraftLabs#1618).
    let mut out = a.not_measured.clone();
    let (id, material) = material::lookup(&s.material)?;
    if s.hardened && !harden::applies(s, &material) {
        out.push(t("step.open.harden").to_string());
    }
    if let Some(m) = &a.machine
        && (m.max_rpm.is_none() || freeform::table()?.feed(&id, &material.group).is_none())
    {
        out.push(t("step.open.speed").to_string());
    }
    let missed = threads(a, s, sc);
    if !missed.is_empty() {
        out.push(tf("step.open.thread", &[("thread", &missed.join(", "))]));
    }
    // A face that the file reader could not read (CamCraftLabs#1630).
    let left = a.report.findings.iter();
    let left = left.filter(|f| f.rule_id == machinability::unread::RULE);
    out.extend(left.map(|f| format!("{}{}", f.what, machinability::text::full_stop())));
    if unread {
        out.push(t("step.open.faces").to_string());
    }
    out.extend(unjudged(a));
    Ok(out)
}

/// The holes for which the check does not know whether a drill comes down (CamCraftLabs#1617), each
/// text once. Their finding is a note, which is no step, but the part is not known to be ready.
fn unjudged(a: &Analysis) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let all = a.report.findings.iter();
    for f in all.filter(|f| f.rule_id == not_judged::RULE) {
        // The finding is "title: what is wrong", and here the second part says it all.
        let what = f.what.split_once(": ").map_or(&*f.what, |(_, what)| what);
        let line = format!("{}{}", groups::capital(what), full_stop());
        if !out.contains(&line) {
            out.push(line);
        }
    }
    out
}

/// The threads that the design confirms or a face names, and that no hole was checked for.
fn threads(a: &Analysis, s: &Settings, sc: &[ScFace]) -> Vec<String> {
    let in_names = sc.iter().filter_map(|f| thread_in_name(f.name.as_deref()?));
    let mut seen: Vec<String> = a
        .tapped
        .iter()
        .filter(|x| x.confirmed)
        .map(|x| key(&x.thread))
        .collect();
    let mut out = Vec::new();
    for thread in s.tapped.iter().cloned().chain(in_names) {
        let k = key(&thread);
        if !seen.contains(&k) {
            seen.push(k);
            out.push(thread);
        }
    }
    out
}
