//! Inch and millimetre entry for the calculators. The formulas run in the units of the data file
//! (mm, m/min, mm/min); this module turns the user's inch values into those and the results back.
//! Constants: 1 in = 25.4 mm and 1 ft = 12 in = 0.3048 m, both exact by definition of the inch.

use serde_json::{Map, Value};

/// The unit system the user types and reads in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum System {
    Metric,
    Inch,
}

const MM_PER_IN: f64 = 25.4;
const M_PER_FT: f64 = 0.3048;

impl System {
    /// Reads `"units"` of the values object: absent or "mm" is metric, "inch" is inch.
    pub fn from_values(v: &Map<String, Value>) -> Result<System, String> {
        match v.get("units") {
            None => Ok(System::Metric),
            Some(Value::String(s)) if s == "mm" => Ok(System::Metric),
            Some(Value::String(s)) if s == "inch" => Ok(System::Inch),
            Some(_) => Err("units must be \"mm\" or \"inch\"".into()),
        }
    }

    /// How many data-file units one unit of this system is, for a quantity whose data-file
    /// unit is `unit`. 1 for quantities that have no inch form (rev/min, degrees, counts).
    pub fn to_metric(self, unit: &str) -> f64 {
        if self == System::Metric {
            return 1.0;
        }
        match unit {
            "mm" | "mm/min" => MM_PER_IN,
            "m/min" => M_PER_FT,
            _ => 1.0,
        }
    }

    /// The unit label in this system.
    pub fn label(self, unit: &'static str) -> &'static str {
        if self == System::Metric {
            return unit;
        }
        match unit {
            "mm" => "in",
            "mm/min" => "in/min",
            "m/min" => "ft/min",
            other => other,
        }
    }
}
