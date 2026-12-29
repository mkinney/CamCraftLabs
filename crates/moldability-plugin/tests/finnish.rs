//! The Finnish catalogs of Moldability say what the English says (CamCraftLabs#1107): one word for one
//! thing, no word that names another thing, no case ending on a filled value or a unit, the partitive
//! after a number, and meanings that a reading corrected. tests/marks compares numbers and codes; it
//! cannot see these faults.
//! Provenance: our own tests; the words are those of data/glossary and scripts/plugin-text/senses.

mod catalog_words;

/// An English term, and the starts of the Finnish words that name it (the stem changes in the cases).
const TERMS: [(&str, &[&str]); 26] = [
    ("boss", &["korok", "korotta"]),
    ("riser", &["syöttökup", "syöttökuv"]),
    ("gusset", &["tukikolmio"]),
    ("rib", &["ripa", "ripo", "riva", "rivo"]),
    ("undercut", &["vastahelli"]),
    ("lifter", &["ulostyön"]),
    ("side action", &["sivukeern"]),
    ("shut-off", &["sulkupin"]),
    ("parting line", &["jakolinj"]),
    ("parting plane", &["jakotaso"]),
    ("weld line", &["yhtymäsauma"]),
    ("sink mark", &["imujäl"]),
    ("ingate", &["valuport"]),
    ("cosmetic face", &["näkyv"]),
    ("projected area", &["projektiopinta-ala"]),
    ("living hinge", &["kalvosaran"]),
    ("texture", &["pintakuvio", "kuvioi"]),
    ("crucible", &["upok"]),
    ("blind hole", &["pohjarei"]),
    ("flow leader", &["virtausohjai", "virtausohjaim"]),
    ("ejector", &["ulostyön"]),
    ("elongation at break", &["murtoveny"]),
    ("draft", &["päästö"]),
    // A hollow of the part is an ontelo, the cavity of a mold a muottipesä.
    ("cavity", &["muottipes", "ontelo", "pesä"]),
    ("core", &["keern"]),
    ("flash", &["purse"]),
];

#[test]
fn one_thing_has_one_word() {
    catalog_words::one_word_for_one_thing("fi", &TERMS);
}

/// Words that name another thing here.
const NEVER: [(&str, &str); 10] = [
    ("teräpala", "an insert of a mold is a muotti-insertti"),
    ("hitsi", "a weld line is a yhtymäsauma"),
    ("jäyste", "flash is purse: a jäyste is a burr from cutting"),
    ("jääty", "metal and plastic freeze: jähmettyä"),
    ("koneenosa", "a part is an osa, as in Machinability"),
    (
        "hilaverkko",
        "a mesh is a kolmioverkko, as in Machinability",
    ),
    ("ruiskupuristus", "injection molding is ruiskuvalu"),
    ("pienennetty", "a scaled cavity is larger than the part"),
    ("muotin puolisko", "a compound is one word"),
    ("seinämän paksuus", "a compound is one word"),
];

#[test]
fn a_word_for_another_thing_is_not_used() {
    catalog_words::never_says("fi", &NEVER);
}

/// A filled value is a word in the nominative, and its ending would follow its vowels: no ending
/// stands at one, with or without a colon, and none at a unit.
#[test]
fn no_filled_value_and_no_unit_has_an_ending() {
    let mut wrong = Vec::new();
    for (id, en, text) in catalog_words::texts("fi") {
        for (at, _) in text.match_indices('}') {
            let after = text[at + 1..].trim_start_matches(':');
            let ending: String = after.chars().take_while(|c| c.is_lowercase()).collect();
            if !ending.is_empty() && !en.contains(&format!("}}{ending}")) {
                wrong.push(format!("{id}: {ending}: {text}"));
            }
        }
        for unit in ["mm:", "deg:", "MPa:", "%:", "bar:"] {
            for (at, _) in text.match_indices(unit) {
                if text[at + unit.len()..].starts_with(char::is_alphabetic) {
                    wrong.push(format!("{id}: {unit}: {text}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// After any number but 1 the noun is in the partitive singular: 1 seinämä, 3 seinämää.
const COUNTS: [(&str, &str); 8] = [
    ("step.place.flat.one", "{n} tasopinta"),
    ("step.place.flat.other", "{n} tasopintaa"),
    ("step.places.one", "{n} kohta"),
    ("step.places.other", "{n} kohtaa"),
    ("step.place.inside.one", "{n} sisäseinämä"),
    ("step.place.inside.other", "{n} sisäseinämää"),
    ("summary.findings.one", "{n} havainto"),
    ("summary.findings.other", "{n} havaintoa"),
];

#[test]
fn a_count_takes_the_partitive() {
    catalog_words::says("fi", &COUNTS);
}

/// Texts whose meaning a reading corrected, with the words that carry the meaning.
const SAYS: [(&str, &str); 14] = [
    // The fan gate is widest at its land, at the part, and not at its narrowest place.
    (
        "mold.rule.MOLD-GATE-FAN.numbers",
        "sen osan puoleisessa päässä",
    ),
    ("make.piece.fan.land", "tasaleveä"),
    // The mold fills better, and not the coating.
    ("mold.rule.CAST-COAT.numbers", "muotti täyttyy paremmin"),
    // The metal is poured into the warm mold; the mold itself is not cast.
    (
        "mold.table.materials.rows.bronze.values.preheat_investment.text",
        "lämpimään muottiin",
    ),
    // The wall ends at 0.6 x the other wall, and is not made thinner by that.
    (
        "mold.rule.CAST-JUNCTION.suggestions.653506a4.fix",
        "niin, että sen paksuus on",
    ),
    // The command lays out no mold for such a thread; it is no plan for later.
    ("thread.no_make", "ei suunnitella"),
    // The side is that high, and does not start at that height.
    ("layout_cast.low_side", "ulottuu vain"),
    // Seen in a video, and no guess.
    ("cast_junction.lug", "eivät juuri auttaneet"),
    // One time of assembling, and not one assembled unit.
    ("mold.rule.MOLD-SNAP.numbers", "kokoonpanokert"),
    // Fewer ribs, and not only wider apart.
    ("rib.spacing.cost", "ripoja on vähemmän"),
    // The machines that mold, and not those that make molds.
    ("data.machines", "ruiskuvalukone"),
    // The insert is held in place while the part is molded.
    ("mold.rule.ROTO-BOSS.suggestions.409c9774.fix", "kiinnitä"),
    // Hardly any material, and not immaterial.
    (
        "mold.rule.RUBBER-KNIFE-EDGE.why",
        "ei ole juuri lainkaan ainetta",
    ),
    // Larger than the part, and not only scaled.
    ("make.script.part", "suurenne"),
];

#[test]
fn a_corrected_meaning_stays() {
    catalog_words::says("fi", &SAYS);
}
