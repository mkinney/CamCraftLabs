//! Numbers in a text (CamCraftLabs#1106): a catalog has two forms of a text that counts, `x.one`
//! and `x.other`, and some languages need more than "one is 1".
//!
//! French takes the first form for 0 too. Romanian says `19 găuri` but `20 de găuri`: its texts
//! always hold the `de`, and [`counted`] drops it for a number that takes none. Russian says
//! `1 гильза`, `2 гильзы` and `5 гильз`: [`form`] tells which of the four ids `x.one`, `x.few`,
//! `x.many` and `x.other` a count takes, and only a language of [`has_forms`] keeps the `few`
//! and `many` texts in its catalog. Czech says `1 díra`, `2 díry` and `5 děr`, and `21 děr` too;
//! Polish says `2 otwory`, `5 otworów`, `21 otworów` and `22 otwory`; Ukrainian counts as Russian
//! does, `21 отвір` and `22 отвори`.
//! Provenance: our own code, after the public plural rules of Unicode CLDR for `cs`, `fr`, `pl`,
//! `ro`, `ru` and `uk`.

use crate::catalog::Catalogs;
use std::borrow::Cow;
use std::fmt::Display;

/// The form a count takes in a language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    One,
    Few,
    Many,
    Other,
}

/// True when a language's counts take a `x.few` and a `x.many` text beside `x.one` and `x.other`.
pub fn has_forms(language: &str) -> bool {
    matches!(language, "cs" | "pl" | "ru" | "uk")
}

/// The base of an id that is one of the forms of a counting text: `x.few` and `x.many` give `x`,
/// and only for a language of [`has_forms`]. Provenance: our own code (CamCraftLabs#1106).
pub fn form_base<'a>(language: &str, id: &'a str) -> Option<&'a str> {
    if !has_forms(language) {
        return None;
    }
    let (base, suffix) = id.rsplit_once('.')?;
    matches!(suffix, "few" | "many").then_some(base)
}

/// The form of `n` in `language`. Russian takes one, few, many or other after the public plural
/// rules of Unicode CLDR (`n % 10` is 1 and `n % 100` is not 11 for one; 2 to 4 and not 12 to
/// 14 for few; the rest of the whole numbers is many). Czech takes one for 1, few for 2 to 4 and
/// many for the rest: CLDR calls that last one other and keeps many for fractions, but a count is
/// a whole number, and so these languages have the same four ids. Polish takes one for 1 alone,
/// few as Russian does, and many for the rest, 21 too. Ukrainian has the rule of Russian. The
/// other languages keep one and other.
/// Provenance: our own code, after unicode.org's CLDR plural rules for `cs`, `pl`, `ru` and `uk`.
pub fn form(language: &str, n: usize) -> Form {
    match language {
        "cs" => match n {
            1 => Form::One,
            2..=4 => Form::Few,
            _ => Form::Many,
        },
        "pl" => {
            let (t, h) = (n % 10, n % 100);
            if n == 1 {
                Form::One
            } else if (2..=4).contains(&t) && !(12..=14).contains(&h) {
                Form::Few
            } else {
                Form::Many
            }
        }
        "ru" | "uk" => {
            let (t, h) = (n % 10, n % 100);
            if t == 1 && h != 11 {
                Form::One
            } else if (2..=4).contains(&t) && !(12..=14).contains(&h) {
                Form::Few
            } else {
                Form::Many
            }
        }
        _ => {
            if is_one(language, n) {
                Form::One
            } else {
                Form::Other
            }
        }
    }
}

/// The id of the text for `n` things, from the ids `(one, few, many, other)` of a counting text:
/// the form of the language, when its catalog holds that text. A catalog without it keeps one for
/// 1 and other for the rest, so a partial translation stays readable.
pub fn pick(
    catalogs: &Catalogs,
    language: &str,
    n: usize,
    (one, few, many, other): (&'static str, &'static str, &'static str, &'static str),
) -> &'static str {
    if is_one(language, n) {
        return one;
    }
    let id = match form(language, n) {
        Form::One => one,
        Form::Few => few,
        Form::Many => many,
        Form::Other => other,
    };
    if catalogs.own(language, id).is_some() {
        id
    } else {
        other
    }
}

/// True when `n` things are one thing in `language` (in French, none too). A Russian 21 takes the
/// text `x.one` as a number, but is no single thing: see [`form`] and [`pick`].
pub fn is_one(language: &str, n: usize) -> bool {
    n == 1 || (n == 0 && language == "fr")
}

/// True when Romanian puts `de` between `n` and the noun: 20 to 100, 120 to 200, and so on.
fn takes_de(n: u64) -> bool {
    n != 0 && !(1..20).contains(&(n % 100))
}

/// The values that count things in a text of any id. Another value may have a `de` after it that
/// is no part of a count (`fața {face} de pe fund`).
const COUNTS: [&str; 2] = ["n", "passes"];

