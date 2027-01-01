//! The translated catalogs of the plugin (locales/, CamCraftLabs#1106): each has every English
//! text with its numbers, units, placeholders and typed words, and fits where it is shown.
//! tests/text_de.rs holds German to more. Provenance: our own tests.

#[path = "../../findings/tests/translation_check/mod.rs"]
mod translation_check;

use machinability_plugin::failure::{Failure, plain};
use machinability_plugin::panel::{WIDTH, wrap};
use machinability_plugin::text::{CATALOGS, language, t, tf};
use plugin_panel::text::placeholders;
use std::path::Path;
use translation_check::{catalog_errors, file_errors};

#[test]
fn each_language_has_every_text_with_its_numbers_and_typed_words() {
    let found = catalog_errors(&CATALOGS, &[]);
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn the_plugin_and_its_findings_have_the_same_languages() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("locales");
    let (tags, found) = file_errors(&dir);
    assert!(found.is_empty(), "{}", found.join("\n"));
    let of_findings: Vec<&str> = machinability::text::CATALOGS
        .others
        .iter()
        .map(|(tag, _)| *tag)
        .collect();
    assert_eq!(
        tags.iter().map(String::as_str).collect::<Vec<_>>(),
        of_findings
    );
    assert_eq!(language(), "en");
    machinability::text::with_language("de", || {
        assert_eq!((language(), t("button.rate")), ("de", "Teil prüfen"));
    });
}

/// `text` with every placeholder replaced by a short value.
fn filled(text: &str) -> String {
    placeholders(text).iter().fold(text.to_string(), |t, name| {
        t.replace(&format!("{{{name}}}"), "x")
    })
}

/// The rows of the status that are in sight above a long table.
const IN_SIGHT: usize = 6;

