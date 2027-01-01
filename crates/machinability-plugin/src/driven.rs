//! A size that a parameter drives (CamCraftLabs#1669). A fix that writes a number over a feature's
//! size would cut it off from its parameter without a word, so it is refused instead, with the
//! expression named.
//! Provenance: our own code against SolidCraft's public source (Apache-2.0), v0.78.0: a size is the
//! text of an expression (`timeline.inspect`'s `definition`), and a name in it starts with a letter
//! or an underscore (`crates/engine/src/schema/parameters.rs`).

use crate::text::tf;
use serde_json::Value;

/// The units of a length. Any other word is taken for a name, so that a doubt refuses the fix.
const UNITS: [&str; 9] = ["mm", "cm", "dm", "m", "um", "µm", "in", "inch", "ft"];

/// Whether `text` uses a name: a parameter, another feature's size or a function. Numbers, their
/// units (`7`, `7 mm`, `1/4 in`) and arithmetic with them use none.
pub fn has_name(text: &str) -> bool {
    let mut rest = text.trim_start();
    // A unit follows a number or a bracket; the same word anywhere else is a name.
    let mut number = false;
    while let Some(c) = rest.chars().next() {
        if c.is_alphabetic() || c == '_' {
            let in_word = |c: char| c.is_alphanumeric() || c == '_';
            let end = rest.find(|c| !in_word(c)).unwrap_or(rest.len());
            let (word, after) = rest.split_at(end);
            // The power of ten of a number: `1e3`, `1e-3`.
            let power = word.strip_prefix(['e', 'E']).is_some_and(|d| {
                d.chars().all(|c| c.is_ascii_digit())
                    && (!d.is_empty() || after.starts_with(['+', '-']))
            });
            if !number || !(power || UNITS.contains(&word)) {
                return true;
            }
            number = power;
            rest = after.trim_start();
        } else {
            number = c.is_ascii_digit() || c == '.' || c == ')';
            rest = rest.get(c.len_utf8()..).unwrap_or("").trim_start();
        }
    }
    false
}

/// Nothing when a number may replace the radius of the Fillet feature `name` (its
/// `timeline.inspect` reply), or why not: its radius is an expression with a name in it.
pub fn plain_radius(inspected: &Value, name: &str) -> Result<(), String> {
    match inspected["definition"]["radius"].as_str() {
        Some(radius) if has_name(radius) => Err(tf(
            "fillet.driven",
            &[("name", &name), ("expression", &radius)],
        )),
        _ => Ok(()),
    }
}
