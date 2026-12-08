//! The citation a finding prints (CamCraftLabs#2, owner scope 2026-12-06):
//! `<document> <edition> p.<printed_page or page>`. The edition is left out when
//! the rule names none; the printed page when the rule knows none.

use nc_lint::{Finding, RuleSet, lint};

const PROGRAM: &str = "G1 X1 Y1\n";

fn findings_with(source: &str) -> Vec<Finding> {
    let text = format!(
        "control = \"demo\"\ntitle = \"Demo\"\n\n\
         [[rule]]\nid = \"DEMO-01\"\nkind = \"max_per_block\"\nletter = \"G\"\nmax = 0\n\
         fact = \"Demo fact.\"\nsource = {source}\n"
    );
    let set = RuleSet::from_toml(&text).unwrap_or_else(|e| panic!("{e}"));
    lint(PROGRAM, &set)
}

#[test]
fn citation_is_document_edition_and_printed_page() {
    let f = findings_with(
        r#"{ doc = "Demo manual 96-1234", edition = "Rev C", page = 12, printed_page = 14 }"#,
    );
    assert_eq!(f.len(), 1, "the seeded rule must fire");
    assert_eq!(f[0].source, "Demo manual 96-1234 Rev C p.14");
    // The doc and the PDF page stay as they are; only the printed form changes.
    assert_eq!(f[0].doc, "Demo manual 96-1234");
    assert_eq!(f[0].page, 12);
}

#[test]
fn citation_drops_unknown_edition_and_falls_back_to_page() {
    let f = findings_with(r#"{ doc = "Demo manual 96-1234", page = 12 }"#);
    assert_eq!(f[0].source, "Demo manual 96-1234 p.12");
    let f = findings_with(r#"{ doc = "Demo manual 96-1234", edition = "Rev C", page = 12 }"#);
    assert_eq!(f[0].source, "Demo manual 96-1234 Rev C p.12");
}
