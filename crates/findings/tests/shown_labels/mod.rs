//! Counts the labels of a panel in a translated text and in its English (CamCraftLabs#1533), shared
//! by the tests of the two panel plugins (`#[path]`, as translation_check). A panel shows its
//! labels in English in every language, so a text holds each label as often as its English names
//! it: one too few names a button that the panel does not show, one too many is an ordinary word
//! ("the mold did not fit", "every finding") that was taken for a label.
//! Provenance: our own tests.

use findings::catalog::Catalogs;
use findings::plural;
use std::collections::BTreeMap;

/// The heading over the settings table of the saved report. Its English is the word of the button
/// Settings, and it names no button: a page has nothing to press, so it is translated.
pub const HEADING: &str = "page.settings";

/// True for the id of a button, a ribbon group, a menu row or a tab: a label, not a text that
/// names one.
pub fn is_label(id: &str) -> bool {
    id.starts_with("button.")
        || id.starts_with("ribbon.")
        || id.starts_with("panel.tab.")
        || (id.starts_with("entry.") && id.ends_with(".title"))
}

/// The labels that the panel with these English texts shows, each once.
pub fn labels(english: &[(&'static str, &'static str)]) -> Vec<&'static str> {
    let own = english.iter().filter(|(id, _)| is_label(id));
    let mut out: Vec<&str> = own.map(|(_, en)| *en).collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// How often `text` has `label` as whole Latin words: "Molde" and "Moldability" have no "Mold",
/// and a Chinese, Japanese or Korean sign may stand next to a label.
pub fn count(text: &str, label: &str) -> usize {
    let latin = |c: char| c.is_alphanumeric() && c < '\u{250}';
    let alone =
        |at: usize| !text[..at].ends_with(latin) && !text[at + label.len()..].starts_with(latin);
    let found = text.match_indices(label);
    found.filter(|(at, _)| alone(*at)).count()
}

/// The labels that `text` holds more often than its English `en`, and those of more than one word
/// (and Settings) that it holds less often. A label of one word can be a word of the English
/// sentence too ("Next: open the tab Mold"), so one too few of these is no fault here.
pub fn errors(en: &str, text: &str, labels: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for label in labels {
        let (want, have) = (count(en, label), count(text, label));
        let name = label.contains(' ') || *label == "Settings";
        if have > want || (name && have < want) {
            out.push(format!("{label} {have} times, {want} in English"));
        }
    }
    out
}

/// [`errors`] of every text of `catalogs`, whose English is `english`. `native` lists the words of
/// a language that are spelled as a label, as (language, word).
pub fn catalog_errors(
    catalogs: &Catalogs,
    english: &BTreeMap<String, String>,
    labels: &[&str],
    native: &[(&str, &str)],
) -> Vec<String> {
    let mut out = Vec::new();
    for (tag, entries) in catalogs.languages() {
        let mut own = labels.to_vec();
        own.retain(|label| !native.contains(&(tag, *label)));
        for (id, text) in entries.iter().filter(|(id, _)| !is_label(id)) {
            let other = plural::form_base(tag, id).map(|base| format!("{base}.other"));
            let en = english.get(*id).or_else(|| english.get(&other?));
            let Some(en) = en else {
                out.push(format!("{tag}: {id} has no English"));
                continue;
            };
            if *id == HEADING {
                if text == en {
                    out.push(format!(
                        "{tag}: {id} is a heading, and it is not translated"
                    ));
                }
                continue;
            }
            let wrong = errors(en, text, &own);
            out.extend(wrong.iter().map(|e| format!("{tag}: {id}: {e}: {text}")));
        }
    }
    out
}

/// The Hungarian texts with the article `az` before a label that starts with a consonant: `az`
/// stands only before a vowel ("az All fül", but "a Check part gomb").
pub fn hungarian_articles(catalogs: &Catalogs, labels: &[&str]) -> Vec<String> {
    let vowel = |label: &str| label.starts_with(['A', 'E', 'I', 'O', 'U']);
    let mut out = Vec::new();
    for (id, text) in catalogs
        .languages()
        .filter(|(tag, _)| *tag == "hu")
        .flat_map(|(_, entries)| entries)
    {
        for label in labels.iter().filter(|label| !vowel(label)) {
            if count(
                &text.to_lowercase(),
                &format!("az {}", label.to_lowercase()),
            ) > 0
            {
                out.push(format!("hu: {id}: `az` before {label}: {text}"));
            }
        }
    }
    out
}
