//! The Hindi catalogs of Moldability say what the English says (CamCraftLabs#1107): one word for one
//! thing, no word that names another thing, one spelling, and meanings that a reading corrected.
//! tests/marks compares numbers and codes; it cannot see these faults.
//! Provenance: our own tests; the words are those of data/glossary and scripts/plugin-text/senses.

mod catalog_words;

/// An English term, and the Hindi words that name it (the end changes with the number).
const TERMS: [(&str, &[&str]); 37] = [
    ("boss", &["बॉस"]),
    ("riser", &["राइज़र"]),
    ("gusset", &["गसेट"]),
    ("rib", &["रिब"]),
    ("undercut", &["अंडरकट"]),
    ("lifter", &["लिफ्टर"]),
    ("side action", &["साइड एक्शन"]),
    ("shut-off", &["शट-ऑफ"]),
    ("parting line", &["पार्टिंग लाइन"]),
    ("parting plane", &["पार्टिंग प्लेन"]),
    ("weld line", &["वेल्ड लाइन"]),
    ("sink mark", &["सिंक मार्क"]),
    ("ingate", &["इनगेट"]),
    ("runner", &["रनर"]),
    ("sprue", &["स्प्रू"]),
    ("cosmetic face", &["दिखने वाल"]),
    ("projected area", &["प्रक्षेपित"]),
    ("living hinge", &["लिविंग हिंज"]),
    ("texture", &["टेक्सचर"]),
    ("crucible", &["क्रूसिबल"]),
    ("blind hole", &["ब्लाइंड होल"]),
    ("flow leader", &["फ्लो लीडर"]),
    ("ejector", &["इजेक्टर"]),
    ("elongation at break", &["टूटने तक खिंचाव"]),
    ("draft", &["ड्राफ्ट"]),
    // A hollow of the part is no cavity of the mold, and to core out is to make a hollow.
    ("cavity", &["कैविटी", "खोखल"]),
    ("core", &["कोर", "खोखल"]),
    ("flash", &["फ्लैश"]),
    ("wall thickness", &["मोटाई"]),
    ("master", &["मास्टर"]),
    ("vent", &["वेंट"]),
    ("strain", &["विकृति"]),
    ("stress", &["तनाव"]),
    ("shrinkage", &["सिकुड़न"]),
    ("short shot", &["शॉर्ट शॉट"]),
    ("clamp force", &["क्लैम्पिंग बल"]),
    ("unfilled", &["बिना फिलर"]),
];

#[test]
fn one_thing_has_one_word() {
    catalog_words::one_word_for_one_thing("hi", &TERMS);
}

/// Words that name another thing here, second spellings, and the digits that a control does not read.
const NEVER: [(&str, &str); 41] = [
    ("साँचा", "a mold is a मोल्ड"),
    ("साँचे", "a mold is a मोल्ड"),
    ("चेहर", "a face of a part is a फ़ेस"),
    (
        "मसौदा",
        "the draft of a wall is ड्राफ्ट, not a sketch of a text",
    ),
    ("वेल्डिंग", "a weld line is a वेल्ड लाइन: nobody welds"),
    ("सिलिकन", "silicon: the mold is made of सिलिकॉन"),
    ("शोर", "it is also a noise: Shore"),
    ("सेवा तापमान", "one word: उपयोग तापमान"),
    ("सपाट", "one word for flat: समतल"),
    ("एल्यूमीनियम", "one spelling: एल्युमिनियम"),
    ("रेजिन", "one spelling: रेज़िन"),
    ("राइजर", "one spelling: राइज़र"),
    ("नोजल", "one spelling: नोज़ल"),
    ("जांच", "one spelling: जाँच"),
    ("ऊंचा", "one spelling: ऊँचाई"),
    ("०", "a Devanagari digit"),
    ("१", "a Devanagari digit"),
    ("२", "a Devanagari digit"),
    ("३", "a Devanagari digit"),
    ("४", "a Devanagari digit"),
    ("५", "a Devanagari digit"),
    ("६", "a Devanagari digit"),
    ("७", "a Devanagari digit"),
    ("८", "a Devanagari digit"),
    ("९", "a Devanagari digit"),
    // The words of Machinability (scripts/plugin-text/words/hi.json).
    ("सँकर", "narrow is संकरा"),
    ("एलॉय", "an alloy is अलॉय"),
    ("मिश्रधातु", "an alloy is अलॉय"),
    ("निर्यात", "to export is एक्सपोर्ट करना"),
    ("पृष्ठ", "a page of a source is a पेज"),
    ("पन्न", "a page of a source is a पेज"),
    ("अधिक से अधिक", "at most is अधिकतम"),
    ("शीतक", "a coolant is a कूलेंट"),
    ("गरम", "one spelling: गर्म"),
    ("आखिर", "one spelling: आख़िर"),
    ("जिंक", "one spelling: ज़िंक"),
    ("धूसर", "grey is ग्रे"),
    ("सुधारें", "to fix is ठीक करना; सुधार is the fix"),
    ("भराव वाल", "filled is फिलर वाला; भराव fills the mold"),
    ("लच सक", "can flex is लचक सकना"),
    ("सतह का मेश", "a surface mesh is a सतह मेश"),
];

