//! The three inputs of the taper check, as a user writes them (CamCraftLabs#1086).
//! Provenance: our own design.

use super::Setup;
use crate::wire_limits::{WireMachine, builtin};

/// What the user says about the job. All three are needed for a check.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Inputs {
    pub machine: Option<Machine>,
    /// The part thickness in the unit of the machine's file.
    pub thickness: Option<f64>,
    pub setup: Option<Setup>,
}

/// A machine with its id, the file name in `machines/wire-edm/`.
#[derive(Debug, Clone)]
pub struct Machine {
    pub id: String,
    pub limits: WireMachine,
}

impl PartialEq for Machine {
    fn eq(&self, other: &Machine) -> bool {
        self.id == other.id
    }
}

impl Inputs {
    /// Reads the inputs as written. `control` is the built-in rule set of the run, when there is
    /// one: a machine with another control is refused.
    pub fn read(
        control: Option<&str>,
        machine: Option<&str>,
        thickness: Option<&str>,
        setup: Option<&str>,
    ) -> Result<Inputs, String> {
        let Some(id) = machine else {
            if thickness.is_some() || setup.is_some() {
                return Err("a part thickness or a setup needs the machine model too".into());
            }
            return Ok(Inputs::default());
        };
        let limits = builtin(id)?;
        if let (Some(c), Some(own)) = (control, limits.control.as_deref())
            && c != own
        {
            let model = &limits.model;
            return Err(format!("the {model} has the control `{own}`, not `{c}`"));
        }
        Ok(Inputs {
            thickness: thickness.map(|t| length(t, &limits.units)).transpose()?,
            setup: setup.map(|s| Setup::find(&limits, s)).transpose()?,
            machine: Some(Machine {
                id: id.to_string(),
                limits,
            }),
        })
    }

    /// The inputs that are not given, in words.
    pub fn missing(&self) -> String {
        [
            (self.machine.is_none(), "the machine model"),
            (self.thickness.is_none(), "the part thickness"),
            (
                self.setup.is_none(),
                "the setup fitted (guides, nozzle or kit)",
            ),
        ]
        .into_iter()
        .filter_map(|(gone, what)| gone.then_some(what))
        .collect::<Vec<_>>()
        .join(", ")
    }
}

/// A length as written, in `units` (`mm` or `inch`): a number, or a number with `mm` or `in`.
pub fn length(text: &str, units: &str) -> Result<f64, String> {
    let t = text.trim().to_lowercase();
    let (number, from) = match (t.strip_suffix("mm"), t.strip_suffix("in")) {
        (Some(n), _) => (n, "mm"),
        (_, Some(n)) => (n, "inch"),
        _ => (t.as_str(), units),
    };
    let v = number.trim().parse::<f64>().unwrap_or(0.0);
    if !v.is_finite() || v <= 0.0 {
        return Err(format!(
            "part thickness `{text}`: give a length such as `40mm` or `1.5in`"
        ));
    }
    Ok(match (from, units) {
        ("mm", "inch") => v / 25.4,
        ("inch", "mm") => v * 25.4,
        _ => v,
    })
}
