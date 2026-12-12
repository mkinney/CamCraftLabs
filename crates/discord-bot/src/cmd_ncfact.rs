//! `/ncfact <control> <code>`: the cited facts of a G or M code on a control, from
//! `data/ncfacts` (CamCraftLabs#2, #32) through the `ncfacts` crate. Our own code.

use ncfacts::FactSet;
use serde_json::Value;

use crate::reply::{ADVICE, Reply, list, opt_bool, opt_str};

const MAX_LISTED: usize = 10;

/// The spellings of one code that the data may use: `G1` and `G01`, any case.
fn spellings(code: &str) -> Vec<String> {
    let up = code.trim().to_ascii_uppercase();
    let mut out = vec![up.clone()];
    let mut chars = up.chars();
    if let Some(letter) = chars.next().filter(char::is_ascii_alphabetic) {
        let rest = chars.as_str();
        let (int, frac) = rest
            .split_once('.')
            .map_or((rest, None), |(a, b)| (a, Some(b)));
        if !int.is_empty() && int.chars().all(|c| c.is_ascii_digit()) {
            let tail = frac.map_or(String::new(), |f| format!(".{f}"));
            let bare = int.trim_start_matches('0');
            let bare = if bare.is_empty() { "0" } else { bare };
            let mut more = vec![format!("{letter}{bare}{tail}")];
            if bare.len() == 1 {
                more.push(format!("{letter}0{bare}{tail}"));
            }
            for m in more {
                if !out.contains(&m) {
                    out.push(m);
                }
            }
        }
    }
    out
}

pub fn run(facts: &FactSet, options: &[Value]) -> Reply {
    let public = opt_bool(options, "post_to_channel");
    let (Some(control), Some(code)) = (opt_str(options, "control"), opt_str(options, "code"))
    else {
        return Reply::new("Give a control and a code, for example `/ncfact haas-ngc-mill G01`.");
    };
    if facts.by_control(control).next().is_none() {
        return Reply::new(format!(
            "No facts for the control `{control}`. Pick one from the list that appears while you type."
        ));
    }
    let names = spellings(code);
    let mut found = Vec::new();
    // `G1` and `G01` are one code, and a manual can use both, so a G or M code takes the facts of
    // every spelling. For other words (a parameter `P0011`) the first spelling with facts counts.
    let one_code = names[0].starts_with(['G', 'M']);
    for s in &names {
        found.extend(facts.by_subject(control, s));
        if !one_code && !found.is_empty() {
            break;
        }
    }
    if found.is_empty() {
        return Reply::new(format!(
            "No verified fact for `{}` on `{control}`. That is not a statement that the code does not exist.",
            code.trim()
        ))
        .visible(public);
    }
    let mut subjects: Vec<&str> = found.iter().map(|f| f.subject.as_str()).collect();
    subjects.dedup();
    let head = format!(
        "**{control} {}**: {} verified fact(s)\n",
        subjects.join(" / "),
        found.len()
    );
    let mut items = Vec::new();
    for f in found.iter().take(MAX_LISTED) {
        let q = if f.qualifier.is_empty() {
            String::new()
        } else {
            format!(" [{}]", f.qualifier)
        };
        let ed = f
            .edition
            .as_deref()
            .map_or(String::new(), |e| format!(", {e}"));
        items.push(format!(
            "- {}{q}: {} (source: {}{ed}, PDF page {})\n",
            f.predicate, f.object, f.source, f.pdf_page
        ));
    }
    Reply::new(list(&head, &items, found.len(), ADVICE)).visible(public)
}

#[cfg(test)]
mod tests {
    use super::spellings;

    #[test]
    fn spelling_variants() {
        assert_eq!(spellings("g1"), ["G1", "G01"]);
        assert_eq!(spellings("G01"), ["G01", "G1"]);
        assert_eq!(spellings("G43.1"), ["G43.1"]);
        assert_eq!(spellings("M30"), ["M30"]);
        assert_eq!(spellings("G00"), ["G00", "G0"]);
    }
}
