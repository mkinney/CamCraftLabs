//! Tests of the values in a right-to-left text (CamCraftLabs#1106). Provenance: our own tests.

use super::*;
use serde_json::json;

/// `text` with `⟦` and `⟧` round each run.
fn seen(text: &str) -> String {
    mark(text, "⟦", "⟧", str::to_string)
}

#[test]
fn a_language_has_its_direction() {
    for rtl in ["ar", "he", "fa", "ar-EG", "he_IL"] {
        assert!(is_rtl(rtl), "{rtl}");
        assert_eq!(dir_attribute(rtl), " dir=\"rtl\"");
    }
    for ltr in ["en", "de", "zh-cn", "hi", "", "arn"] {
        assert!(!is_rtl(ltr), "{ltr}");
        assert_eq!(dir_attribute(ltr), "");
    }
}

#[test]
fn a_value_keeps_its_sign_its_range_and_its_unit() {
    for (text, want) in [
        ("العمق -0.375 هنا", "العمق ⟦-0.375⟧ هنا"),
        ("العرض 0.5 mm.", "العرض ⟦0.5 mm⟧."),
        ("من 1-5 قطع", "من ⟦1-5⟧ قطع"),
        ("الزاوية -90..90", "الزاوية ⟦-90..90⟧"),
        ("الزاوية 0..90", "الزاوية ⟦0..90⟧"),
        ("זווית 0..90, 5", "זווית ⟦0..90⟧, 5"),
        ("من 0.5..1.5 mm", "من ⟦0.5..1.5 mm⟧"),
        ("نسبة 50 %، ثم", "نسبة ⟦50 %⟧، ثم"),
        ("القياس 6 x 2 mm", "القياس ⟦6 x 2 mm⟧"),
        ("الحد ≤ 3 mm", "الحد ⟦≤ 3 mm⟧"),
        ("قطر 1/4\" فقط", "قطر ⟦1/4\"⟧ فقط"),
        ("עומק -0.375 כאן", "עומק ⟦-0.375⟧ כאן"),
        ("العرض = 3 mm", "العرض = ⟦3 mm⟧"),
        ("عميق - 3 mm", "عميق - ⟦3 mm⟧"),
    ] {
        assert_eq!(seen(text), want);
    }
}

/// CamCraftLabs#1106: a dash that touches a word of the language joins it and is no minus.
#[test]
fn a_dash_that_joins_a_word_to_a_value_is_no_sign() {
    for (text, want) in [
        ("עומק של כ-3 mm בלבד", "עומק של כ-⟦3 mm⟧ בלבד"),
        ("ب-3 mm", "ب-⟦3 mm⟧"),
        ("ב–3 mm", "ב–⟦3 mm⟧"),
        ("ב-MACH-DEEP", "ב-⟦MACH-DEEP⟧"),
        ("1-5-محاور", "⟦1-5⟧-محاور"),
        ("3-محاور", "3-محاور"),
        ("כ-3 בלבד", "כ-3 בלבד"),
        ("רב-צירי", "רב-צירי"),
        // Still a sign: after a space, a second dash, a comma or a maqaf, and the minus sign itself.
        ("ב -3 mm", "ב ⟦-3 mm⟧"),
        ("ב--3 mm", "ב-⟦-3 mm⟧"),
        ("هنا،-3 mm", "هنا،⟦-3 mm⟧"),
        ("ב־-3 mm", "ב־⟦-3 mm⟧"),
        ("ב−3 mm", "ב⟦−3 mm⟧"),
    ] {
        assert_eq!(seen(text), want);
        assert_eq!(isolate(&isolate(text)), isolate(text));
    }
}

/// CamCraftLabs#1106: the quote after a name that ends in a digit is no inch mark.
#[test]
fn a_quote_that_closes_a_name_is_no_inch_mark() {
    for (text, want) in [
        ("מאפיין \"קדח 3\" צר", "מאפיין \"קדח 3\" צר"),
        ("מאפיין \"קדח D3-2\" צר", "מאפיין \"קדח ⟦D3-2⟧\" צר"),
        ("مادة \"6061\" هنا", "مادة \"6061\" هنا"),
        ("مادة \"6061-T6\" هنا", "مادة \"⟦6061-T6⟧\" هنا"),
        ("חומר \"6061\" D6 צר", "חומר \"6061\" ⟦D6⟧ צר"),
        // Still an inch mark: in the quotes, after a closed name, and after a word with a quote in it.
        ("قطر \"1/4\"\" هنا", "قطر \"⟦1/4\"⟧\" هنا"),
        ("حفرة \"A 6061\" قطر 1/4\"", "حفرة \"⟦A 6061⟧\" قطر ⟦1/4\"⟧"),
        (
            "עומק 3 מ\"מ, קוטר 1/4\" כאן",
            "עומק 3 מ\"מ, קוטר ⟦1/4\"⟧ כאן",
        ),
        // A name with a joined prefix, and a fraction sign, begin no name that takes the inch mark.
        ("ה\"קדח\" קוטר 1/4\" כאן", "ה\"קדח\" קוטר ⟦1/4\"⟧ כאן"),
        ("الـ\"ثقب\" قطره 1/4\" هنا", "الـ\"ثقب\" قطره ⟦1/4\"⟧ هنا"),
        ("קוטר ½\" ואז 3/8\" כאן", "קוטר ⟦½\"⟧ ואז ⟦3/8\"⟧ כאן"),
    ] {
        assert_eq!(seen(text), want);
        assert_eq!(isolate(&isolate(text)), isolate(text));
    }
}

