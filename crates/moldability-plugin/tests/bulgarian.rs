//! The Bulgarian catalogs of Moldability say what the English says (CamCraftLabs#1107): one word for one
//! thing, no word that names another thing, no Russian letter, and meanings that a reading corrected.
//! tests/marks compares numbers and codes; it cannot see these faults.
//! Provenance: our own tests; the words are those of data/glossary and scripts/plugin-text/senses.

mod catalog_words;

/// An English term, and the starts of the Bulgarian words that name it (the stem changes with the
/// article and the number).
const TERMS: [(&str, &[&str]); 28] = [
    ("boss", &["издатин"]),
    ("riser", &["мъртв"]),
    ("gusset", &["планк"]),
    ("rib", &["ребр"]),
    ("undercut", &["подсича"]),
    ("lifter", &["наклонен"]),
    ("side action", &["подвижн"]),
    ("shut-off", &["затваряне"]),
    ("parting line", &["делителн"]),
    ("parting plane", &["делителн"]),
    ("weld line", &["спояване"]),
    ("sink mark", &["хлътнатин"]),
    ("ingate", &["захранващ"]),
    ("cosmetic face", &["лицев"]),
    ("projected area", &["проекционн"]),
    ("living hinge", &["гъвкав"]),
    ("texture", &["текстур"]),
    ("crucible", &["тиг"]),
    ("blind hole", &["глух"]),
    ("flow leader", &["захранващ"]),
    ("ejector", &["изтласквач"]),
    ("elongation at break", &["удължение"]),
    ("draft", &["наклон"]),
    ("cavity", &["кухин"]),
    // To core out is to lighten with a hollow, and a core pin forms a hole.
    ("core", &["сърц", "олекот", "формуващ", "формуван"]),
    ("flash", &["мустак", "мустац"]),
    ("wall thickness", &["дебелина", "дебелини"]),
    ("master", &["мастер"]),
];

#[test]
fn one_thing_has_one_word() {
    catalog_words::one_word_for_one_thing("bg", &TERMS);
}

/// Words that name another thing here, and letters that Bulgarian does not have.
const NEVER: [(&str, &str); 18] = [
    ("режеща пластина", "an insert of a mold is a вложка"),
    ("заваръчен шев", "a weld line is a линия на спояване"),
    ("замръз", "metal and plastic freeze: застивам"),
    ("несигурн", "it can mean uncertain: опасно"),
    ("косметичн", "a cosmetic face is лицева"),
    ("регулира", "a gate is trimmed: изрязвам"),
    ("пресформ", "a mold is a форма"),
    ("доотвърд", "a Russian word: допълнително втвърдяване"),
    ("пробна отливка", "a trial shot is a пробно отливане"),
    ("номинална стена", "номинална дебелина на стената"),
    ("широчин", "one word for a width: ширина"),
    ("лееци", "the plural of леяк is леяци"),
    ("ы", "a Russian letter"),
    ("э", "a Russian letter"),
    ("ё", "a Russian letter"),
    ("і", "a Ukrainian letter"),
    ("ї", "a Ukrainian letter"),
    ("є", "a Ukrainian letter"),
];

#[test]
fn a_word_for_another_thing_is_not_used() {
    catalog_words::never_says("bg", &NEVER);
}

/// Texts whose meaning a reading corrected, with the words that carry the meaning.
const SAYS: [(&str, &str); 21] = [
    // At an angle of that size, and not below it.
    ("hint.weld.what", "под ъгъл {angle} deg"),
    // The factor of the size, and not "times larger".
    ("cli.finished.scale", "пъти размера на детайла"),
    // Without added pressure, and not outdoors.
    ("cli.bubbles.pressed", "При атмосферно налягане"),
    // The sprue, runners and gates, and not the feeding of a casting.
    ("fit.feed", "леяковата система"),
    // Up to that length, and not by it.
    ("hinge.land.fix", "до {min} mm или повече"),
    // The sprue is not at that centre, which is why the mold can open.
    ("make.cavities.off_centre", "а тук той не е там"),
    // The mold fills better, and not the coating.
    ("mold.rule.CAST-COAT.numbers", "формата се запълва по-добре"),
    // 1.3 mm is the depth of the fan at its land, and not the length of the land.
    (
        "mold.rule.MOLD-GATE-FAN.suggestions.aca30948.fix",
        "дебелината на ветрилото",
    ),
    // Square is not rounded, and not at a right angle.
    ("mold.rule.MOLD-GUSSET.why", "остър (незакръглен)"),
    // Beside the elongation, and not up to it.
    ("mold.rule.RESIN-STRETCH.numbers", "редом с удължението"),
    // The strain cannot be found, and is not zero.
    ("snap.no_strain", "не може да се изчисли"),
    // The per cent is the variation, and not the wall.
    ("wall_var.what", "разлика {percent} %"),
    // The cavity of the mold: a hollow of the part has inside faces.
    ("draft.cavity.what", "формовъчна кухина"),
    // A whole step wide, and not wider by a step.
    ("air.thin", "като широко цяла стъпка"),
    // The basin for a pour of more than that, and not above it.
    ("feed_check.basin.limit", "при наливане над {over} in3"),
    // Not blocked, and not clean.
    ("pour.trial.more", "не трябва да е запушен"),
    // The note covers the walls, and does not replace them.
    ("text.why", "обхваща страничните стени"),
    // A slide or a core, and not only the core.
    ("thread.no_make", "изисква плъзгач или такава сърцевина"),
    // The part was not checked, and not the plugin.
    ("error.direct.faces", "детайлът не е проверен"),
    // The screw cracks the boss, and not the dent.
    ("step.why.mold-boss", "издатината оставя"),
    // The need for a slide costs more; it is no dearer kind of slide.
    ("step.why.mold-side-action", "а това струва повече"),
];

#[test]
fn a_corrected_meaning_stays() {
    catalog_words::says("bg", &SAYS);
}
