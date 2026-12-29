//! The Ukrainian catalogs of Moldability say what the English says (CamCraftLabs#1107): one word for one
//! thing, no word that names another thing, no Russian letter, no preposition that asks a filled value
//! for a case, the count forms, and meanings that a reading corrected. tests/marks compares numbers and
//! codes; it cannot see these faults.
//! Provenance: our own tests; the words are those of data/glossary and scripts/plugin-text/senses.

mod catalog_words;

/// An English term, and the starts of the Ukrainian words that name it (the stem changes in the cases).
const TERMS: [(&str, &[&str]); 24] = [
    ("boss", &["бобиш"]),
    ("riser", &["надлив"]),
    ("gusset", &["косин"]),
    ("rib", &["ребр", "ребер"]),
    ("undercut", &["піднутр"]),
    ("lifter", &["похил"]),
    ("side action", &["бічн"]),
    ("shut-off", &["змикання"]),
    ("parting line", &["рознімання"]),
    ("parting plane", &["рознімання"]),
    ("weld line", &["спаю"]),
    ("sink mark", &["утяжин"]),
    ("ingate", &["живильник"]),
    ("cosmetic face", &["лицьов"]),
    ("projected area", &["проєкції"]),
    ("living hinge", &["шарнір"]),
    ("texture", &["текстур"]),
    ("crucible", &["тигел", "тигл"]),
    ("blind hole", &["глух"]),
    ("flow leader", &["живильн"]),
    ("ejector", &["виштовхувач"]),
    ("elongation at break", &["видовження"]),
    ("draft", &["ухил"]),
    ("flash", &["обло"]),
];

#[test]
fn one_thing_has_one_word() {
    catalog_words::one_word_for_one_thing("uk", &TERMS);
}

/// Words that name another thing here, Russian letters, and one spelling for one word.
const NEVER: [(&str, &str); 17] = [
    ("різальна пластина", "an insert of a mold is a вставка"),
    ("зварний шов", "a weld line is a лінія спаю"),
    ("задир", "flash is облой: a задирок is a burr from cutting"),
    ("замерз", "metal and plastic freeze: тверднути"),
    ("проектн", "the spelling of 2019 is проєкт"),
    ("проект", "the spelling of 2019 is проєкт"),
    ("косметичн", "a cosmetic face is a лицьова грань"),
    ("пласк", "flat is плоский"),
    ("випукл", "raised is опуклий"),
    ("сценар", "a script is a скрипт"),
    ("пустот", "a void is a порожнина в матеріалі"),
    ("за замовчуванням", "by default is типово"),
    ("папк", "a folder is a тека"),
    ("ы", "a Russian letter"),
    ("э", "a Russian letter"),
    ("ъ", "a Russian letter"),
    ("ё", "a Russian letter"),
];

#[test]
fn a_word_for_another_thing_is_not_used() {
    catalog_words::never_says("uk", &NEVER);
}

/// A name that is filled in is a word in the nominative: no preposition that asks for another case
/// stands right before it.
#[test]
fn no_filled_name_needs_a_case() {
    const NAMES: [&str; 6] = [
        "{material}",
        "{metal}",
        "{machine}",
        "{epoxy}",
        "{silicone}",
        "{side}",
    ];
    const BEFORE: [&str; 12] = [
        "з", "із", "зі", "для", "у", "в", "на", "до", "від", "по", "під", "за",
    ];
    let mut wrong = Vec::new();
    for (id, _, text) in catalog_words::texts("uk") {
        let words: Vec<&str> = text.split_whitespace().collect();
        for pair in words.windows(2) {
            let before = pair[0].trim_start_matches('(').to_lowercase();
            if BEFORE.contains(&before.as_str()) && NAMES.iter().any(|n| pair[1].starts_with(n)) {
                wrong.push(format!("{id}: {} {}: {text}", pair[0], pair[1]));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// 1 стінка, 2 стінки, 5 стінок; `other` is the text of `many`.
const COUNTS: [(&str, &str); 9] = [
    ("step.place.inside.one", "{n} внутрішня стінка"),
    ("step.place.inside.few", "{n} внутрішні стінки"),
    ("step.place.inside.many", "{n} внутрішніх стінок"),
    ("step.places.one", "{n} місце"),
    ("step.places.few", "{n} місця"),
    ("step.places.many", "{n} місць"),
    ("summary.findings.one", "{n} зауваження"),
    ("summary.findings.few", "{n} зауваження"),
    ("summary.findings.many", "{n} зауважень"),
];

#[test]
fn a_count_takes_its_form() {
    catalog_words::says("uk", &COUNTS);
    let texts = catalog_words::texts("uk");
    let of = |id: &str| texts.iter().find(|t| t.0 == id).map(|t| t.2.as_str());
    let mut pairs = 0;
    for (id, _, many) in &texts {
        if let Some(base) = id.strip_suffix(".many")
            && let Some(other) = of(&format!("{base}.other"))
        {
            pairs += 1;
            assert_eq!(other, many, "{base}: other is the text of many");
        }
    }
    assert!(pairs >= 15, "{pairs} pairs");
}

/// Texts whose meaning a reading corrected, with the words that carry the meaning.
const SAYS: [(&str, &str); 14] = [
    // The lowest point is at that height; the plane is not raised by it.
    ("check.parting.raised", "що лежить на {from} mm"),
    // A scale of the size, found from the volumes; no ratio of volumes, and not always larger.
    (
        "cli.finished.scale",
        "масштаб майстер-моделі відносно деталі",
    ),
    ("finished.scale.what", "масштаб майстер-моделі"),
    // No round was found at all.
    ("hinge.radius.none.what", "заокруглення не знайдено"),
    // The program does not design it; it is no plan for later.
    ("make.no_slide", "програма не проєктує"),
    // The mold fills better, and not the coating.
    ("mold.rule.CAST-COAT.numbers", "форма заповнюється краще"),
    // The bosses end that far apart, and are not moved by that distance.
    (
        "mold.rule.MOLD-BOSS-GAP.suggestions.76238e4b.fix",
        "відстань між ними була щонайменше",
    ),
    // 1.3 mm is the depth of the fan gate, and not its length.
    (
        "mold.rule.MOLD-GATE-FAN.suggestions.aca30948.fix",
        "глибину",
    ),
    // The radius of the seat, and not a cut that deep.
    (
        "mold.rule.MOLD-SPRUE.suggestions.1d4486c3.fix",
        "з радіусом, що дорівнює",
    ),
    // The offset is for a dowel too.
    (
        "mold.rule.MOLD-ALIGN.suggestions.3aceedc3.fix",
        "один із цих елементів",
    ),
    // The master is larger than the part.
    ("mold.rule.RESIN-SCALE.why", "більшою за деталь"),
    // Modelling clay, and not the ceramic.
    ("silicone.inhibit.what", "пластилін"),
    // Until then, and not besides that.
    ("panel.first", "Доти"),
    // A later step, and not only the next one.
    ("step.first", "один із наступних кроків"),
];

#[test]
fn a_corrected_meaning_stays() {
    catalog_words::says("uk", &SAYS);
}
