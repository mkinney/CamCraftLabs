//! `mold render <part> [--view V | --page [--machine ID] [--shrink PCT]] [check options]`
//! (CamCraftLabs#237), and the options of the part check that `mold check` shares.
//! Provenance: our own CLI.

use crate::catalog::{t, tr};
use crate::make::{MakeSettings, make};
use crate::picture::part_svg;
use crate::settings::{
    Settings, parse_faces, parse_point, parse_pull, parse_side_actions, parse_snap_arms,
    parse_texture, process_and_material,
};
use crate::{check, page};
use machinability::render::View;

/// The error for an option at the end of the line.
pub fn needs_value(option: &str) -> String {
    tr!("cli.needs_value", option = option)
}

/// The error for an argument that a command does not take, with the text `usage` after it.
pub fn unknown_argument(argument: &str, usage: &'static str) -> String {
    tr!("cli.argument", argument = argument) + "\n" + t(usage)
}

/// Reads one option of the part check (`--pull`, `--parting`, `--material`, `--texture`,
/// `--side-action`, `--snap`, `--thread`, `--flow-leader`, `--shutoff`, the hint options `--gate`, `--cosmetic`, `--load`, and the hole-edge
/// options `--threaded` and `--glass-filled`, a flag with no value) into `s`, its value from `it`.
/// False when `a` is not such an option.
pub fn check_option(
    a: &str,
    it: &mut std::slice::Iter<String>,
    s: &mut Settings,
) -> Result<bool, String> {
    let mut val = |name: &str| it.next().cloned().ok_or_else(|| needs_value(name));
    match a {
        "--pull" => s.pull = parse_pull(&val("--pull")?)?,
        "--parting" => {
            let p: f64 = val("--parting")?.parse().map_err(|_| t("cli.parting"))?;
            if !p.is_finite() {
                return Err(t("cli.parting").into());
            }
            s.parting = Some(p);
        }
        "--material" => {
            let m = val("--material")?;
            crate::material::lookup(&m)?;
            s.material = m.trim().to_ascii_lowercase();
        }
        "--texture" => {
            let (d, faces) = parse_texture(&val("--texture")?)?;
            s.texture_depth = Some(d);
            s.texture_faces = faces;
        }
        "--thread" => {
            let threads = crate::thread::parse_threads(&val("--thread")?)?;
            if threads.is_empty() {
                return Err(t("cli.thread").into());
            }
            s.threads.extend(threads);
        }
        "--hardness" => {
            let h: f64 = val("--hardness")?.parse().map_err(|_| t("cli.hardness"))?;
            s.hardness = Some(crate::rubber::valid_hardness(h)?);
        }
        "--gate" => s.gates.push(parse_point(&val("--gate")?)?),
        "--cosmetic" => s.cosmetic_faces = parse_faces(&val("--cosmetic")?)?,
        "--load" => s.load_faces = parse_faces(&val("--load")?)?,
        "--shutoff" => s.shutoff_faces = parse_faces(&val("--shutoff")?)?,
        "--threaded" => s.threaded_faces = parse_faces(&val("--threaded")?)?,
        "--glass-filled" => s.glass_filled = true,
        "--snap" => {
            let arms = parse_snap_arms(&val("--snap")?)?;
            if arms.is_empty() {
                return Err(t("cli.snap").into());
            }
            s.snap_arms.extend(arms);
        }
        // One hinge for each option: the faces of its web, walls and rounds.
        "--hinge" => s.hinges.push(parse_faces(&val("--hinge")?)?),
        "--flow-leader" => s.flow_leaders = parse_faces(&val("--flow-leader")?)?,
        "--side-action" => {
            let sides = parse_side_actions(&val("--side-action")?)?;
            if sides.is_empty() {
                return Err(t("cli.side_action").into());
            }
            s.side_actions.extend(sides);
        }
        _ => return Ok(false),
    }
    Ok(true)
}

/// Runs `mold render` and gives what it prints: the SVG picture, or the page.
pub fn run(args: &[String]) -> Result<String, String> {
    let mut s = Settings::default();
    let (mut file, mut view, mut machine, mut shrink, mut as_page) =
        (None, None, None, None, false);
    // The process and its material are read together: a casting process takes a metal.
    let (mut process, mut material) = (None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if let "--process" | "--material" = a.as_str() {
            let v = it.next().cloned().ok_or_else(|| needs_value(a))?;
            *(if a == "--process" {
                &mut process
            } else {
                &mut material
            }) = Some(v);
            continue;
        }
        if check_option(a, &mut it, &mut s)? {
            continue;
        }
        let mut val = |name: &str| it.next().cloned().ok_or_else(|| needs_value(name));
        match a.as_str() {
            "--view" => view = Some(val("--view")?),
            "--page" => as_page = true,
            "--machine" => machine = Some(val("--machine")?),
            "--shrink" => {
                let x: f64 = val("--shrink")?
                    .parse()
                    .ok()
                    .filter(|x: &f64| x.is_finite())
                    .ok_or(t("cli.shrink"))?;
                shrink = Some(x);
            }
            f if !f.starts_with("--") && file.is_none() => file = Some(f.to_string()),
            other => return Err(unknown_argument(other, "cli.render.usage")),
        }
    }
    let file = file.ok_or(t("cli.render.usage"))?;
    (s.process, s.material) = process_and_material(process.as_deref(), material.as_deref())?;
    if machine.is_some() && s.process != "injection" {
        return Err(t("cli.machine_and_process").into());
    }
    if as_page && view.is_some() {
        return Err(t("cli.view_and_page").into());
    }
    if !as_page && (machine.is_some() || shrink.is_some()) {
        return Err(t("cli.machine_no_page").into());
    }
    let brep = machinability::reader::load(&file)?;
    if !as_page {
        let view = View::parse(view.as_deref().unwrap_or("iso"))?;
        let c = check(&file, &brep, &s)?;
        let nums = page::numbers(&c.report.findings, &c);
        return Ok(part_svg(&brep, &c, &nums, view, &page::file_name(&file)));
    }
    match machine {
        Some(m) => {
            let ms = MakeSettings {
                cavities: 1,
                check: s,
                machine: m,
                add_draft: false,
                shrink_pct: shrink,
                part_body: page::file_name(&file),
                crucible: None,
                crucible_cm3: None,
                // The page draws the injection mold of CamCraftLabs#234.
                process: "injection".into(),
                mold_material: None,
                gate_at: None,
                cosmetic_faces: Vec::new(),
                gate: Default::default(),
                open_mold: false,
            };
            let made = make(&file, &brep, &ms)?;
            Ok(page::html(&brep, &made.check, Some(&made)))
        }
        None => {
            let c = check(&file, &brep, &s)?;
            Ok(page::html(&brep, &c, None))
        }
    }
}