/// The text `id` of `language`, ready for its values: a Romanian `{n} de găuri` loses the `de`
/// when the number is 2, and keeps it when the number is 20. It acts on every value of an
/// `x.other` text and on [`COUNTS`] in the others.
pub fn counted<'a>(
    language: &str,
    id: &str,
    text: &'a str,
    args: &[(&str, &dyn Display)],
) -> Cow<'a, str> {
    if language != "ro" {
        return Cow::Borrowed(text);
    }
    let mut out = Cow::Borrowed(text);
    for (name, value) in args {
        if !id.ends_with(".other") && !COUNTS.contains(name) {
            continue;
        }
        let with = format!("{{{name}}} de ");
        if out.contains(&with) && value.to_string().parse().is_ok_and(|n| !takes_de(n)) {
            out = Cow::Owned(out.replace(&with, &format!("{{{name}}} ")));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{Form, counted, form, form_base, has_forms, is_one, pick};
    use crate::catalog::{Catalogs, Entries, Texts, fill};

    fn holes(language: &str, id: &str, n: &str) -> String {
        let args: [(&str, &dyn std::fmt::Display); 1] = [("n", &n)];
        fill(&counted(language, id, "{n} de găuri", &args), &args)
    }

    #[test]
    fn romanian_drops_de_for_a_number_that_takes_none() {
        for n in ["0", "2", "19", "101", "119", "1001"] {
            assert_eq!(holes("ro", "x.other", n), format!("{n} găuri"));
        }
        for n in ["20", "21", "100", "120", "200", "1000"] {
            assert_eq!(holes("ro", "x.other", n), format!("{n} de găuri"));
        }
    }

    #[test]
    fn a_romanian_count_in_a_text_with_one_form_has_the_same_rule() {
        assert_eq!(holes("ro", "x.what", "2"), "2 găuri");
        assert_eq!(holes("ro", "x.what", "37"), "37 de găuri");
    }

    #[test]
    fn nothing_else_changes() {
        let face: [(&str, &dyn std::fmt::Display); 1] = [("face", &3)];
        let text = "fața {face} de pe fund";
        assert_eq!(counted("ro", "x.what", text, &face), text);
        assert_eq!(holes("es", "x.other", "2"), "2 de găuri");
        assert_eq!(holes("ro", "x.other", "3, 4"), "3, 4 de găuri");
    }

    #[test]
    fn french_counts_nothing_as_one() {
        assert!(is_one("fr", 0) && is_one("fr", 1) && !is_one("fr", 2));
        assert!(!is_one("de", 0) && is_one("de", 1) && !is_one("ro", 0));
    }

    #[test]
    fn russian_and_ukrainian_have_one_few_and_many() {
        for tag in ["ru", "uk"] {
            for n in [1, 21, 31, 101, 1021] {
                assert_eq!(form(tag, n), Form::One, "{tag} {n}");
            }
            for n in [2, 3, 4, 22, 23, 102, 1002] {
                assert_eq!(form(tag, n), Form::Few, "{tag} {n}");
            }
            for n in [0, 5, 11, 12, 14, 20, 25, 100, 111, 112, 114] {
                assert_eq!(form(tag, n), Form::Many, "{tag} {n}");
            }
        }
    }

    #[test]
    fn czech_has_one_few_and_many() {
        assert_eq!(form("cs", 1), Form::One);
        for n in [2, 3, 4] {
            assert_eq!(form("cs", n), Form::Few, "{n}");
        }
        for n in [0, 5, 11, 21, 22, 24, 101, 102] {
            assert_eq!(form("cs", n), Form::Many, "{n}");
        }
    }

    #[test]
    fn polish_has_one_few_and_many() {
        assert_eq!(form("pl", 1), Form::One);
        for n in [2, 3, 4, 22, 24, 32, 102, 1002] {
            assert_eq!(form("pl", n), Form::Few, "{n}");
        }
        for n in [0, 5, 11, 12, 13, 14, 20, 21, 25, 31, 101, 112, 114] {
            assert_eq!(form("pl", n), Form::Many, "{n}");
        }
    }

    #[test]
    fn a_count_takes_the_text_of_its_form_and_a_partial_catalog_stays_readable() {
        const EN: Entries = &[("a.one", "one"), ("a.other", "other")];
        const ALL: Entries = &[
            ("a.few", "x"),
            ("a.many", "x"),
            ("a.one", "x"),
            ("a.other", "x"),
        ];
        const SOME: Entries = &[("a.other", "x")];
        let of = |others, language, n| {
            let catalogs = Catalogs {
                english: EN,
                others,
            };
            pick(
                &catalogs,
                language,
                n,
                ("a.one", "a.few", "a.many", "a.other"),
            )
        };
        for (n, id) in [
            (1, "a.one"),
            (2, "a.few"),
            (5, "a.many"),
            (11, "a.many"),
            (21, "a.one"),
            (22, "a.few"),
        ] {
            assert_eq!(of(&[("ru", Texts::Plain(ALL))], "ru", n), id, "{n}");
            let part = if n == 1 { "a.one" } else { "a.other" };
            assert_eq!(of(&[("ru", Texts::Plain(SOME))], "ru", n), part, "{n}");
            assert_eq!(of(&[("de", Texts::Plain(ALL))], "de", n), part, "{n}");
        }
    }

    #[test]
    fn the_other_languages_keep_one_and_other() {
        assert_eq!(form("en", 1), Form::One);
        assert_eq!(form("en", 2), Form::Other);
        assert_eq!(form("fr", 0), Form::One);
        assert_eq!(form("ro", 19), Form::Other);
    }

    #[test]
    fn only_a_forms_language_has_few_and_many_ids() {
        assert!(["cs", "pl", "ru", "uk"].iter().all(|tag| has_forms(tag)));
        assert!(!has_forms("en") && !has_forms("de"));
        assert_eq!(form_base("ru", "faces.few"), Some("faces"));
        assert_eq!(form_base("ru", "faces.many"), Some("faces"));
        assert_eq!(form_base("ru", "faces.one"), None);
        assert_eq!(form_base("ru", "faces.other"), None);
        assert_eq!(form_base("en", "faces.few"), None);
    }
}
