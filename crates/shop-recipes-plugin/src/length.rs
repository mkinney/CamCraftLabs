//! Lengths as a person types them (`2`, `2 mm`, `1/8 in`, `1 1/2"`) and as the page prints them.
//! One inch is 25.4 mm exactly. Provenance: our own code.

use serde_json::Value;

pub const MM_PER_INCH: f64 = 25.4;

/// The unit that the page prints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Mm,
    Inch,
}

/// A length and the unit it was typed in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Length {
    pub mm: f64,
    pub unit: Unit,
}

/// `x` with at most `places` decimals and no zeros at the end.
pub fn number(x: f64, places: usize) -> String {
    let s = format!("{x:.places$}");
    let s = if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.')
    } else {
        &s
    };
    if s == "-0" { "0".into() } else { s.into() }
}

impl Unit {
    /// `mm` millimetres as the page prints them: 0.01 mm or 0.001 in.
    pub fn show(self, mm: f64) -> String {
        match self {
            Unit::Mm => format!("{} mm", number(mm, 2)),
            Unit::Inch => format!("{} in", number(mm / MM_PER_INCH, 3)),
        }
    }

    /// The same, rounded up: a least size that is typed as printed is enough.
    pub fn show_up(self, mm: f64) -> String {
        self.show(self.on_step(mm, f64::ceil))
    }

    /// The same, rounded down, for a largest size.
    pub fn show_down(self, mm: f64) -> String {
        self.show(self.on_step(mm, f64::floor))
    }

    /// `mm` on a printed step. What is on a step but for the last bits of the number stays there.
    fn on_step(self, mm: f64, round: fn(f64) -> f64) -> f64 {
        let step = match self {
            Unit::Mm => 0.01,
            Unit::Inch => 0.001 * MM_PER_INCH,
        };
        let (steps, whole) = (mm / step, (mm / step).round());
        let steps = if (steps - whole).abs() < 1e-6 {
            whole
        } else {
            round(steps)
        };
        steps * step
    }

    /// `mm` millimetres as an expression of a design parameter, not rounded to the page's places.
    pub fn expression(self, mm: f64) -> String {
        match self {
            Unit::Mm => format!("{} mm", number(mm, 6)),
            Unit::Inch => format!("{} in", number(mm / MM_PER_INCH, 8)),
        }
    }

    /// A volume: cm³ or in³.
    pub fn volume(self, mm3: f64) -> String {
        match self {
            Unit::Mm => format!("{} cm³", number(mm3 / 1000.0, 1)),
            Unit::Inch => format!("{} in³", number(mm3 / MM_PER_INCH.powi(3), 2)),
        }
    }
}

/// `1/8`, `1 1/2` or `0.125`.
fn amount(s: &str) -> Option<f64> {
    let fraction = |part: &str| -> Option<f64> {
        let (a, b) = part.split_once('/')?;
        Some(a.parse::<f64>().ok()? / b.parse::<f64>().ok()?)
    };
    let parts: Vec<&str> = s.split_whitespace().collect();
    let x = match parts[..] {
        [one] if one.contains('/') => fraction(one)?,
        [one] => one.parse().ok()?,
        [whole, part] => f64::from(whole.parse::<u32>().ok()?) + fraction(part)?,
        _ => return None,
    };
    (x.is_finite() && x >= 0.0).then_some(x)
}

/// The length that `v` gives: a number is in mm, a text may name its unit. `None` when it does
/// not read as a length.
pub fn parse(v: &Value) -> Option<Length> {
    if let Some(x) = v.as_f64() {
        return (x >= 0.0).then_some(Length {
            mm: x,
            unit: Unit::Mm,
        });
    }
    let s = v.as_str()?.trim();
    let (body, unit) = if let Some(b) = s.strip_suffix("mm") {
        (b, Unit::Mm)
    } else if let Some(b) = s.strip_suffix("in").or_else(|| s.strip_suffix('"')) {
        (b, Unit::Inch)
    } else {
        (s, Unit::Mm)
    };
    let x = amount(body)?;
    let mm = match unit {
        Unit::Mm => x,
        Unit::Inch => x * MM_PER_INCH,
    };
    Some(Length { mm, unit })
}
