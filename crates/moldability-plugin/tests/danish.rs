//! The Danish catalogs of Moldability say what the English says (CamCraftLabs#1107): one word for one
//! thing, no word that names another thing, no genitive on a filled value, and meanings that a reading
//! corrected. tests/marks compares numbers and codes; it cannot see these faults.
//! Provenance: our own tests; the words are those of data/glossary and scripts/plugin-text/senses.

mod catalog_words;

/// An English term, and the starts of the Danish words that name it.
const TERMS: [(&str, &[&str]); 28] = [
    ("boss", &["knast"]),
    ("riser", &["efterføder"]),
    ("gusset", &["hjørneafstivning"]),
    ("rib", &["ribbe"]),
    ("undercut", &["modslip"]),
    ("lifter", &["skrå udstøder"]),
    ("side action", &["sidekerne"]),
    ("shut-off", &["lukkeflade"]),
    ("parting line", &["delelinje"]),
    ("parting plane", &["deleplan"]),
    ("weld line", &["sammenflydningslinje"]),
    ("sink mark", &["sugning"]),
    ("ingate", &["anskæring"]),
    ("cosmetic face", &["synlig"]),
    ("projected area", &["projicere"]),
    ("living hinge", &["filmhængs"]),
    ("texture", &["tekstur"]),
    ("crucible", &["digel", "digle"]),
    ("blind hole", &["bundhul"]),
    ("flow leader", &["flydeleder"]),
    ("ejector", &["udstøder"]),
    ("elongation at break", &["brudforlængelse"]),
    ("draft", &["slipvinkel", "slipvinkl"]),
    // A hollow of the part is a hulrum, the cavity of a mold a formhulrum.
    ("cavity", &["hulrum"]),
    ("core", &["kerne"]),
    ("flash", &["skæg"]),
    ("wall thickness", &["godstykkelse"]),
    ("master", &["mastermodel"]),
];

#[test]
fn one_thing_has_one_word() {
    catalog_words::one_word_for_one_thing("da", &TERMS);
}

/// Words that name another thing here.
const NEVER: [(&str, &str); 16] = [
    (
        "underskæring",
        "what keeps a part in the mold is a modslip: an underskæring is cut",
    ),
    ("skruebøsning", "a boss is a knast, as in Machinability"),
    ("vægtykkelse", "the word of molding is godstykkelse"),
    ("tjek", "a check is a kontrol, as in Machinability"),
    ("fryse", "metal and plastic freeze: størkne"),
    ("usikker", "it can mean uncertain: farlig"),
    ("skæreplatte", "an insert of a mold is a formindsats"),
    ("formindsket", "a scaled cavity is larger than the part"),
    ("krymp", "shrinkage is svind"),
    (
        "modstykke",
        "a mating part is a modpart, as in Machinability",
    ),
    ("synkemærke", "a sink mark is a sugning"),
    ("sikkert kan", "it also means probably can"),
    ("silikonet", "one gender: silikonen"),
    ("gummien", "one gender: gummiet"),
    ("meshen", "one gender: meshet"),
    ("gods tykkelse", "a compound is one word"),
];

#[test]
fn a_word_for_another_thing_is_not_used() {
    catalog_words::never_says("da", &NEVER);
}

/// `{material}s` is wrong for a name such as PS, and so is `{file}s`: a sentence goes round it.
#[test]
fn no_filled_value_has_a_genitive() {
    let mut wrong = Vec::new();
    for (id, _, text) in catalog_words::texts("da") {
        for (at, _) in text.match_indices("}s") {
            if !text[at + 2..].starts_with(char::is_alphanumeric) {
                wrong.push(format!("{id}: {text}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Texts whose meaning a reading corrected, with the words that carry the meaning.
const SAYS: [(&str, &str); 17] = [
    // Without danger, and not "probably".
    ("feed_check.lift.what", "kan løfte uden fare"),
    ("mold.rule.CAST-MELT.numbers", "løfte på forsvarlig vis"),
    // High points, and not the highest ones.
    ("cli.air.small", "højtliggende punkt"),
    // The limit is for small blind holes, and is not a small limit.
    ("core_pin.through.note", "grænsen for små bundhuller"),
    // The volume of the runner and the gate, and not of a riser.
    ("fit.feed", "indløbssystemets volumen"),
    // Each half needs the draft on a shorter wall, and does not let go of it.
    (
        "mold.rule.MOLD-DRAFT.suggestions.147030f4.fix",
        "slipvinkel på en kortere væg",
    ),
    // It does not shear, or it breaks: the "not" is for the first only.
    ("mold.rule.MOLD-GATE-TUNNEL.title", "eller som knækker"),
    // Therefore wrong, and not "so wrong".
    ("mold.rule.MOLD-SHRINK-ANISO.why", "er derfor forkert"),
    // A length of three times the change, and not "more than three times".
    (
        "mold.rule.MOLD-WALL-UNIFORM.suggestions.e6766941.fix",
        "en længde på tre gange",
    ),
    // One more piece, and not a good deal more.
    (
        "mold.rule.RESIN-SHELL.suggestions.ad564a9a.fix",
        "én del mere",
    ),
    // Only that high; it is not the only thing made.
    ("pour.basin.more", "kun 5 til 10 mm højere"),
    // The mold moves during the pour.
    ("pour.tilt.more", "vippes under støbningen"),
    // The rubber stretches to come off the core, and the core does not stretch it.
    ("rubber.no_options", "strækkes fri af kernen"),
    // It depends on the hardener, and does not come after it.
    (
        "mold.table.materials.rows.epoxacast655.values.pot_life.text",
        "afhængigt af hærderen",
    ),
    // Neither of the two: a second "no" after "not" would ask for the shut-off.
    (
        "mold.rule.MOLD-DRAFT-SHUTOFF.suggestions.0b16e721.fix",
        "hverken behøver trin eller lukkeflade",
    ),
    // As wide as a step, and not wider by a step.
    ("air.thin", "som et helt gittertrin bred"),
    // The check is not complete, and not absent.
    ("step.answer.open", "kontrol ufuldendt"),
];

#[test]
fn a_corrected_meaning_stays() {
    catalog_words::says("da", &SAYS);
}
