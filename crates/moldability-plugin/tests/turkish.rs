//! The Turkish catalogs of Moldability say what the English says (CamCraftLabs#1107): one word for one
//! thing, no word that names another thing, no suffix at a filled value, no number right before "yüz",
//! the two letters i, and meanings that a reading corrected. tests/marks compares numbers and codes;
//! it cannot see these faults.
//! Provenance: our own tests; the words are those of data/glossary and scripts/plugin-text/senses.

mod catalog_words;

use findings::letters::lower;
use machinability::text::with_language;
use moldability_plugin::failure::{Failure, plain};

/// An English term, and the starts of the Turkish words that name it.
const TERMS: [(&str, &[&str]); 25] = [
    ("boss", &["çıkıntı"]),
    ("riser", &["besleyici"]),
    ("gusset", &["köşe takviye"]),
    ("rib", &["nervür"]),
    ("undercut", &["ters açı"]),
    ("lifter", &["eğik itici"]),
    ("side action", &["yan maça"]),
    ("shut-off", &["kapama yüzey"]),
    ("parting line", &["ayırma çizgi"]),
    ("parting plane", &["ayırma düzlem"]),
    ("weld line", &["birleşme iz"]),
    ("sink mark", &["çöküntü"]),
    ("ingate", &["yolluk meme"]),
    ("cosmetic face", &["görünür yüz"]),
    ("projected area", &["izdüşüm"]),
    ("living hinge", &["film menteşe"]),
    ("texture", &["doku"]),
    ("crucible", &["pota"]),
    ("blind hole", &["kör delik", "kör deli"]),
    ("flow leader", &["akış yönlendirici"]),
    ("ejector", &["itici"]),
    ("elongation at break", &["kopma uzama"]),
    ("draft", &["çıkma açı"]),
    // A hollow of the part is a boşluk, the cavity of a mold a kalıp boşluğu.
    ("cavity", &["boşlu"]),
    ("core", &["maça"]),
];

#[test]
fn one_thing_has_one_word() {
    catalog_words::one_word_for_one_thing("tr", &TERMS);
}

/// Words that name another thing here.
const NEVER: [(&str, &str); 10] = [
    ("radyüs", "a radius is a yarıçap, as in Machinability"),
    ("cidar", "a wall is a duvar, as in Machinability"),
    ("ezik", "a blow makes one; a dent is a sığ çukur"),
    ("yüzey frezeleme", "a face is a surface: yüz"),
    ("güvenlik mesafesi", "clearance is a boşluk payı"),
    ("finiş paso", "a finish is the surface: yüzey kalitesi"),
    ("kesici uç", "an insert of a mold is a kalıp lokması"),
    ("donar", "metal freezes: katılaşır"),
    ("köşebent", "a gusset is no angle iron: köşe takviyesi"),
    (
        "çekme payı kadar küçült",
        "a scaled cavity is larger than the part",
    ),
];

#[test]
fn a_word_for_another_thing_is_not_used() {
    catalog_words::never_says("tr", &NEVER);
}

