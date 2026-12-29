//! A translated text of the plugin holds each label of the panel as often as its English does
//! (CamCraftLabs#1533): no button by a name that the panel does not show, and no ordinary word
//! turned into a label. Provenance: our own tests.

#[path = "../../findings/tests/shown_labels/mod.rs"]
mod shown_labels;

use machinability_plugin::text::CATALOGS;
use shown_labels::{catalog_errors, count, errors, hungarian_articles, labels};

#[test]
fn a_text_has_each_label_as_often_as_its_english() {
    let english = CATALOGS.english.iter();
    let english = english
        .map(|(id, en)| (id.to_string(), en.to_string()))
        .collect();
    let wrong = catalog_errors(&CATALOGS, &english, &labels(CATALOGS.english), &[]);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_hungarian_article_fits_the_label_after_it() {
    let wrong = hungarian_articles(&CATALOGS, &labels(CATALOGS.english));
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The check itself, on two texts that had an ordinary word replaced by the label Fix.
#[test]
fn an_ordinary_word_that_became_a_label_is_found() {
    let labels = labels(CATALOGS.english);
    let en = CATALOGS.text("en", "entry.step-other.text");
    for (wrong, right) in [
        (
            "패널 전용: Fix 탭에서 다른 Fix 방법이 있으면 보여 줍니다.",
            "패널 전용: Fix 탭에서 다른 수정 방법이 있으면 보여 줍니다.",
        ),
        (
            "仅面板：在“Fix”标签页显示此步骤的另一种Fix方法（如果有）。",
            "仅面板：在“Fix”标签页显示此步骤的另一种修正方法（如果有）。",
        ),
    ] {
        assert_eq!(errors(en, wrong, &labels), ["Fix 2 times, 1 in English"]);
        assert!(errors(en, right, &labels).is_empty(), "{right}");
    }
    assert_eq!(count("Rates and Corrected, Fixing", "Rate"), 0);
}
