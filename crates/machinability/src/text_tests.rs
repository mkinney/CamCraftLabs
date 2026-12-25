//! Unit tests of text.rs: the text that a count shows in a language with more forms than two
//! (CamCraftLabs#1106). Provenance: our own tests.

use super::{CATALOGS, COUNTED, faces, faces_near, one_or, with_language};

/// The text that a count shows, not only its form (review of CamCraftLabs#1181).
#[test]
fn a_russian_count_shows_the_text_of_its_form() {
    let of = |n: usize| {
        with_language("ru", || {
            tr!(one_or(n, "report.faces.one", "report.faces.other"), n = n)
        })
    };
    for (n, word) in [
        (1, "грань"),
        (2, "грани"),
        (5, "граней"),
        (11, "граней"),
        (21, "грань"),
        (22, "грани"),
        (101, "грань"),
        (111, "граней"),
    ] {
        assert_eq!(of(n), format!("{n} {word}"));
    }
    for (language, n, id) in [
        ("en", 21, "report.faces.other"),
        ("de", 1, "report.faces.one"),
        ("fr", 0, "report.faces.one"),
        ("ro", 21, "report.faces.other"),
    ] {
        let got = with_language(language, || {
            one_or(n, "report.faces.one", "report.faces.other")
        });
        assert_eq!(got, id, "{language} {n}");
    }
}

/// A list of 21 faces is plural, though the number 21 takes the form of one.
#[test]
fn a_russian_list_of_faces_is_plural() {
    let ids: Vec<String> = (1..=21).map(|n| n.to_string()).collect();
    with_language("ru", || {
        assert_eq!(faces(&ids[..1]), "грань 1");
        assert_eq!(faces(&ids[..2]), "грани 1, 2");
        assert!(faces(&ids).starts_with("грани 1, 2, "), "{}", faces(&ids));
        assert_eq!(faces_near("3, 4", "(0)"), "грани 3, 4 возле (0)");
    });
}

/// Every English pair that counts has its few and many ids in the table: a counting text
/// that is not here would show one form for every number in a language that needs the forms
/// (CamCraftLabs#1106).
#[test]
fn every_counted_pair_is_in_the_forms_table() {
    for (id, _) in CATALOGS.english {
        let Some(base) = id.strip_suffix(".one") else {
            continue;
        };
        let other = format!("{base}.other");
        let paired = CATALOGS
            .english
            .iter()
            .any(|(key, _)| *key == other.as_str());
        if !paired {
            continue;
        }
        assert!(
            COUNTED
                .iter()
                .any(|row| *row.0 == **id && row.3 == other.as_str()),
            "`{id}` counts but is not in COUNTED"
        );
    }
}
