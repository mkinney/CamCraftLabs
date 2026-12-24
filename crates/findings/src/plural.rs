//! Numbers in a text (CamCraftLabs#1106): a catalog has two forms of a text that counts, `x.one`
//! and `x.other`, and two languages need more than "one is 1".
//!
//! French takes the first form for 0 too. Romanian says `19 găuri` but `20 de găuri`: its texts
//! always hold the `de`, and [`counted`] drops it for a number that takes none.
//! Provenance: our own code, after the public plural rules of Unicode CLDR for `fr` and `ro`.

use std::borrow::Cow;
use std::fmt::Display;

/// True when `n` things take the form `x.one` in `language`.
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
    use super::{counted, is_one};
    use crate::catalog::fill;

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
}
