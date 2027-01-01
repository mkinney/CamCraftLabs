//! A size that a parameter may drive (CamCraftLabs#1669). A fix that writes a number over a
//! feature's size would cut it off from its parameter without a word. So it writes one only over a
//! size that is proven to be plain numbers; any other is refused, with the expression named.
//! Provenance: our own code against SolidCraft's public source (Apache-2.0), v0.78.0: a size is the
//! text of an expression (`timeline.inspect`'s `definition`); its units, its full-width digits and
//! that an exponent touches its number are from `crates/doc/src/expr.rs`.

use crate::text::tf;
use serde_json::Value;

/// The length units of SolidCraft's table, the micrometre also with the Greek letter mu, and its
/// inch and foot signs. SolidCraft gives no parameter one of these names.
const UNITS: [&str; 17] = [
    "mm", "cm", "m", "um", "\u{b5}m", "\u{3bc}m", "in", "inch", "ft", "yd", "km", "mil", "nm",
    "\"", "\u{2033}", "'", "\u{2032}",
];

/// What follows the number at the start of `text`: digits with at most one decimal point, and an
/// exponent when it touches them. `None` when no such number starts there.
fn after_number(text: &str) -> Option<&str> {
    let digits = |t: &'_ str| t.chars().take_while(char::is_ascii_digit).count();
    let whole = digits(text);
    let mut rest = text.get(whole..)?;
    let mut count = whole;
    if let Some(part) = rest.strip_prefix('.') {
        let n = digits(part);
        count += n;
        rest = part.get(n..)?;
    }
    if count == 0 || rest.starts_with('.') {
        return None;
    }
    if let Some(power) = rest.strip_prefix(['e', 'E']) {
        let power = power.strip_prefix(['+', '-']).unwrap_or(power);
        let n = digits(power);
        if n > 0 {
            return power.get(n..);
        }
    }
    Some(rest)
}

/// Whether `text` is proven to be plain numbers: numbers, `+ - * /`, brackets, and length units
/// that follow a number or a bracket. Everything else is not, so that a doubt refuses the fix.
fn is_plain(text: &str) -> bool {
    let ascii = |c: char| match c {
        '\u{ff10}'..='\u{ff19}' => char::from_u32(u32::from(c) - 0xfee0).unwrap_or(c),
        _ => c,
    };
    let text: String = text.chars().map(ascii).collect();
    let mut rest = text.trim_start();
    let (mut numbers, mut unit_may_follow) = (false, false);
    while let Some(c) = rest.chars().next() {
        let after = if c.is_ascii_digit() || c == '.' {
            (numbers, unit_may_follow) = (true, true);
            after_number(rest)
        } else if "+-*/()".contains(c) {
            unit_may_follow = c == ')';
            rest.get(1..)
        } else {
            // A whole word or one sign.
            let in_word = |c: char| c.is_alphanumeric() || c == '_';
            let end = rest.find(|c| !in_word(c)).unwrap_or(rest.len());
            let (unit, after) = rest.split_at(end.max(c.len_utf8()));
            let known = unit_may_follow && UNITS.contains(&unit);
            unit_may_follow = false;
            known.then_some(after)
        };
        let Some(after) = after else {
            return false;
        };
        rest = after.trim_start();
    }
    numbers
}

/// Nothing when a number may replace the radius of the Fillet feature `name` (its
/// `timeline.inspect` reply), or why not: the radius is not proven to be plain numbers.
pub fn plain_radius(inspected: &Value, name: &str) -> Result<(), String> {
    let radius = &inspected["definition"]["radius"];
    let expression = match radius {
        Value::Number(_) => return Ok(()),
        Value::String(text) if is_plain(text) => return Ok(()),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    };
    Err(tf(
        "fillet.driven",
        &[("name", &name), ("expression", &expression)],
    ))
}
