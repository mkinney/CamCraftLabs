//! Optional machine limits for one run: the travel of each axis in the work coordinates of the
//! job, the spindle maximum and the feed maximum, each with the source the user gives. Our own
//! format (CamCraftLabs#663); the numbers come from the user's machine, never from this crate.

use serde::Deserialize;

use crate::Error;
use crate::state::Units;

/// Machine limits as JSON:
/// `{"units":"in","source":"...","x":[-6,6],"y":[-3,3],"z":[-4,0.5],"spindle_max":10000,"feed_max":135}`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    /// `in` or `mm`: the unit of every number here (rpm excepted).
    pub units: String,
    /// Where the numbers come from (a manual and page, a machine file), shown with each finding.
    pub source: String,
    /// Travel of X, Y and Z, `[min, max]`, in the work coordinates of the job (machine travel
    /// minus the work offset). An axis left out is not checked.
    #[serde(default)]
    pub x: Option<[f64; 2]>,
    #[serde(default)]
    pub y: Option<[f64; 2]>,
    #[serde(default)]
    pub z: Option<[f64; 2]>,
    #[serde(default)]
    pub spindle_max: Option<f64>,
    /// Maximum programmed feed in units per minute.
    #[serde(default)]
    pub feed_max: Option<f64>,
}

impl Limits {
    pub fn from_json(text: &str) -> Result<Self, Error> {
        let l: Self = serde_json::from_str(text).map_err(|e| Error::Limits(e.to_string()))?;
        l.validate()?;
        Ok(l)
    }

    /// Validates numeric limits, including values constructed directly by Rust callers.
    /// Zero maxima and equal travel endpoints are allowed; negative maxima are not.
    pub fn validate(&self) -> Result<(), Error> {
        self.unit()?;
        if self.source.trim().is_empty() {
            return Err(Error::Limits(
                "source: need a nonempty description of where the machine limits come from".into(),
            ));
        }
        for (name, r) in [("x", self.x), ("y", self.y), ("z", self.z)] {
            if let Some([lo, hi]) = r
                && !(lo.is_finite() && hi.is_finite() && lo <= hi)
            {
                return Err(Error::Limits(format!(
                    "{name}: need finite [min, max] with min <= max"
                )));
            }
        }
        for (name, max) in [
            ("spindle_max", self.spindle_max),
            ("feed_max", self.feed_max),
        ] {
            if let Some(max) = max
                && !(max.is_finite() && max >= 0.0)
            {
                return Err(Error::Limits(format!(
                    "{name}: need a finite, nonnegative maximum"
                )));
            }
        }
        Ok(())
    }

    pub fn unit(&self) -> Result<Units, Error> {
        match self.units.as_str() {
            "in" => Ok(Units::Inch),
            "mm" => Ok(Units::Mm),
            u => Err(Error::Limits(format!(
                "units must be \"in\" or \"mm\", not {u:?}"
            ))),
        }
    }

    /// The travel ranges by axis index.
    pub fn travel(&self) -> [Option<[f64; 2]>; 3] {
        [self.x, self.y, self.z]
    }

    /// Number of limits given (for the coverage table).
    pub fn count(&self) -> usize {
        self.travel().iter().flatten().count()
            + usize::from(self.spindle_max.is_some())
            + usize::from(self.feed_max.is_some())
    }

    /// Factor from program units to the units of these limits.
    pub fn factor(&self, program: Option<Units>) -> Option<f64> {
        let mine = self.unit().ok()?;
        Some(match (program?, mine) {
            (Units::Inch, Units::Mm) => 25.4,
            (Units::Mm, Units::Inch) => 1.0 / 25.4,
            _ => 1.0,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_and_rejects() {
        let l = Limits::from_json(r#"{"units":"in","source":"test","x":[-1,1],"spindle_max":100}"#);
        assert!(l.as_ref().is_ok_and(|l| l.count() == 2));
        assert!(Limits::from_json(r#"{"units":"ft","source":"t"}"#).is_err());
        assert!(Limits::from_json(r#"{"units":"in","source":"t","x":[1,-1]}"#).is_err());
        assert!(Limits::from_json(r#"{"units":"in","source":"t","w":[1,2]}"#).is_err());
        let l = Limits::from_json(r#"{"units":"mm","source":"t"}"#);
        assert_eq!(l.ok().and_then(|l| l.factor(Some(Units::Inch))), Some(25.4));
    }
}