/// The limits that tests/install_dialog.rs and tests/manifest.rs hold the English texts to.
#[test]
fn each_text_fits_where_it_is_shown() {
    let mut found = Vec::new();
    for (tag, entries) in CATALOGS.languages() {
        for (id, text) in entries {
            let (bytes, chars) = (text.len(), text.chars().count());
            let rows = |t: &str| wrap(&filled(t), WIDTH).len();
            let kind = id.split('.').next().unwrap_or_default();
            let last = id.rsplit('.').next().unwrap_or_default();
            let fits = match (kind, last) {
                ("entry", "title") => bytes <= 80,
                ("entry", "text") => bytes <= 160,
                ("ribbon", _) => !text.contains('-') && bytes <= 80,
                ("button", _) => chars <= WIDTH,
                ("plugin", "description") => chars <= 240,
                ("status", _) => rows(text) <= rows(CATALOGS.text("en", id)).max(IN_SIGHT),
                _ => true,
            };
            if !fits {
                found.push(format!(
                    "{tag}: {id}: {bytes} bytes, {chars} characters, {} rows: {text}",
                    rows(text)
                ));
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// A text that tells the user to press a button or run a command names it as it is shown. The
/// labels of `plugin.json` are the English ones: SolidCraft 0.75.0 refuses every call of a plugin
/// whose `ui-provider.describe` differs from them, so a button reads the same in every language
/// (CamCraftLabs#1514), and a translated text names it by that English label (CamCraftLabs#1533).
#[test]
fn a_text_names_a_button_by_its_label() {
    let is_label = |id: &str| {
        id.starts_with("button.")
            || id.starts_with("ribbon.")
            || (id.starts_with("entry.") && id.ends_with(".title"))
    };
    // One word (`Rate`, `Intent`) is mostly a word of the sentence.
    let mut labels: Vec<_> = CATALOGS
        .english
        .iter()
        .filter(|(id, en)| is_label(id) && (en.contains(' ') || *en == "Settings"))
        .collect();
    labels.sort_by_key(|(_, en)| std::cmp::Reverse(en.len()));
    for (tag, _) in CATALOGS.others {
        let mut seen = 0;
        // A `panel.tab.` id is a label of the panel itself, as a `button.` id is; its English is
        // what the tab shows, so it is not a text that names another button. `page.settings` is
        // the heading over the settings table of the saved report: it has the word of the button
        // Settings and names no button, so it is translated (tests/shown_labels.rs).
        for (id, en) in CATALOGS.english.iter().filter(|(id, _)| {
            !is_label(id) && !id.starts_with("panel.tab.") && *id != "page.settings"
        }) {
            let text = CATALOGS.text(tag, id).to_lowercase();
            let mut rest = en.to_string();
            for (_, name) in &labels {
                if rest.contains(name) {
                    rest = rest.replace(name, " ");
                    seen += 1;
                    assert!(
                        text.contains(&name.to_lowercase()),
                        "{tag}: {id} does not say {name}: {text}"
                    );
                }
            }
        }
        assert!(seen > 20, "{tag}: only {seen} names");
    }
}

/// A text that sends the person to a tab names it as the tab does: the tabs of `plugin.json` are
/// the English labels too (CamCraftLabs#1533).
#[test]
fn a_tab_is_named_as_its_label() {
    let tabs = [
        ("tab Fix", "panel.tab.fix"),
        ("tab All", "panel.tab.all"),
        ("tab Make it", "panel.tab.make_it"),
        ("tab Log", "panel.tab.log"),
    ];
    let mut wrong = Vec::new();
    for (tag, _) in CATALOGS.others {
        for (id, english) in CATALOGS.english {
            for (name, label) in tabs {
                let label = CATALOGS.text("en", label);
                if english.contains(name) && !CATALOGS.text(tag, id).contains(label) {
                    wrong.push(format!("{tag}: {id} does not name the tab {label}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// An action has one name: that of its button here and that of the same action in the findings,
/// and so has the count of places (review of CamCraftLabs#1135).
#[test]
fn an_action_and_a_count_of_places_have_one_name() {
    let findings = &machinability::text::CATALOGS;
    let mut pairs: Vec<(&str, &str)> = vec![
        ("problems.place.one", "row.places.one"),
        ("problems.place.other", "row.places.other"),
    ];
    for (id, en) in findings.english {
        // The relief to one side has no entry of its own (CamCraftLabs#1642).
        if id.starts_with("fix.action.") && *id != "fix.action.relieve_side" {
            let title = |(own, text): &&(&str, &str)| own.ends_with(".title") && text == en;
            let own = CATALOGS.english.iter().find(title);
            pairs.push((id, own.unwrap_or_else(|| panic!("no entry for {id}")).0));
        }
    }
    assert_eq!(pairs.len(), 10);
    let mut found = Vec::new();
    for (tag, _) in CATALOGS.others {
        for (theirs, own) in &pairs {
            let (a, b) = (findings.text(tag, theirs), CATALOGS.text(tag, own));
            if a != b {
                found.push(format!("{tag}: {theirs} `{a}`, {own} `{b}`"));
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// The problem of a failed run ends with the full stop of its language, and with one only.
#[test]
fn a_failed_run_ends_with_the_full_stop_of_its_language() {
    let problem = |tag: &str, f: &dyn Fn() -> Failure| {
        machinability::text::with_language(tag, || plain(&f()).problem)
    };
    let memory = || {
        Failure::Unsupported(tf(
            "error.memory",
            &[("need", &700), ("free", &400), ("limit", &512)],
        ))
    };
    for (tag, stop, sentence) in [
        ("zh-CN", "。", "完成。"),
        ("ja", "。", "完成。"),
        ("hi", "।", "पूरा हुआ।"),
    ] {
        let ended = || Failure::Unsupported(sentence.into());
        for text in [
            problem(tag, &|| Failure::Cancelled),
            problem(tag, &memory),
            problem(tag, &ended),
        ] {
            assert!(text.ends_with(stop), "{text}");
            assert!(!text.ends_with(&stop.repeat(2)), "{text}");
        }
    }
    for tag in ["en", "de", "ro"] {
        assert!(problem(tag, &memory).ends_with('.'), "{tag}");
    }
}

/// The dialog's field titles fit the panel's width (CamCraftLabs#1512): SolidCraft gives no
/// published width to a dialog's label column, so the plugin holds its titles to the width one
/// panel row has, in every language.
#[test]
fn the_field_titles_fit_the_panel_width() {
    let ids = [
        "field.requirement",
        "field.intent.finish",
        "field.intent.hardened",
        "field.intent.square_fit",
        "field.intent.tool",
    ];
    let mut found = Vec::new();
    let wide = |tag: String, id: &str, text: &str, found: &mut Vec<String>| {
        let cols = plugin_panel::width::of(text);
        if cols > WIDTH {
            found.push(format!("{tag} {id}: {cols} columns: {text}"));
        }
    };
    for id in ids {
        wide("en".to_string(), id, t(id), &mut found);
    }
    for (tag, entries) in CATALOGS.languages() {
        for id in ids {
            match entries.iter().find(|(k, _)| *k == id) {
                Some((_, text)) => wide(tag.to_string(), id, text, &mut found),
                None => found.push(format!("{tag} {id}: no text")),
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}
