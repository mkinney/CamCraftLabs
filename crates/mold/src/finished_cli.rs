//! `mold finished --master FILE [options]` (CamCraftLabs#961): a look at the bodies of a finished
//! silicone mold. Provenance: our own CLI.

use crate::catalog::{f0, f2, faces_near, t, tr};
use crate::finished::{Body, Cover, Finished, MOST_SHRINK_PCT, Mold, TOUCH_MM, finished};
use crate::finished_scale::{along, factor};
use crate::hit::face_list;
use crate::render_cli::{needs_value, unknown_argument};
use crate::rules;

fn body(name: String) -> Result<Body, String> {
    let brep = machinability::reader::load(&name)?;
    Ok(Body { name, brep })
}

/// Runs `mold finished` and gives what it prints.
pub fn run(args: &[String]) -> Result<String, String> {
    let (mut master, mut part, mut shrink, mut format) = (None, None, None, None);
    let (mut silicone, mut inserts) = (Vec::new(), Vec::new());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = |name: &str| it.next().cloned().ok_or_else(|| needs_value(name));
        match a.as_str() {
            "--master" => master = Some(val(a)?),
            "--silicone" => silicone.push(val(a)?),
            "--insert" => inserts.push(val(a)?),
            "--part" => part = Some(val(a)?),
            "--shrink" => {
                let pct = val(a)?.trim().parse().ok();
                let pct = pct.filter(|x: &f64| x.abs() <= MOST_SHRINK_PCT);
                let refused = || tr!("cli.finished.shrink", most = MOST_SHRINK_PCT);
                shrink = Some(pct.ok_or_else(refused)?);
            }
            "--format" => format = Some(val(a)?),
            other => return Err(unknown_argument(other, "cli.finished.usage")),
        }
    }
    let format = format.unwrap_or_else(|| "text".into());
    if format != "text" && format != "json" {
        return Err(tr!("cli.format.unknown", format = format));
    }
    let master = master.ok_or(t("cli.finished.usage"))?;
    let part = match (part, shrink) {
        (Some(file), Some(pct)) => Some((file, pct)),
        (None, None) => None,
        _ => return Err(t("cli.finished.pair").into()),
    };
    if silicone.is_empty() && inserts.is_empty() && part.is_none() {
        return Err(t("cli.finished.usage").into());
    }
    let bodies = |files: Vec<String>| files.into_iter().map(body).collect::<Result<Vec<_>, _>>();
    let mold = Mold {
        master: body(master)?,
        silicone: bodies(silicone)?,
        inserts: bodies(inserts)?,
        part: match part {
            Some((file, pct)) => Some((body(file)?, pct)),
            None => None,
        },
    };
    let f = finished(&rules::rules()?, &mold)?;
    if format == "json" {
        return serde_json::to_string_pretty(&f)
            .map(|text| text + "\n")
            .map_err(|e| e.to_string());
    }
    Ok(text(&f))
}

fn text(f: &Finished) -> String {
    let mut lines = Vec::new();
    for p in &f.silicone {
        if p.cavity.is_empty() {
            lines.push(tr!("cli.finished.apart", file = p.name));
            continue;
        }
        lines.push(match &p.thinnest {
            Some(g) => tr!(
                "cli.finished.thinnest",
                file = p.name,
                gap = f2(g.mm),
                cavity = faces_near(&[g.from_face], g.from),
                other = faces_near(&[g.to_face], g.to)
            ),
            None => tr!("cli.finished.no_wall", file = p.name),
        });
        if let Some(g) = &p.to_opening {
            lines.push(tr!(
                "cli.finished.to_opening",
                gap = f2(g.mm),
                cavity = faces_near(&[g.from_face], g.from),
                other = faces_near(&[g.to_face], g.to)
            ));
        }
        let pct = f0(p.cavity_pct);
        lines.push(if p.openings.is_empty() {
            tr!("cli.finished.shut", pct = pct)
        } else {
            let faces = face_list(&p.openings);
            tr!("cli.finished.open", pct = pct, faces = faces)
        });
    }
    let shown = |i: &&crate::finished::Insert| matches!(i.cover, Cover::Silicone | Cover::Unknown);
    for i in f.inserts.iter().filter(shown) {
        let g = &i.nearest;
        lines.push(tr!(
            "cli.finished.insert",
            file = i.name,
            gap = f2(g.mm),
            place = faces_near(&[g.from_face], g.from),
            part = faces_near(&[g.to_face], g.to)
        ));
        if i.cover == Cover::Unknown {
            lines.push(t("cli.finished.unchecked").into());
        }
    }
    if let Some(s) = &f.scale {
        lines.push(tr!(
            "cli.finished.scale",
            scale = factor(s.by_volume),
            along = along(s),
            pct = s.shrink_pct,
            asked = factor(s.asked[0])
        ));
        if !s.volume_exact {
            lines.push(tr!("cli.finished.mesh_volume", off = factor(s.volume_off)));
        }
    }
    lines.extend(f.report.findings.iter().map(findings::render_text));
    lines.push(tr!("cli.finished.limits", touch = TOUCH_MM));
    lines.join("\n") + "\n"
}
