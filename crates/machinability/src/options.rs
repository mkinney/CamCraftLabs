//! The options that `analyze`, `render`, `fix` and `make` share: each sets one of the settings.
//! Provenance: our own CLI.

use super::unknown_argument;
use machinability::coolant::Coolant;
use machinability::settings::{length, parse_directions, parse_thread, size};
use machinability::text::{t, tf};
use machinability::{Settings, finish, machines};

fn triple(text: &str) -> Result<[f64; 3], String> {
    let n: Vec<f64> = text
        .split(',')
        .filter_map(|x| x.trim().parse().ok())
        .collect();
    match n.as_slice() {
        [x, y, z] => Ok([*x, *y, *z]),
        _ => Err(tf("cli.triple", &[("text", &text)])),
    }
}

/// The coolant given with `--coolant` and the one of the `--machine`, kept apart until all
/// arguments are read: the machine fills the coolant only when `--coolant` is not given
/// (CamCraftLabs#290).
#[derive(Default)]
pub struct Coolants {
    given: Option<Coolant>,
    machine: Option<Coolant>,
}

impl Coolants {
    pub fn apply(&self, s: &mut Settings) {
        s.coolant = machines::coolant_for(self.machine, self.given);
    }
}

/// Sets one analyze option, `--option value` or `--option=value` (as the hint prints it,
/// CamCraftLabs#1642); false when `a` is not one. An option that takes no value is refused with one.
pub fn setting(
    a: &str,
    value: &mut dyn FnMut(&str) -> Result<String, String>,
    s: &mut Settings,
    c: &mut Coolants,
) -> Result<bool, String> {
    let own = a.split_once('=').filter(|_| a.starts_with("--"));
    let Some((name, own)) = own else {
        return set(a, value, s, c);
    };
    let mut is_taken = false;
    let mut take = |_: &str| {
        is_taken = true;
        Ok(own.to_string())
    };
    let is_known = set(name, &mut take, s, c)?;
    if is_known && !is_taken {
        return Err(unknown_argument(a));
    }
    Ok(is_known)
}

fn set(
    a: &str,
    value: &mut dyn FnMut(&str) -> Result<String, String>,
    s: &mut Settings,
    c: &mut Coolants,
) -> Result<bool, String> {
    match a {
        "--directions" => s.directions = parse_directions(&value(a)?)?,
        "--tool-min-radius" => {
            s.tool_min_radius = value(a)?
                .parse()
                .map_err(|_| tf("cli.number", &[("option", &a)]))?
        }
        "--stock" => s.stock = Some(size("--stock", triple(&value(a)?)?)?),
        "--travel" | "--machine" if s.travel.is_some() => {
            return Err(t("cli.travel_twice").into());
        }
        "--travel" => s.travel = Some(size("--travel", triple(&value(a)?)?)?),
        "--workholding-height" | "--tool-length" | "--min-drill" | "--vise-width" => {
            let x = value(a)?
                .parse::<f64>()
                .map_err(|_| tf("cli.number_mm", &[("option", &a)]))?;
            let x = length(a, x)?;
            match a {
                "--tool-length" => s.tool_length = Some(x),
                "--min-drill" => s.min_drill = x,
                "--vise-width" => s.vise_width = x,
                _ => s.workholding_height = Some(x),
            }
        }
        "--machine" => {
            let m = machines::lookup(&value(a)?)?;
            s.travel = Some(m.travel_mm);
            c.machine = m.coolant;
            // A machine with specs: its manual facts, cited in the findings (CamCraftLabs#572).
            machinability::specs::pick(s, &m.id)?;
        }
        "--material" => {
            s.material = machinability::material::lookup(&value(a)?)?.0;
        }
        "--coolant" => c.given = Some(machinability::coolant::parse(&value(a)?)?),
        "--thread" => s.threads.push(parse_thread(&value(a)?)?),
        "--bored-hole" => s
            .bored_holes
            .extend(numbers(&value(a)?).map_err(|_| t("cli.bored_hole"))?),
        "--finish" => s.finish_ra = finish::parse(&value(a)?)?,
        "--hardened" => s.hardened = true,
        "--square-fit" => s.square_fit = Some(true),
        "--seal-face" => s.seal_faces.extend(numbers(&value(a)?)?),
        "--own" => s.own = machinability::other_ways::parse_own(&value(a)?)?,
        "--prototype" => s.prototype = true,
        _ => return Ok(false),
    }
    Ok(true)
}

pub fn numbers(text: &str) -> Result<Vec<usize>, String> {
    text.split(',')
        .map(|x| {
            x.trim()
                .parse::<usize>()
                .map_err(|_| tf("cli.finding", &[("text", &x)]))
        })
        .collect()
}
