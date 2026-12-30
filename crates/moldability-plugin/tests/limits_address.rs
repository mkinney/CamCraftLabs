//! Where a text says what is not checked, it names an address that a user can open and copy, in
//! every language (CamCraftLabs#1505). Provenance: our own tests.

const DOCS: &str = "https://github.com/mkinney/CamCraftLabs/blob/main/docs/";

#[test]
fn what_is_not_checked_has_an_address_in_every_language() {
    let limits = "machinability.md#limits";
    let texts = [
        (
            &machinability_plugin::text::CATALOGS,
            "list.not_checked",
            limits,
        ),
        (&machinability::text::CATALOGS, "page.notes", limits),
        (&machinability::text::CATALOGS, "report.notes", limits),
        (
            &mold::catalog::CATALOGS,
            "page.notes",
            "mold.md#limits-of-the-geometry",
        ),
    ];
    for (catalogs, id, page) in texts {
        let tags = std::iter::once("en").chain(catalogs.others.iter().map(|(tag, _)| *tag));
        for tag in tags {
            let text = catalogs.text(tag, id);
            let word = text.split_whitespace().find_map(|w| w.split_once(DOCS));
            // Nothing stands directly behind the address: a full stop would be copied with it.
            assert_eq!(word.map(|(_, rest)| rest), Some(page), "{tag} {id}: {text}");
            assert_eq!(text.matches("docs/").count(), 1, "{tag} {id}: {text}");
        }
    }
}

#[test]
fn no_field_of_a_dialog_shows_a_backtick_or_a_rule_code() {
    for catalogs in [
        &machinability_plugin::text::CATALOGS,
        &moldability_plugin::text::CATALOGS,
    ] {
        for &(id, _) in catalogs
            .english
            .iter()
            .filter(|(id, _)| id.starts_with("field."))
        {
            for tag in std::iter::once("en").chain(catalogs.others.iter().map(|(tag, _)| *tag)) {
                let text = catalogs.text(tag, id);
                assert!(!text.contains('`'), "{tag} {id}: {text}");
                assert!(!text.contains("MACH-"), "{tag} {id}: {text}");
                assert!(!text.contains("MOLD-"), "{tag} {id}: {text}");
            }
        }
    }
}
