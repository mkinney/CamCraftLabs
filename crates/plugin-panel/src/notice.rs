//! The notice of a machine translation (CamCraftLabs#1633): one sentence, in English like the web
//! pages' notice of their translations, that the languages beside English were made by machine and
//! no native speaker has reviewed them. The two plugins say it under the **Language** field of the
//! Settings and in the saved report; a language drops out of it when its catalogs say that a
//! native speaker reviewed them. Provenance: our own code, after the notices of the Moldability
//! and Machinability web pages.

/// The one sentence of the notice: what the languages beside English are, that mistakes are
/// possible in them, and what counts when a text is unclear.
pub const NOTICE: &str = "Machine translation, not reviewed by a native speaker. Mistakes are possible; when a text is unclear, the English one counts.";

/// True when `tag` is a language beside English whose catalogs do not say that a native speaker
/// reviewed it. The tags are compared without case, as the catalogs keep them.
pub fn unreviewed(tag: &str, reviewed: &[&str]) -> bool {
    !tag.eq_ignore_ascii_case("en") && !reviewed.iter().any(|r| r.eq_ignore_ascii_case(tag))
}

/// The notice of the Settings' **Language** field, which offers `offered` beside English: the
/// sentence while any of them is unreviewed, none when every one of them was reviewed.
pub fn field_notice(offered: &[&str], reviewed: &[&str]) -> Option<&'static str> {
    offered
        .iter()
        .any(|tag| unreviewed(tag, reviewed))
        .then_some(NOTICE)
}

/// The notice of a report made in `language`: the sentence when that language is unreviewed, none
/// for English and for a language whose catalogs say that it was reviewed.
pub fn report_notice(language: &str, reviewed: &[&str]) -> Option<&'static str> {
    unreviewed(language, reviewed).then_some(NOTICE)
}
