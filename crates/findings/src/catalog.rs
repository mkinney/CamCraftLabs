//! The text catalogs of a tool or a plugin (CamCraftLabs#711): every text a user reads has a
//! stable id, and each language has one table from id to text. A text that a language does not
//! have comes from the English table, so a catalog can be translated a part at a time.
//!
//! A catalog is a sorted table that is compiled in, and a lookup is a binary search: SolidCraft
//! calls `describe` before every entry, the `design.changed` listener's too, on a fixed fuel, so
//! no file is parsed at run time (CamCraftLabs#384). The large tables of the finding texts are
//! packed ([`Texts::Packed`], CamCraftLabs#1435); those that `describe` and the listener read are not.
//! Provenance: our own code.

use std::fmt::Display;

/// One language's texts, as `(id, text)`, sorted by id.
pub type Entries = &'static [(&'static str, &'static str)];

/// The texts of a language other than English.
#[derive(Debug, Clone, Copy)]
pub enum Texts {
    /// A table that is compiled in as it is.
    Plain(Entries),
    /// The function that unpacks the table at its first call and gives the same one after that
    /// (`build-support/packed.rs`).
    Packed(fn() -> Entries),
}

impl Texts {
    /// The table; the first call unpacks a packed one.
    pub fn entries(&self) -> Entries {
        match self {
            Texts::Plain(entries) => entries,
            Texts::Packed(unpack) => unpack(),
        }
    }
}

/// The number of texts in `parts`, for [`join`].
pub const fn count(parts: &[Entries]) -> usize {
    let (mut n, mut p) = (0, 0);
    while p < parts.len() {
        n += parts[p].len();
        p += 1;
    }
    n
}

/// One table from the parts of a catalog that is kept in several files, joined when the crate is
/// compiled. The ids must still be in order from part to part ([`Catalogs::problems`] says so).
pub const fn join<const N: usize>(parts: &[Entries]) -> [(&'static str, &'static str); N] {
    let mut out = [("", ""); N];
    let (mut n, mut p) = (0, 0);
    while p < parts.len() {
        let mut i = 0;
        while i < parts[p].len() {
            out[n] = parts[p][i];
            n += 1;
            i += 1;
        }
        p += 1;
    }
    out
}

/// Gives the text of an id: how the layout's labels are looked up.
pub type Lookup = fn(&'static str) -> &'static str;

/// The [`Lookup`] of a plugin whose layout still holds the labels themselves.
pub fn as_written(label: &'static str) -> &'static str {
    label
}

/// The catalogs of one plugin.
#[derive(Debug, Clone, Copy)]
pub struct Catalogs {
    pub english: Entries,
    /// The other languages, as `(tag, texts)` with the tag in lower case (`de`, `zh-cn`).
    pub others: &'static [(&'static str, Texts)],
}

fn find(entries: Entries, id: &str) -> Option<&'static str> {
    let at = entries.binary_search_by(|(k, _)| (*k).cmp(id)).ok()?;
    entries
        .get(at)
        .map(|(_, text)| *text)
        .filter(|t| !t.is_empty())
}

impl Catalogs {
    /// The catalog that serves `language` (`de`, `de-CH`, `zh_CN`): its own, else the one of its
    /// first part (`de` for `de-CH`), else none. As in the Make Parametric plugin, any Chinese
    /// but a traditional one reads `zh-CN`, and both written forms of Norwegian read `no`.
    ///
    /// English is [`Catalogs::english`], never one of `others`, so it needs no search: a panel's
    /// `describe` looks up every label before each entry, the listener's too (CamCraftLabs#1386). A tag
    /// of one of `others`, which a running entry always has, is found as it is: taking a tag apart for
    /// each text cost the listener too much of its fuel (CamCraftLabs#1504).
    fn other(&self, language: &str) -> Option<&(&'static str, Texts)> {
        if language == "en" {
            return None;
        }
        if let Some(own) = self.others.iter().find(|(have, _)| *have == language) {
            return Some(own);
        }
        let tag = language.trim().to_ascii_lowercase().replace('_', "-");
        let mut parts = tag.split('-');
        let first = parts.next().unwrap_or_default();
        let traditional =
            parts.any(|p| matches!(p, "hant" | "tw" | "hk" | "mo")) && !tag.contains("-hans");
        let general = match first {
            "zh" if traditional => "",
            "zh" => "zh-cn",
            "nb" | "nn" => "no",
            other => other,
        };
        [tag.as_str(), general]
            .iter()
            .find_map(|want| self.others.iter().find(|(have, _)| have == want))
    }

    /// The texts of `language`, or the English ones when no catalog serves it.
    fn entries(&self, language: &str) -> Entries {
        self.other(language)
            .map_or(self.english, |(_, texts)| texts.entries())
    }

    /// The other languages with their tables, as `(tag, texts)`; this unpacks the packed ones.
    pub fn languages(&self) -> impl Iterator<Item = (&'static str, Entries)> {
        let others = self.others.iter();
        others.map(|(tag, texts)| (*tag, texts.entries()))
    }

