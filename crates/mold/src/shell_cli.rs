//! `mold shell --silicone FILE --shell FILE [options]` (CamCraftLabs#961): whether the rigid shell of
//! a silicone mold comes off. Provenance: our own CLI.

use crate::catalog::{f0, t, tr};
use crate::finished::{Body, TOUCH_MM};
use crate::hit::face_list;
use crate::render_cli::{needs_value, unknown_argument};
use crate::rules;
use crate::settings::{label, parse_pull};
use crate::shell::{Half, STRAIGHT_DEG, Shell, shell};

fn body(name: String) -> Result<Body, String> {
    let brep = machinability::reader::load(&name)?;
    Ok(Body { name, brep })
}

/// Runs `mold shell` and gives what it prints.
pub fn run(args: &[String]) -> Result<String, String> {
    let mut silicone = Vec::new();
    let mut halves: Vec<(String, Option<[f64; 3]>)> = Vec::new();
    let mut format = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = |name: &str| it.next().cloned().ok_or_else(|| needs_value(name));
        match a.as_str() {
            "--silicone" => silicone.push(val(a)?),
            "--shell" => halves.push((val(a)?, None)),
            // The pull belongs to the half before it.
            "--pull" => match halves.last_mut() {
                Some((_, pull @ None)) => *pull = Some(parse_pull(&val(a)?)?),
                _ => return Err(t("cli.shell.pull").into()),
            },
            "--format" => format = Some(val(a)?),
            other => return Err(unknown_argument(other, "cli.shell.usage")),
        }
    }
    let format = format.unwrap_or_else(|| "text".into());
    if format != "text" && format != "json" {
        return Err(tr!("cli.format.unknown", format = format));
    }
    if silicone.is_empty() || halves.is_empty() {
        return Err(t("cli.shell.usage").into());
    }
    let silicone = silicone.into_iter().map(body);
    let silicone = silicone.collect::<Result<Vec<_>, _>>()?;
    let halves = halves.into_iter().map(|(file, pull)| {
        let body = body(file)?;
        Ok::<_, String>(Half { body, pull })
    });
    let halves = halves.collect::<Result<Vec<_>, _>>()?;
    let s = shell(&rules::rules()?, &silicone, &halves)?;
    if format == "json" {
        return serde_json::to_string_pretty(&s)
            .map(|text| text + "\n")
            .map_err(|e| e.to_string());
    }
    Ok(text(&s))
}

fn text(s: &Shell) -> String {
    let mut lines = Vec::new();
    for h in &s.halves {
        let pull = label(h.pull);
        lines.push(match (h.in_way.is_empty(), h.chosen) {
            (true, false) => tr!("cli.shell.free", file = h.name, pull = pull),
            (true, true) => tr!("cli.shell.free_chosen", file = h.name, pull = pull),
            (false, false) => tr!("cli.shell.held", file = h.name, pull = pull),
            (false, true) => tr!("cli.shell.held_chosen", file = h.name, pull = pull),
        });
        let (pct, least) = (f0(h.straight_pct), STRAIGHT_DEG);
        lines.push(if h.straight.is_empty() {
            tr!("cli.shell.straight", pct = pct, least = least)
        } else {
            let faces = face_list(&h.straight);
            tr!(
                "cli.shell.straight_faces",
                pct = pct,
                least = least,
                faces = faces
            )
        });
    }
    lines.extend(s.report.findings.iter().map(findings::render_text));
    lines.push(tr!("cli.shell.limits", touch = TOUCH_MM));
    lines.join("\n") + "\n"
}
