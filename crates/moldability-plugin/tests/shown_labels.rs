//! A translated text that Moldability shows holds each label of the panel as often as its English
//! does (CamCraftLabs#1533): the plugin's own texts, and those of the mold crate, whose refusals
//! name the button Make mold. Provenance: our own tests.

mod all_texts;
#[path = "../../findings/tests/shown_labels/mod.rs"]
mod shown_labels;

use moldability_plugin::text::CATALOGS;
use shown_labels::{catalog_errors, count, errors, hungarian_articles, labels};

/// Words of a language that are spelled as a label: French "Pour" (for) begins a sentence, and
/// Italian has "All'aria aperta" (in open air).
const NATIVE: [(&str, &str); 2] = [("fr", "Pour"), ("it", "All")];

#[test]
fn a_text_has_each_label_as_often_as_its_english() {
    let labels = labels(CATALOGS.english);
    let mut wrong = Vec::new();
    for (name, english) in all_texts::all() {
        let catalogs = match name {
            "mold" => &mold::catalog::CATALOGS,
            _ => &CATALOGS,
        };
        wrong.extend(catalog_errors(catalogs, &english, &labels, &NATIVE));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_hungarian_article_fits_the_label_after_it() {
    let labels = labels(CATALOGS.english);
    let mut wrong = hungarian_articles(&CATALOGS, &labels);
    wrong.extend(hungarian_articles(&mold::catalog::CATALOGS, &labels));
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The check itself, on texts that had an ordinary word replaced by a label, and on one that
/// still names a button by its translated name.
#[test]
fn a_label_too_many_or_too_few_is_found() {
    let labels = labels(CATALOGS.english);
    let of = |id, text: &str| errors(CATALOGS.text("en", id), text, &labels);
    for (id, text, found) in [
        (
            "step.open.mold",
            "Mold不合适。请打开“Mold”标签页，重新生成。",
            "Mold 2 times, 1 in English",
        ),
        (
            "entry.show-all.text",
            "パネル専用：「All」タブの詳細に、Allの指摘事項とヒントを一覧表示します。",
            "All 2 times, 1 in English",
        ),
        (
            "entry.step-other.text",
            "패널 전용: Fix 탭의 단계를 Fix하는 다른 방법이 있으면 그 방법을 표시합니다.",
            "Fix 2 times, 1 in English",
        ),
        (
            "failure.cancelled.todo",
            "Drücken Sie Teil prüfen.",
            "Check part 0 times, 1 in English",
        ),
    ] {
        assert_eq!(of(id, text), [found], "{id}");
    }
    let good = "El molde no cabía. Abra la pestaña Mold y créelo de nuevo.";
    assert!(of("step.open.mold", good).is_empty());
    assert_eq!(count("Molde, Moldability", "Mold"), 0);
}