/// A suffix takes its vowel from the word before it, and a filled value is not known: none stands at
/// one, with or without an apostrophe.
#[test]
fn no_suffix_stands_at_a_filled_value() {
    let mut wrong = Vec::new();
    for (id, en, text) in catalog_words::texts("tr") {
        for (at, _) in text.match_indices('}') {
            let after = text[at + 1..].trim_start_matches(['\'', '’', '-']);
            let joined: String = after.chars().take_while(|c| c.is_lowercase()).collect();
            // `{n}x` is in the English too.
            if !joined.is_empty() && !en.contains(&format!("}}{joined}")) {
                wrong.push(format!("{id}: {text}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// `yüz` is a face and also the number one hundred, so "3 yüz" is three hundred: a count has "adet"
/// between, and the number of a face stands before "numaralı".
#[test]
fn no_number_stands_before_a_face() {
    let number = |word: &str| {
        let value = word.starts_with('{') || word.starts_with(|c: char| c.is_ascii_digit());
        value && word.ends_with(|c: char| c.is_ascii_digit() || c == '}')
    };
    let face = |word: &str| {
        let word = lower("tr", word);
        word.starts_with("yüz")
            && !["yüzey", "yüzde", "yüzen", "yüzer"]
                .iter()
                .any(|other| word.starts_with(other))
    };
    let mut wrong = Vec::new();
    for (id, _, text) in catalog_words::texts("tr") {
        let words: Vec<&str> = text.split_whitespace().collect();
        for pair in words.windows(2) {
            if number(pair[0]) && face(pair[1]) {
                wrong.push(format!("{id}: {} {}: {text}", pair[0], pair[1]));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A sentence of the panel that starts with a small `i` gets the capital with its dot.
#[test]
fn a_failure_starts_with_a_dotted_capital() {
    let reason = "içeri aktarılamadı".to_string();
    let of = |language| {
        let failure = Failure::InvalidInput {
            field: "params".into(),
            reason: reason.clone(),
        };
        with_language(language, || plain(&failure).problem)
    };
    assert_eq!(of("tr"), "İçeri aktarılamadı.");
    assert!(of("en").starts_with("Iç"), "{}", of("en"));
}

/// Texts whose meaning a reading corrected, with the words that carry the meaning.
const SAYS: [(&str, &str); 14] = [
    // A larger angle than the pin's: "daha dik" is steeper, and also more upright.
    (
        "mold.rule.MOLD-SIDE-ACTION.suggestions.6add73c7.fix",
        "açısı pimin açısından 2 deg daha büyük",
    ),
    // To 90 degrees or more, and not by 90 degrees.
    (
        "mold.rule.ROTO-ANGLE.suggestions.0bb1ecb3.fix",
        "90 dereceye veya daha fazlasına",
    ),
    // To four walls, and not by four walls.
    (
        "mold.rule.ROTO-PASSAGE.suggestions.1f5dfa47.fix",
        "en az 4 et kalınlığına",
    ),
    // Across the corner, and not along it.
    ("corner.outside.what", "köşenin kesit kalınlığı"),
    // The thickness of the wall that it stands on, and not above the thickness.
    ("snap_root.thick.what", "bağlandığı duvarın et kalınlığı"),
    // Larger by the shrinkage.
    ("cast_note.shrink", "oranında büyütülmüş"),
    // Magnesium itself is refused, and not only copper alloys with it.
    (
        "mold.table.processes.rows.gravity-plaster.values.refused.text",
        "magnezyum için ve",
    ),
    // A screw that forms the thread, and does not cut it.
    ("thread.internal.fix", "ovalayarak diş açan"),
    // Not all three are zero: one or two of them may be.
    ("settings.direction.zero", "en az biri sıfırdan farklı"),
    // In the order in which they come off, and not while they do.
    ("cli.shell.usage", "çıkış sırasına göre verin"),
    // A limit forbids: "yok" says that there is none.
    ("hinge.weld.limit", "olmamalıdır"),
    (
        "mold.rule.CAST-CORED-HOLE.numbers",
        "altında maçayla delik açılmaz",
    ),
    // The root of a rib: a taban is the floor.
    ("rib_tip.tall.what", "dip kalınlığı"),
    // The glasses are worn too, and are not only what the shield goes over.
    ("pour.safe.wear.line", "koruyucu gözlük ve onun üzerine"),
];

#[test]
fn a_corrected_meaning_stays() {
    catalog_words::says("tr", &SAYS);
}

/// `1 yer`, `2 yer`: the noun after a count is singular.
const COUNTS: [(&str, &str); 6] = [
    ("summary.findings.one", "{n} bulgu:"),
    ("summary.findings.other", "{n} bulgu:"),
    ("step.places.one", "{n} yer"),
    ("step.places.other", "{n} yer"),
    ("step.stay.one", "{n} yer"),
    ("step.stay.other", "{n} yer"),
];

#[test]
fn a_noun_after_a_count_is_singular() {
    catalog_words::says("tr", &COUNTS);
}