#[test]
fn a_word_for_another_thing_is_not_used() {
    catalog_words::never_says("hi", &NEVER);
}

/// The dot under a letter is a sign of its own (Unicode NFC): the one-sign letters look the same, and a
/// search for a word would miss them.
#[test]
fn a_letter_with_a_dot_is_written_one_way() {
    let one_sign = |c: char| ('\u{958}'..='\u{95f}').contains(&c);
    let wrong: Vec<String> = catalog_words::texts("hi")
        .into_iter()
        .filter(|(_, _, text)| text.contains(one_sign))
        .map(|(id, _, text)| format!("{id}: {text}"))
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Texts whose meaning a reading corrected, with the words that carry the meaning.
const SAYS: [(&str, &str); 42] = [
    // The heel block leans more than the pin, and not less.
    (
        "mold.rule.MOLD-SIDE-ACTION.numbers",
        "का कोण पिन के कोण से 2-3 deg अधिक",
    ),
    (
        "mold.rule.MOLD-SIDE-ACTION.suggestions.6add73c7.fix",
        "पिन के कोण से 2 deg अधिक",
    ),
    // Less deep, and not smaller: a smaller hole is worse.
    (
        "mold.rule.MOLD-CORE-PIN.suggestions.0185b5c8.fix",
        "छेद की गहराई घटाएँ",
    ),
    (
        "mold.rule.RUBBER-HOLE.suggestions.624d24fb.fix",
        "छेद की गहराई घटाएँ",
    ),
    // Less high, and not smaller.
    ("rib_tip.tall.why", "दो नीची रिब"),
    (
        "mold.rule.MOLD-DRAFT.suggestions.147030f4.fix",
        "कम गहरी दीवार",
    ),
    // The wall between two holes has the name that Machinability gives it.
    ("hole_edge.pair.what", "पतली विभाजक दीवार"),
    ("cli.check.usage", "छेद के बगल की पतली विभाजक दीवार"),
    // The line of a letter, and not the stroke of the opening mold.
    ("text.fine", "रेखा की चौड़ाई"),
    ("text.limit", "रेखा की चौड़ाई"),
    ("text.narrow", "रेखा की चौड़ाई"),
    ("text.raised.measure", "रेखा की चौड़ाई"),
    ("text.sunk.measure", "रेखा की चौड़ाई"),
    ("text.raised.what", "रेखाएँ"),
    // The section of a web page, and not a part of it.
    ("data.web", "अनुभाग"),
    ("rules.page.source", "अनुभाग"),
    ("rules.tip.page", "अनुभाग"),
    // The limit is on the number, in both directions: above 0, and no more than 100.
    ("rubber.hardness.invalid", "0 से अधिक और अधिकतम 100"),
    // The gate moves; it is not taken away.
    ("mold.rule.MOLD-WELD.numbers", "गेट को दूसरी जगह लगाएँ"),
    // The opposite wall must be free to move, and not absent.
    ("mold.rule.MOLD-STRIP.numbers", "हिल पाना ज़रूरी है"),
    // Part and runner must stay there: a condition, and no advice.
    (
        "mold.rule.MOLD-GATE-TUNNEL.numbers",
        "चल अर्ध मोल्ड में ही रहना ज़रूरी है",
    ),
    ("make.gate.tunnel", "चल अर्ध मोल्ड पर ही रहना ज़रूरी है"),
    // The depth of the vent, and not of the plastic.
    (
        "mold.rule.MOLD-VENT.numbers",
        "एसीटल के लिए कैविटी पर वेंट की गहराई",
    ),
    // The runner gets longer, and not wider.
    (
        "mold.rule.MOLD-COLD-SLUG.suggestions.01045a0e.fix",
        "और लंबा करके",
    ),
    // Short gates, and not small ones.
    ("mold.rule.CAST-GATING.numbers", "उनकी लंबाई"),
    // A limit, and not "cheaper than 3 deg".
    ("cli.check.usage", "3 deg से कम होने पर महँगा"),
    (
        "mold.rule.MOLD-DRAFT-SHUTOFF.numbers",
        "3 deg से कम हो तो महँगा",
    ),
    ("mold.rule.MOLD-SNAP-ROOT.numbers", "2/3 से अधिक हो तो महँगा"),
    // From each other, and not from a wall.
    (
        "mold.rule.MOLD-BOSS-GAP.suggestions.76238e4b.fix",
        "एक-दूसरे से",
    ),
    // From a low height, and not from below.
    ("pour.stream.line", "कम ऊँचाई से"),
    ("pour.tilt.line", "कम ऊँचाई से"),
    // Last, and a must.
    ("pour.feeder.more", "सबसे बाद में जमना ज़रूरी है"),
    // Open, and not clean.
    ("pour.trial.more", "पूरा खुला होना ही चाहिए"),
    // The pattern leaves the sand, and the mold stays whole.
    (
        "mold.rule.CAST-DRAFT-SAND.why",
        "मोल्ड को तोड़े बिना पैटर्न का रेत से निकलना",
    ),
    // The metal must reach the vent.
    ("air.limit", "ज़रूरी है"),
    // A range in which it melts, and no temperature above which it does.
    ("cast_note.melting", "पिघलने की तापमान सीमा"),
    // The temperature of the melt, and not the melting point.
    ("epoxy.melt.measure", "पिघले प्लास्टिक का तापमान"),
    // The screw presses its thread, and does not cut it.
    ("thread.internal.fix", "चूड़ी दबाकर बनाने वाला"),
    // The mold is for a part of that material, and is not made of it.
    ("page.mold", "मटीरियल {material} के पार्ट के लिए"),
    // At least one of the three, and not each of them.
    ("settings.direction.zero", "कम से कम एक शून्य न हो"),
    // The suggested gate is for the hints only.
    ("field.gate_at", "केवल सुझावों के लिए"),
    // A void, and not a drilled hole.
    ("step.why.mold-thick", "रिक्ति"),
];

#[test]
fn a_corrected_meaning_stays() {
    catalog_words::says("hi", &SAYS);
}

/// A sentence ends with the stop of its language, and with one only, also where the program adds the
/// end or cuts a text after its first sentence. Japanese and Chinese write no space after it.
#[test]
fn a_sentence_ends_with_one_stop_of_its_language() {
    use moldability_plugin::{failure, report::sentence, steps::whys};
    for (lang, open, closed, next) in [
        ("hi", "पूरा हुआ", "पूरा हुआ।", " दूसरा वाक्य।"),
        ("ja", "完了しました", "完了しました。", "次の文です。"),
        ("zh-CN", "已完成", "已完成。", "第二句。"),
    ] {
        machinability::text::with_language(lang, || {
            let failed =
                |why: &str| failure::plain(&failure::Failure::Unsupported(why.into())).problem;
            for text in [open, closed] {
                assert_eq!(sentence(text), closed, "{lang}");
                assert_eq!(failed(text), closed, "{lang}");
            }
            let why = format!("{closed}{next}");
            assert_eq!(whys::short("", &why, false), closed, "{lang}");
            assert_eq!(whys::short("", closed, false), closed, "{lang}");
        });
    }
}
