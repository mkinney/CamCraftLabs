//! What the facts of a control say about timing: the unit of dwell times, the exact
//! stop modes and the path blending mode (G64) with its default tolerance and unit.
//! Provenance: our own reading of the fact files in `data/ncfacts/`; no manual text.
//!
//! Nothing here has a default of its own: a value that no fact gives stays `None`,
//! and the cycle time is then "not simulated".

use std::collections::BTreeMap;

use ncfacts::Fact;

use crate::rules::{Cite, Code, code_of};

/// Timing facts of one control.
#[derive(Debug, Clone, Default)]
pub struct MotionFacts {
    /// Codes whose P word is a dwell in seconds (G4, G82, G86, G89, ...).
    pub dwell_seconds: BTreeMap<Code, Cite>,
    /// Path modes that the facts describe as exact (stop at each corner): G61, G61.1.
    pub exact: BTreeMap<Code, Cite>,
    /// A fact describes G64 as path blending.
    pub blend: Option<Cite>,
    /// Tolerance of a G64 with no P word, as the facts print it.
    pub blend_default_p: Option<(f64, Cite)>,
    /// A fact says that the G64 tolerance is always in inch.
    pub blend_p_inch: Option<Cite>,
}

/// The number after the first `P` in `text` (`bare G64 defaults to P0.005 Q0` gives 0.005).
fn p_value(text: &str) -> Option<f64> {
    let at = text.find('P')?;
    let num: String = text[at + 1..]
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    num.parse().ok()
}

impl MotionFacts {
    /// Reads the timing facts among `facts` (already filtered to one control and kind).
    pub fn read<'a>(facts: impl Iterator<Item = &'a Fact>) -> MotionFacts {
        let mut m = MotionFacts::default();
        for f in facts {
            let Some(code) = code_of(&f.subject) else {
                continue;
            };
            let cite = Cite::of(f);
            let object = f.object.to_ascii_lowercase();
            let note = f.note.as_deref().unwrap_or("").to_ascii_lowercase();
            let says_seconds = match f.predicate.as_str() {
                "unit_of" => object.contains("second"),
                "takes_word" | "requires_word" | "is_a" => {
                    note.contains("dwell") && note.contains("second")
                }
                _ => false,
            };
            if says_seconds && code.0 == 'G' {
                m.dwell_seconds.entry(code).or_insert_with(|| cite.clone());
            }
            match (code, f.predicate.as_str()) {
                (('G', 610 | 611), "is_a") if object.contains("exact") => {
                    m.exact.entry(code).or_insert(cite);
                }
                (('G', 640), "is_a") if object.contains("blend") => {
                    m.blend.get_or_insert(cite);
                }
                (('G', 640), "note") if object.contains("default") => {
                    if let Some(p) = p_value(&f.object)
                        && m.blend_default_p.is_none()
                    {
                        m.blend_default_p = Some((p, cite));
                    }
                }
                (('G', 640), "unit_of") if object.contains("inch") => {
                    m.blend_p_inch.get_or_insert(cite);
                }
                _ => {}
            }
        }
        m
    }
}

#[cfg(test)]
mod tests {
    use super::p_value;

    #[test]
    fn p_value_reads_the_number_after_p() {
        assert_eq!(p_value("bare G64 defaults to P0.005 Q0"), Some(0.005));
        assert_eq!(p_value("no number here"), None);
    }
}
