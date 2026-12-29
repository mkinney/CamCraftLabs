//! The Norwegian Bokmål catalogs of Moldability say what the English says (CamCraftLabs#1107): one
//! word for one thing, no word that names another thing, no genitive on a filled value, and meanings
//! that a reading corrected. tests/marks compares numbers and codes; it cannot see these faults.
//! Provenance: our own tests; the words are those of data/glossary and scripts/plugin-text/senses.

mod catalog_words;

/// An English term, and the starts of the Norwegian words that name it.
const TERMS: [(&str, &[&str]); 25] = [
    ("boss", &["knast"]),
    ("riser", &["mater"]),
    ("gusset", &["hjørneavstivning"]),
    ("rib", &["ribbe"]),
    ("undercut", &["undersnitt"]),
    ("lifter", &["skrå utstøter", "skrå utstøtere"]),
    ("side action", &["sidekjerne"]),
    ("shut-off", &["tetningsflate"]),
    ("parting line", &["delelinje"]),
    ("parting plane", &["deleplan"]),
    ("weld line", &["sammenflytningslinje"]),
    ("sink mark", &["synkemerke"]),
    ("ingate", &["anskjæring"]),
    ("cosmetic face", &["synlig"]),
    ("projected area", &["projisert"]),
    ("living hinge", &["filmhengsel", "filmhengsl"]),
    ("texture", &["tekstur"]),
    ("crucible", &["digel", "digle"]),
    ("blind hole", &["blindhull"]),
    ("flow leader", &["flytleder"]),
    ("ejector", &["utstøter"]),
    ("elongation at break", &["bruddforlengelse"]),
    ("draft", &["slippvinkel", "slippvinkl"]),
    // A hollow of the part is a hulrom, the cavity of a mold a formhulrom.
    ("cavity", &["hulrom"]),
    ("core", &["kjerne"]),
];

#[test]
fn one_thing_has_one_word() {
    catalog_words::one_word_for_one_thing("no", &TERMS);
}

/// Words that name another thing here.
const NEVER: [(&str, &str); 14] = [
    ("skruefeste", "a boss is a knast, as in Machinability"),
    ("sjekk", "a check is a kontroll, as in Machinability"),
    ("fryse", "metal and plastic freeze: størkne"),
    (
        "vridning",
        "a part that warps slår seg: a vridning is a twist",
    ),
    ("usikker", "it can mean uncertain: farlig"),
    ("vendeskjær", "an insert of a mold is a forminnsats"),
    ("forminsket", "a scaled cavity is larger than the part"),
    (
        "motstykke",
        "a mating part is a motpart, as in Machinability",
    ),
    ("sammenleggbar", "a core that collapses is sammenklappbar"),
    ("kuleendefres", "a ball end mill is a kulefres"),
    ("delingsflate", "a parting face is a deleflate"),
    ("silikonet", "one gender: silikonen"),
    ("meshen", "one gender: meshet"),
    ("vegg tykkelse", "a compound is one word"),
];

#[test]
fn a_word_for_another_thing_is_not_used() {
    catalog_words::never_says("no", &NEVER);
}

/// `{material}s` is wrong for a name such as PS, and so is `{file}s`: a sentence goes round it.
#[test]
fn no_filled_value_has_a_genitive() {
    let mut wrong = Vec::new();
    for (id, _, text) in catalog_words::texts("no") {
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
    // Within its melting range, and not above a temperature.
    ("cast_note.melting", "smelter i området {value}"),
    // The shell comes off: "går av" also means that it breaks.
    ("cli.shell.free", "kan tas av"),
    // Along this way, and not after it.
    ("fit.flow.last", "regnet langs denne veien"),
    // The coating lets the air out; it does not hinder that.
    ("mold.rule.CAST-COAT.why", "isolerer, slipper ut luft og"),
    // The thickness of the section at its own place, and not at the feeder's.
    (
        "mold.rule.CAST-THIN-FEED.numbers",
        "den tykkelsen partiet har på sitt eget sted",
    ),
    ("mold.rule.CAST-DRY.numbers", "kjølevann må ikke"),
    // The rubber stretches to come off the core, and the core does not stretch it.
    ("rubber.no_options", "slik at den går av kjernen"),
    // A hole that is wider further down would be an undercut.
    (
        "mold.rule.MOLD-CORE-PIN.suggestions.0185b5c8.fix",
        "gjør det trappet",
    ),
    // Off the undercut, and not by it.
    ("mold.rule.MOLD-STRIP.why", "skyves løs fra"),
    // A share of the shrinkage, and not of the plastic.
    ("mold.rule.MOLD-SHRINK.numbers", "halvparten så mye som"),
    // The film bends, and not the two bodies.
    ("mold.rule.MOLD-HINGE.why", "og som bøyes mange ganger"),
    // The parting plane is between the halves, and not in the fixed one.
    ("page.mold", "i to: den faste formhalvdelen"),
    // Straight across, and not just above.
    ("mold.rule.RUBBER-KNIFE-EDGE.numbers", "rett på tvers"),
    // The metal is poured into the warm mold.
    (
        "mold.table.materials.rows.bronze.values.preheat_investment.text",
        "det støpes i den mens den er varm",
    ),
    // No round at all: that counts as less than the least.
    ("hinge.radius.none.what", "altså under {min} mm"),
    // For the hints only, and not for the check of the hinge.
    ("field.gate_at", "bare for tipsene"),
    // The machine is too large for the shot, and not too small.
    ("step.why.mold-shot-small", "for stor for så lite plast"),
];

#[test]
fn a_corrected_meaning_stays() {
    catalog_words::says("no", &SAYS);
}
