//! `mold render <part> [--view V | --page [--machine ID] [--shrink PCT]] [check options]`
//! (CamCraftLabs#237), and the options of the part check that `mold check` shares.
//! Provenance: our own CLI.

use crate::make::{MakeSettings, make};
use crate::picture::part_svg;
use crate::settings::{
    Settings, parse_faces, parse_point, parse_pull, parse_side_actions, parse_snap_arms,
    parse_texture, process_and_material,
};
use crate::{check, page};
use machinability::render::View;

pub const USAGE: &str =
    "  mold render <part> [--view iso|iso-back|top|bottom|front|back|left|right] [check options]
  mold render <part> --page [--machine morgan-g100t|tormach|pim-150a] [--shrink PCT] [check options]
      SVG picture of the part with the findings marked. --page writes one HTML page instead:
      the findings marked on the part, the pieces of the mold that mold make plans for the
      machine (with --machine), and the findings. The page has no script and makes no
      outside request. Check options: --pull, --parting, --material, --texture, --side-action, --snap,
      --thread, --flow-leader, --shutoff;
      --process with a gravity casting process and its metal as --material (no --machine).";

/// Reads one option of the part check (`--pull`, `--parting`, `--material`, `--texture`,
/// `--side-action`, `--snap`, `--thread`, `--flow-leader`, `--shutoff`, the hint options `--gate`, `--cosmetic`, `--load`, and the hole-edge
/// options `--threaded` and `--glass-filled`, a flag with no value) into `s`, its value from `it`.
/// False when `a` is not such an option.
pub fn check_option(
    a: &str,
    it: &mut std::slice::Iter<String>,
    s: &mut Settings,
) -> Result<bool, String> {
    let mut val = |name: &str| it.next().cloned().ok_or(format!("{name} needs a value"));
    match a {
        "--pull" => s.pull = parse_pull(&val("--pull")?)?,
        "--parting" => {
            let p: f64 = val("--parting")?
                .parse()
                .map_err(|_| "--parting: a number of mm")?;
            if !p.is_finite() {
                return Err("--parting: a number of mm".into());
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
                return Err("--thread: give the faces and the pitch, such as F3:1.5".into());
            }
            s.threads.extend(threads);
        }
        "--hardness" => {
            let h: f64 = val("--hardness")?
                .parse()
                .map_err(|_| "--hardness: Shore A as a number")?;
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
                return Err("--snap: give the faces of the arm, such as F3,F4,F5".into());
            }
            s.snap_arms.extend(arms);
        }
        // One hinge for each option: the faces of its web, walls and rounds.
        "--hinge" => s.hinges.push(parse_faces(&val("--hinge")?)?),
        "--flow-leader" => s.flow_leaders = parse_faces(&val("--flow-leader")?)?,
        "--side-action" => {
            let sides = parse_side_actions(&val("--side-action")?)?;
            if sides.is_empty() {
                return Err("--side-action: give a direction, such as +y".into());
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
            let v = it.next().cloned().ok_or(format!("{a} needs a value"))?;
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
        let mut val = |name: &str| it.next().cloned().ok_or(format!("{name} needs a value"));
        match a.as_str() {
            "--view" => view = Some(val("--view")?),
            "--page" => as_page = true,
            "--machine" => machine = Some(val("--machine")?),
            "--shrink" => {
                let x: f64 = val("--shrink")?
                    .parse()
                    .ok()
                    .filter(|x: &f64| x.is_finite())
                    .ok_or("--shrink: a number")?;
                shrink = Some(x);
            }
            f if !f.starts_with("--") && file.is_none() => file = Some(f.to_string()),
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    let file = file.ok_or(USAGE)?;
    (s.process, s.material) = process_and_material(process.as_deref(), material.as_deref())?;
    if machine.is_some() && s.process != "injection" {
        return Err("--machine draws the injection mold; it does not apply with --process".into());
    }
    if as_page && view.is_some() {
        return Err("--view does not apply with --page (the page has its own views)".into());
    }
    if !as_page && (machine.is_some() || shrink.is_some()) {
        return Err(
            "--machine and --shrink apply with --page (the mold is drawn on the page)".into(),
        );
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
