//! The Hindi catalog (locales/hi/; CamCraftLabs#1106): texts whose meaning the reads corrected, one
//! word for one thing, the danda at the end of a sentence, the digits, and the sides of the part in
//! their sentences. The checks that hold for every language are in tests/translations.rs. No native
//! speaker wrote or read this list. Provenance: our own tests, after the reads beside the English for
//! CamCraftLabs#1106.

mod data_ids;

use findings::Severity;
use machinability::groups::{self, Group};
use machinability::summary::summary;
use machinability::text::{CATALOGS, language, t, tf, with_language};

/// Every Hindi text with its id.
fn texts() -> Vec<(String, &'static str)> {
    let ids = data_ids::all().into_iter().map(|(id, _)| id);
    let own = |id: String| CATALOGS.own("hi", &id).map(|text| (id, text));
    ids.chain(CATALOGS.english.iter().map(|(id, _)| id.to_string()))
        .filter_map(own)
        .collect()
}

/// Each text says what the English says: (id, what it holds, what it does not hold).
#[test]
fn a_text_keeps_the_meaning_that_the_reads_corrected() {
    let rows = [
        // the edges of acrylic break off; a chip comes out of every cut
        (
            "machinability.materials.materials.acrylic.note",
            "टूटकर झड़ते",
            "चिप",
        ),
        // shorter is less deep; a small hole is one of a small diameter
        (
            "machinability.rule.MACH-HOLE-DEEP.suggestions.370941ed.fix",
            "कम गहरा",
            "छोटा",
        ),
        ("fix.action.shorten", "कम गहरा", "छोटा"),
        // neither of the two, not "not both"
        (
            "machinability.rule.MACH-HOLD.why",
            "इन दोनों में से कोई भी न हो",
            "दोनों न हों",
        ),
        // to break an edge is to take its sharpness off
        ("shop.ask.edges", "तीखापन हटाना", "तोड़"),
        (
            "machinability.rule.MACH-EDGE-ROUND.suggestions.dd8fdcc1.fix",
            "तीखापन हाथ से हटाएँ",
            "तोड़",
        ),
        // or else the drill cuts this part, not another one behind it
        ("worksheet.step.drill.wall", "वरना", "पीछे के पार्ट"),
        // the pin finds the place of the part, it does not hold the part
        (
            "machinability.rule.MACH-TRAVEL.suggestions.203c4de3.fix",
            "सही जगह दोबारा पाने",
            "पिन से पकड़ें",
        ),
        // the plug tap alone, not only for the plug tap
        ("room.pitches.none.limit", "अकेले सेकंड टैप", "केवल"),
        // probably too small, not perhaps
        ("way.bend.radius.thick", "बहुत संभावना है", "शायद"),
        // the middle of the length of the jaws, not between them
        ("hints.middle", "जॉ की लंबाई के बीचोंबीच", "जॉ के बीच"),
        // the faces span that height, they are not at it
        ("freeform.why", "की ऊँचाई में फैले", "की ऊँचाई पर"),
    ];
    let mut found = Vec::new();
    for (id, has, not) in rows {
        let text = CATALOGS.own("hi", id).unwrap_or_default();
        if !text.contains(has) || text.contains(not) {
            found.push(format!("{id}: {text}"));
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// One word and one spelling for one thing (scripts/plugin-text/words/hi.json): a part is a पार्ट, a jaw
/// a जॉ, coolant कूलेंट, flat समतल; and the digits are 0 to 9.
#[test]
fn one_thing_has_one_name() {
    let wrong = [
        "पुर्ज़",
        "पुर्ज",
        "जबड़",
        "शीतक",
        "सपाट",
        "सिर्फ",
        "ख़त्म",
        "सँकर",
        "मिश्रधातु",
    ];
    let mut found = Vec::new();
    for (id, text) in texts() {
        let hit = wrong.iter().find(|w| text.contains(**w));
        found.extend(hit.map(|w| format!("{id}: {w}: {text}")));
        if text.contains(|c: char| ('०'..='९').contains(&c)) {
            found.push(format!("{id}: a Devanagari digit: {text}"));
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// Where the English ends with a full stop, the Hindi ends with the danda, and a space comes before
/// the next sentence and none before the danda.
#[test]
fn a_sentence_ends_with_the_danda() {
    let mut found = Vec::new();
    for (id, english) in data_ids::all() {
        let text = CATALOGS.own("hi", &id).unwrap_or_default();
        if english.ends_with('.') && !english.ends_with("..") && !text.ends_with('।') {
            found.push(format!("{id}: {text}"));
        }
    }
    for (id, text) in texts() {
        let next = text.split('।').skip(1);
        let joined = next.filter(|s| s.starts_with(|c: char| c.is_alphanumeric()));
        if text.contains(" ।") || joined.count() > 0 {
            found.push(format!("{id}: {text}"));
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// The names of the drawn jaws stay English: a rating leaves out the bodies whose names start with
/// `Fixture: `, also those that were drawn in another language.
#[test]
fn the_names_of_the_drawn_jaws_stay_english() {
    for id in ["jaws.prefix", "jaws.fixed", "jaws.movable", "jaws.v"] {
        assert_eq!(CATALOGS.text("hi", id), CATALOGS.text("en", id), "{id}");
    }
}

/// A side of the part stands before "से" and "ऊपर", so it is "ऊपरी साइड" and not "ऊपर"; and no text
/// puts a second "साइड" beside the value.
#[test]
fn a_side_fits_in_its_sentence() {
    for id in [
        "side.top",
        "side.bottom",
        "side.left",
        "side.right",
        "side.front",
        "side.back",
    ] {
        let text = CATALOGS.own("hi", id).unwrap_or_default();
        assert!(text.ends_with(" साइड"), "{id}: {text}");
    }
    let twice: Vec<String> = texts()
        .into_iter()
        .filter(|(_, text)| text.contains("साइड {side}") || text.contains("{side} साइड"))
        .map(|(id, text)| format!("{id}: {text}"))
        .collect();
    assert!(twice.is_empty(), "{}", twice.join("\n"));
}

/// The tag with a region reads this catalog too.
#[test]
fn hi_in_reads_the_hindi_texts() {
    for tag in ["hi", "hi-IN"] {
        let got = with_language(tag, || (language(), t("side.top")));
        assert_eq!(got, ("hi", "ऊपरी साइड"), "{tag}");
    }
}

fn group(count: usize) -> Group {
    Group {
        id: 0,
        rule_id: "MACH-FINISH".into(),
        severity: Severity::Note,
        title: String::new(),
        measured: None,
        limit: None,
        why: String::new(),
        count,
        findings: Vec::new(),
    }
}

/// The first line of a rating, and the line of a part without problems.
#[test]
fn the_headline_is_a_sentence() {
    let of = |counts: &[usize]| {
        let all: Vec<Group> = counts.iter().map(|n| group(*n)).collect();
        with_language("hi", || groups::summary(&all))
    };
    assert_eq!(of(&[1]), "1 जगह में 1 समस्या");
    assert_eq!(of(&[1, 1, 3]), "5 जगह में 3 समस्याएँ");

    let sides = ["ऊपरी साइड".to_string(), "निचली साइड".to_string()];
    let clean = |n: usize| with_language("hi", || summary(0, "", &sides[..n], &[]));
    assert!(clean(1).contains("1 सेटअप (ऊपरी साइड)"));
    assert!(clean(2).contains("2 सेटअप (ऊपरी साइड, निचली साइड)"));
    for (id, n, end) in [
        ("sheet.what.one", 1, "1 बेंड है"),
        ("sheet.what.other", 21, "21 बेंड हैं"),
    ] {
        let text = with_language("hi", || tf(id, &[("t", &"2.00"), ("n", &n)]));
        assert!(text.ends_with(end), "{text}");
    }
}