    /// The tag of the catalog that serves `language`; `en` when none does.
    pub fn tag(&self, language: &str) -> &'static str {
        self.other(language).map_or("en", |(tag, _)| *tag)
    }

    /// The text `id` in `language`, or in English when that language does not have it. An id
    /// that no catalog has gives the id itself: the plugins' tests refuse one.
    pub fn text(&self, language: &str, id: &'static str) -> &'static str {
        find(self.entries(language), id)
            .or_else(|| find(self.english, id))
            .unwrap_or(id)
    }

    /// True when `language` has a catalog of its own, so a text may differ from English.
    pub fn translates(&self, language: &str) -> bool {
        self.other(language).is_some()
    }

    /// The text `id` of `language`'s own catalog, without the English fallback: how a text of a
    /// data file is looked up ([`crate::data_text`]), whose English is in the file.
    pub fn own(&self, language: &str, id: &str) -> Option<&'static str> {
        self.translates(language)
            .then(|| find(self.entries(language), id))
            .flatten()
    }

    /// What is wrong with the catalogs, for a plugin's tests: ids out of order or given twice,
    /// an empty English text, and in another language an id that English does not have or
    /// placeholders that are not the English ones.
    pub fn problems(&self) -> Vec<String> {
        self.problems_with(&[])
    }

    /// [`Catalogs::problems`], where an id of another language may also be one of `data`, the
    /// `(id, English)` texts of the data files ([`crate::data_text::DataTexts::english`]).
    pub fn problems_with(&self, data: &[(String, String)]) -> Vec<String> {
        let mut out = Vec::new();
        let english = [("en", self.english)];
        for (tag, entries) in english.into_iter().chain(self.languages()) {
            for pair in entries.windows(2) {
                if let [(a, _), (b, _)] = pair
                    && a >= b
                {
                    out.push(format!(
                        "{tag}: `{b}` must come before `{a}`, and only once"
                    ));
                }
            }
        }
        for (id, text) in self.english {
            if text.trim().is_empty() {
                out.push(format!("en: `{id}` has no text"));
            }
        }
        for (tag, entries) in self.languages() {
            for (id, text) in entries.iter().filter(|(_, t)| !t.is_empty()) {
                let in_data = || {
                    data.iter()
                        .find(|(have, _)| have == id)
                        .map(|(_, en)| en.as_str())
                };
                let english: Option<&str> = find(self.english, id);
                // A `x.few` or `x.many` text of a language whose counts need them
                // (CamCraftLabs#1106): it derives from the English `x.one`/`x.other` pair and
                // takes the placeholders of the pair's other text.
                let base = english
                    .is_none()
                    .then(|| crate::plural::form_base(tag, id))
                    .flatten();
                let derived = base.and_then(|base| {
                    find(self.english, &format!("{base}.one"))?;
                    find(self.english, &format!("{base}.other"))
                });
                match english.or_else(in_data).or(derived) {
                    Some(en) if placeholders(en) != placeholders(text) => {
                        out.push(format!(
                            "{tag}: `{id}` must have the placeholders of `{en}`"
                        ));
                    }
                    Some(_) => {}
                    None => out.push(format!("{tag}: `{id}` is not an English id")),
                }
            }
        }
        out
    }
}

/// The key of an English text, 8 hex digits: a translation names the text that it was made from, so
/// that a changed English text is seen (CamCraftLabs#1107). FNV-1a, 32 bits, a public-domain hash.
pub fn text_key(text: &str) -> String {
    let mut hash: u32 = 0x811c_9dc5;
    for byte in text.bytes() {
        hash = (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193);
    }
    format!("{hash:08x}")
}

/// The names of the `{name}` placeholders of `text`, sorted, each once.
pub fn placeholders(text: &str) -> Vec<&str> {
    let mut out: Vec<&str> = text
        .split('{')
        .skip(1)
        .filter_map(|rest| rest.split_once('}'))
        .map(|(name, _)| name)
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// `text` with each `{name}` replaced by its value in `args`. A placeholder without a value stays
/// as it is, and a value that holds braces is not read again.
pub fn fill(text: &str, args: &[(&str, &dyn Display)]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('{') {
        out.push_str(before);
        let known = after.split_once('}').and_then(|(name, tail)| {
            let (_, value) = args.iter().find(|(n, _)| *n == name)?;
            Some((value, tail))
        });
        rest = match known {
            Some((value, tail)) => {
                out.push_str(&value.to_string());
                tail
            }
            None => {
                out.push('{');
                after
            }
        };
    }
    out.push_str(rest);
    out
}

/// The full stop that code puts after a text in `language` (a tag of a catalog).
pub fn full_stop(language: &str) -> char {
    match language.split('-').next() {
        Some("zh" | "ja") => '。',
        Some("hi") => '।',
        _ => '.',
    }
}

/// True when `message` can be the text `template` with its placeholders filled: it starts with
/// what is before the first one and ends with what is after the last one. So code can tell one
/// message from another in any language.
pub fn is_filled(template: &str, message: &str) -> bool {
    match (template.split_once('{'), template.rsplit_once('}')) {
        (Some((head, _)), Some((_, tail))) => {
            message.len() >= head.len() + tail.len()
                && message.starts_with(head)
                && message.ends_with(tail)
        }
        _ => template == message,
    }
}
