//! Capitals and small letters in the reader's language (CamCraftLabs#1106). Turkish and
//! Azerbaijani have two letters i, one with a dot (`İ`, `i`) and one without (`I`, `ı`), so
//! `iç köşe` starts a sentence as `İç köşe`; the rule for every other language makes `Iç` of it.
//! Provenance: our own code, after the public Unicode `SpecialCasing` rules for `tr` and `az`.

/// True when `language` (a tag of a catalog) tells a dotted i from a dotless one.
fn two_i(language: &str) -> bool {
    matches!(language.split('-').next(), Some("tr" | "az"))
}

fn upper_letter(language: &str, letter: char) -> String {
    match letter {
        'i' if two_i(language) => 'İ'.into(),
        _ => letter.to_uppercase().collect(),
    }
}

fn lower_letter(language: &str, letter: char) -> String {
    match letter {
        'I' if two_i(language) => 'ı'.into(),
        'İ' if two_i(language) => 'i'.into(),
        _ => letter.to_lowercase().collect(),
    }
}

/// `text` with a capital at its start.
pub fn upper_first(language: &str, text: &str) -> String {
    first(text, |letter| upper_letter(language, letter))
}

/// `text` with a small letter at its start.
pub fn lower_first(language: &str, text: &str) -> String {
    first(text, |letter| lower_letter(language, letter))
}

/// `text` in small letters.
pub fn lower(language: &str, text: &str) -> String {
    if two_i(language) {
        text.chars().map(|c| lower_letter(language, c)).collect()
    } else {
        text.to_lowercase()
    }
}

/// `text` in capitals.
pub fn upper(language: &str, text: &str) -> String {
    if two_i(language) {
        text.chars().map(|c| upper_letter(language, c)).collect()
    } else {
        text.to_uppercase()
    }
}

fn first(text: &str, change: impl Fn(char) -> String) -> String {
    let mut rest = text.chars();
    match rest.next() {
        Some(letter) => change(letter) + rest.as_str(),
        None => String::new(),
    }
}

/// `text` for a search: small letters, and one i for `i`, `ı`, `İ` and `I`, so that a name is found
/// with either letter and on any keyboard.
pub fn search_key(text: &str) -> String {
    let small = text.to_lowercase();
    small.replace('\u{307}', "").replace('ı', "i")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turkish_keeps_the_dot_of_an_i() {
        assert_eq!(upper_first("tr", "iç köşe"), "İç köşe");
        assert_eq!(upper_first("tr", "ısıl işlem"), "Isıl işlem");
        assert_eq!(lower_first("tr", "İnce duvar"), "ince duvar");
        assert_eq!(lower_first("tr", "Isıl işlem"), "ısıl işlem");
        assert_eq!(lower("tr", "SIĞ DELİK"), "sığ delik");
        assert_eq!(upper("tr", "sığ delik, ışın"), "SIĞ DELİK, IŞIN");
        assert_eq!(upper_first("tr", "çok"), "Çok");
        assert_eq!(upper_first("tr", ""), "");
    }

    #[test]
    fn the_other_languages_do_not_change() {
        for language in ["en", "de", "pt", "zh-cn"] {
            assert_eq!(upper_first(language, "in one setup"), "In one setup");
            assert_eq!(lower_first(language, "In one setup"), "in one setup");
            assert_eq!(lower(language, "Inside ÉCROU"), "inside écrou");
            assert_eq!(upper(language, "Inside écrou"), "INSIDE ÉCROU");
        }
        assert_eq!(upper_first("de", "ßa"), "SSa");
    }

    #[test]
    fn a_search_finds_either_i() {
        assert_eq!(search_key("İşlenebilir"), search_key("işlenebilir"));
        assert_eq!(search_key("ALIN"), search_key("alın"));
        assert_eq!(search_key("Delrin"), "delrin");
    }
}