#[test]
fn a_plain_number_and_a_text_without_values_do_not_change() {
    for text in [
        "3 أوجه",
        "نحو 1,000.5 مرة",
        "لا توجد مشاكل",
        "العربية",
        "",
        " ",
        "12",
        "3.5",
    ] {
        assert_eq!(seen(text), text);
        assert_eq!(isolate(text), text);
    }
}

#[test]
fn a_bracket_and_a_stop_of_the_sentence_stay_outside() {
    assert_eq!(seen("الجيب (الحد 3 mm) ضيق"), "الجيب (الحد ⟦3 mm⟧) ضيق");
    assert_eq!(seen("الجيب (3 mm) ضيق"), "الجيب ⟦(3 mm)⟧ ضيق");
    assert_eq!(
        seen("العمق 3 mm. MACH-DEEP: انظر"),
        "العمق ⟦3 mm⟧. ⟦MACH-DEEP⟧: انظر"
    );
    assert_eq!(seen("النقطة (1, -2, 3) هنا"), "النقطة ⟦(1, -2, 3)⟧ هنا");
}

#[test]
fn a_list_of_values_follows_the_sentence_and_a_point_does_not() {
    assert_eq!(seen("الأوجه F1, F2, F3"), "الأوجه ⟦F1⟧, ⟦F2⟧, ⟦F3⟧");
    assert_eq!(seen("القيم 0.250, 0.170"), "القيم 0.250, 0.170");
    assert_eq!(seen("القيم 0.5 mm, 2 mm"), "القيم ⟦0.5 mm⟧, ⟦2 mm⟧");
    assert_eq!(seen("النقطة -0.5, 0.16"), "النقطة ⟦-0.5, 0.16⟧");
    assert_eq!(seen("الاتجاه 1, 0, 0"), "الاتجاه ⟦1, 0, 0⟧");
    assert_eq!(
        seen("المصدر Bralla, Handbook, p. 4.71, Table 4.6.3"),
        "المصدر ⟦Bralla, Handbook, p. 4.71, Table 4.6.3⟧"
    );
}

#[test]
fn a_text_with_no_letter_of_the_language_is_one_run() {
    assert_eq!(seen("3.0 mm"), "⟦3.0 mm⟧");
    assert_eq!(seen("-12"), "⟦-12⟧");
    assert_eq!(seen(": R2 mm "), ": ⟦R2 mm⟧ ");
    assert_eq!(seen("Bralla, p. 4. See it."), "⟦Bralla, p. 4. See it.⟧");
    assert_eq!(seen("("), "(");
}

#[test]
fn a_second_pass_changes_nothing() {
    for text in ["العمق -0.375 mm (الحد 3 mm)", "الأوجه F1, F2", "3.0 mm"] {
        let once = isolate(text);
        assert_ne!(once, text);
        assert_eq!(isolate(&once), once);
    }
}

#[test]
fn an_answer_changes_only_in_its_translated_texts() {
    let before = json!({
        "file": "قطعة -3 mm.step", "step": "/* قطعة -3 mm */", "rule_id": "MACH-DEEP",
        "measured": "3.0 mm", "score": -3.5,
        "cards": [{ "closeup": "<svg><text>عمق -3 mm</text></svg>", "title": "عمق -3 mm" }],
    });
    let mut arabic = before.clone();
    answer(&mut arabic, "ar");
    let mut want = before.clone();
    want["cards"][0]["title"] = json!("عمق \u{2066}-3 mm\u{2069}");
    assert_eq!(arabic, want);
    let mut german = before.clone();
    answer(&mut german, "de");
    assert_eq!(german, before);
}

#[test]
fn a_page_marks_its_texts_and_nothing_else() {
    let html = "<!DOCTYPE html>\n<html lang=\"ar\" dir=\"rtl\"><title>قطعة -3 mm</title>\
<style>li{margin:0 -3px}</style><p title=\"-3 mm\">عمق &lt; -3 mm &amp; عرض</p>\
<svg viewBox=\"0 0 1 1\"><text>عمق -3 mm</text></svg><td>-12</td><p>5&nbsp;mm</p></html>\n";
    let want = html
        .replace(
            "&lt; -3 mm &amp;",
            "<bdi dir=\"ltr\">&lt; -3 mm</bdi> &amp;",
        )
        .replace("<td>-12</td>", "<td><bdi dir=\"ltr\">-12</bdi></td>");
    assert_eq!(page(html.into(), "ar"), want);
    assert_eq!(page(html.into(), "de"), html);
    // The tests of our pages see a text that got no marks.
    assert_eq!(unmarked(html), ["5&nbsp;mm"]);
    assert_eq!(unmarked("<p>R&D</p> &#x27;"), ["R&D", " &#x27;"]);
    assert!(unmarked("<title>&nbsp;</title>&lt;&gt;&quot;&#39;&amp;").is_empty());
}
