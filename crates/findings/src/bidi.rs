//! Values in a text that goes from right to left (CamCraftLabs#1106): the direction of a language, and
//! the parts of an Arabic or Hebrew text that keep their own order. There a browser draws `-0.375` as
//! `0.375-`, `1-5` as `5-1` and `0.5 mm` as `mm 0.5`, which is another value on a shop report. A text
//! that goes from left to right is never changed. For the docs: scripts/site/docs_signs.py (CamCraftLabs#768).
//! Provenance: our own code, from the behaviour that Unicode Standard Annex #9 gives digits and signs.

use serde_json::Value;
use std::ops::Range;

/// The isolate marks of Annex #9: left to right, and the end of an isolate.
const LRI: char = '\u{2066}';
const PDI: char = '\u{2069}';

/// Units that stand after a number, for telling a value from other words.
const UNITS: [&str; 14] = [
    "mm", "cm", "m", "in", "um", "µm", "deg", "rpm", "kN", "kW", "MPa", "mm/min", "cm3", "mm^3",
];

/// Punctuation at an end of a run: it belongs to the sentence around the run.
const PUNCTUATION: &str = ".,;:!?…·\"'“”«»";

/// Signs that belong to the value after them, also with a space between.
const COMPARE: &str = "≤≥<>~≈±";

/// True for a language (a tag of a catalog) that is written from right to left.
pub fn is_rtl(language: &str) -> bool {
    let tag = language.split(['-', '_']).next();
    matches!(tag, Some("ar" | "fa" | "he" | "ur"))
}

/// The `dir` attribute of a page in `language`, with the space before it; none for left to right.
pub fn dir_attribute(language: &str) -> &'static str {
    if is_rtl(language) { " dir=\"rtl\"" } else { "" }
}

/// A letter or a sign of a right-to-left script: Hebrew, Arabic and their presentation forms.
fn is_rtl_letter(c: char) -> bool {
    matches!(c, '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{fefc}')
}

fn part(text: &str, a: usize, b: usize) -> &str {
    text.get(a..b).unwrap_or_default()
}

fn is_dash(c: char) -> bool {
    matches!(c, '-' | '+' | '−' | '–' | '—')
}

/// A dash that can join two words. The minus sign `−` and `+` are always signs of a value.
fn is_joint(c: char) -> bool {
    matches!(c, '-' | '\u{2010}'..='\u{2015}')
}

/// A letter that a dash can join to a value. A comma, a digit or a maqaf of the script is none.
fn is_word_end(c: char) -> bool {
    is_rtl_letter(c) && c.is_alphabetic()
}

/// `a..b` without the dash that joins it to a word of the language: `ב-3 mm` says "in 3 mm" and
/// `3-محاور` says "3-axis", so the dash is no sign. One dash only: in `ב--3 mm` the second is a sign.
fn unjoined(text: &str, mut a: usize, mut b: usize) -> (usize, usize) {
    let joint = |c: Option<char>| c.filter(|c| is_joint(*c)).map_or(0, char::len_utf8);
    if part(text, 0, a).ends_with(is_word_end) {
        a += joint(part(text, a, b).chars().next());
    }
    if part(text, b, text.len()).starts_with(is_word_end) {
        b -= joint(part(text, a, b).chars().next_back());
    }
    (a, b)
}

/// How many bytes at the start of `s` belong to the sentence and not to the run.
fn lead(s: &str) -> usize {
    let mut chars = s.chars();
    let Some(c) = chars.next() else { return 0 };
    let next = chars.next();
    let alone = next.is_none_or(char::is_whitespace);
    let own = if c == '.' {
        !next.is_some_and(|n| n.is_ascii_digit())
    } else {
        c.is_whitespace()
            || PUNCTUATION.contains(c)
            || (alone && !c.is_alphanumeric() && !COMPARE.contains(c))
    };
    if own { c.len_utf8() } else { 0 }
}

/// The same at the end of `s`. An inch mark stays with its number.
fn trail(s: &str) -> usize {
    let mut chars = s.chars().rev();
    let Some(c) = chars.next() else { return 0 };
    let before = chars.next();
    let inch = c == '"' && before.is_some_and(char::is_numeric);
    let alone = before.is_none_or(char::is_whitespace);
    let own = c.is_whitespace()
        || (PUNCTUATION.contains(c) && !inch)
        || (alone && !c.is_alphanumeric() && !matches!(c, '%' | '°'));
    if own { c.len_utf8() } else { 0 }
}

/// The place of the first bracket in `s` whose other half is not in it.
fn lone_bracket(s: &str) -> Option<usize> {
    let mut open = Vec::new();
    for (i, c) in s.char_indices() {
        match c {
            '(' | '[' => open.push(i),
            ')' | ']' if open.pop().is_none() => return Some(i),
            _ => {}
        }
    }
    open.first().copied()
}

/// True for a quote that can begin a name: not after a number (`½"` is an inch mark), and after a letter only
/// when the name follows at once. The second quote of `ה"קדח" ` ("the "hole" ") must not take an inch mark.
fn opens(before: Option<char>, next: Option<char>) -> bool {
    if before.is_some_and(is_word_end) {
        return next.is_some_and(char::is_alphanumeric);
    }
    !before.is_some_and(char::is_alphanumeric)
}

/// The place in `text[a..b]` of the quote that closes a name begun before it: in `"קדח 3"` ("hole 3")
/// it is no inch mark. A quote between two letters of the language (`מ"מ`, "mm") is a part of the word.
fn closing_quote(text: &str, a: usize, b: usize) -> Option<usize> {
    let (mut open, mut before): (Option<usize>, Option<char>) = (None, None);
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        let next = chars.peek().map(|(_, n)| *n);
        if c == '"' && !(before.is_some_and(is_word_end) && next.is_some_and(is_word_end)) {
            match open {
                // Of two in a row the first is an inch mark: `"1/4""`.
                Some(from) if next != Some('"') => {
                    if from < a && (a..b).contains(&i) {
                        return Some(i - a);
                    }
                    open = None;
                }
                None if opens(before, next) => open = Some(i),
                _ => {}
            }
        }
        before = Some(c);
    }
    None
}

/// The places in `s`, outside brackets, where `mark` and a space stand.
fn cuts<'a>(s: &'a str, marks: &'a [char]) -> impl Iterator<Item = usize> + 'a {
    let mut depth = 0_usize;
    s.char_indices().filter_map(move |(i, c)| {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            _ => {}
        }
        let here = depth == 0 && marks.contains(&c);
        (here && s.get(i + 1..)?.starts_with(' ')).then_some(i)
    })
}

/// True when `s` ends as a value does: in a digit, a percent or degree sign, or a unit.
fn ends_in_value(s: &str) -> bool {
    s.ends_with(|c: char| c.is_ascii_digit() || matches!(c, '%' | '°'))
        || s.rsplit(' ').next().is_some_and(|w| UNITS.contains(&w))
}

/// A value without a sign: `0.5`, `0.5 mm`, `M6`, `F12`.
fn is_value(s: &str) -> bool {
    let mut words = s.split_whitespace();
    let number = words.next().is_some_and(|w| {
        w.contains(|c: char| c.is_ascii_digit()) && !w.starts_with(|c: char| is_dash(c) || c == '±')
    });
    number && words.next().is_none_or(|w| UNITS.contains(&w)) && words.next().is_none()
}

/// A number that the browser draws right without help: digits with one point, comma or colon between
/// them (rule W4 of Annex #9). Two in a row are no part of the number: `0..90` is drawn as `90..0`.
fn is_plain_number(s: &str) -> bool {
    s.split(['.', ',', ':'])
        .all(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
}

/// Adds the runs of `text[a..b]`, which has no right-to-left letter.
fn span(text: &str, mut a: usize, mut b: usize, out: &mut Vec<Range<usize>>) {
    loop {
        let s = part(text, a, b);
        let (front, back) = (lead(s), trail(s));
        if front > 0 {
            a += front;
        } else if back > 0 {
            b -= back;
        } else {
            break;
        }
    }
    let s = part(text, a, b);
    // A bracket or a quote of the sentence around it, or the end of a sentence after a value.
    let end = || cuts(s, &['.']).find(|i| ends_in_value(part(s, 0, *i)));
    let outer = lone_bracket(s).or_else(|| closing_quote(text, a, b));
    if let Some(at) = outer.or_else(end) {
        span(text, a, a + at, out);
        span(text, a + at + 1, b, out);
        return;
    }
    // A list of values goes on in the direction of the sentence; a point with a sign, a direction
    // (`1, 0, 0`) and a list with words stay together.
    let mut pieces = Vec::new();
    let mut from = 0;
    for at in cuts(s, &[',', ';']) {
        pieces.push((from, at));
        from = at + 1;
    }
    pieces.push((from, s.len()));
    let texts = || pieces.iter().map(|(x, y)| part(s, *x, *y).trim());
    let direction = pieces.len() == 3 && texts().all(|t| matches!(t, "0" | "1"));
    if pieces.len() > 1 && !direction && texts().all(is_value) {
        for (x, y) in pieces {
            span(text, a + x, a + y, out);
        }
    } else if s.contains(char::is_alphanumeric) && !is_plain_number(s) {
        out.push(a..b);
    }
}

/// The parts of `text` that keep their own order in a right-to-left paragraph, in their order and
/// apart from each other. What stands in an isolate already is left alone.
pub fn runs(text: &str) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    if !text.contains(is_rtl_letter) {
        // A name, a source or an English text: one run, with the stop at its end.
        let inner = text.trim_end_matches(|c: char| c.is_whitespace() || ",;:".contains(c));
        let start = inner.len()
            - inner
                .trim_start_matches(|c: char| c.is_whitespace() || ",;:".contains(c))
                .len();
        let s = part(inner, start, inner.len());
        if s.contains(char::is_alphanumeric) && !is_plain_number(s) && !text.contains(LRI) {
            out.push(start..inner.len());
        }
        return out;
    }
    let (mut start, mut depth) = (None, 0_usize);
    for (i, c) in text.char_indices() {
        let opens = matches!(c, '\u{2066}'..='\u{2068}');
        if depth > 0 {
            if opens {
                depth += 1;
            } else if c == PDI {
                depth -= 1;
            }
        } else if opens || c == '\n' || is_rtl_letter(c) {
            if let Some(a) = start.take() {
                let (a, b) = unjoined(text, a, i);
                span(text, a, b, &mut out);
            }
            depth = usize::from(opens);
        } else if start.is_none() {
            start = Some(i);
        }
    }
    if let Some(a) = start {
        let (a, b) = unjoined(text, a, text.len());
        span(text, a, b, &mut out);
    }
    out
}

/// `text` with `open` and `close` round each run; `put` writes the pieces between them.
fn mark(text: &str, open: &str, close: &str, put: impl Fn(&str) -> String) -> String {
    let (mut out, mut at) = (String::with_capacity(text.len()), 0);
    for run in runs(text) {
        out.push_str(&put(part(text, at, run.start)));
        out.push_str(open);
        out.push_str(&put(part(text, run.start, run.end)));
        out.push_str(close);
        at = run.end;
    }
    out.push_str(&put(part(text, at, text.len())));
    out
}

/// A plain text with each run in an isolate, for a place that takes no markup.
pub fn isolate(text: &str) -> String {
    mark(text, &LRI.to_string(), &PDI.to_string(), str::to_string)
}

/// Isolates the runs in each text of a JSON answer in `language`. Only a text with right-to-left
/// letters changes, so an id, a code and a number stay as the page's scripts compare them; a picture,
/// the file's name and a STEP text stay as they are.
pub fn answer(value: &mut Value, language: &str) {
    if is_rtl(language) {
        walk(value);
    }
}

fn walk(value: &mut Value) {
    match value {
        Value::String(s) if s.contains(is_rtl_letter) && !s.starts_with("<svg") => *s = isolate(s),
        Value::Array(list) => list.iter_mut().for_each(walk),
        Value::Object(map) => {
            for (key, inner) in map.iter_mut() {
                if !matches!(key.as_str(), "file" | "step") {
                    walk(inner);
                }
            }
        }
        _ => {}
    }
}

/// The entities that our pages write.
const ENTITIES: [(&str, char); 5] = [
    ("&lt;", '<'),
    ("&gt;", '>'),
    ("&quot;", '"'),
    ("&#39;", '\''),
    ("&amp;", '&'),
];

/// The text between two tags, without its entities; none when it has one that is not ours.
fn plain(node: &str) -> Option<String> {
    let mut out = String::with_capacity(node.len());
    let mut rest = node;
    while let Some(at) = rest.find('&') {
        let (before, tail) = rest.split_at(at);
        let (entity, c) = ENTITIES.iter().find(|(e, _)| tail.starts_with(e))?;
        out.push_str(before);
        out.push(*c);
        rest = tail.get(entity.len()..)?;
    }
    out.push_str(rest);
    Some(out)
}

fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match ENTITIES.iter().find(|(_, have)| *have == c) {
            Some((entity, _)) => out.push_str(entity),
            None => out.push(c),
        }
    }
    out
}

fn node(text: &str) -> String {
    match plain(text) {
        Some(t) => mark(&t, "<bdi dir=\"ltr\">", "</bdi>", escaped),
        None => text.to_string(),
    }
}

/// A page as its texts, each with the tag after it. The style, the title and a picture are one tag.
fn pieces(html: &str) -> Vec<(&str, &str)> {
    let mut out = Vec::new();
    let mut rest = html;
    while let Some(at) = rest.find('<') {
        let (text, tail) = rest.split_at(at);
        let end = ["<style", "<title", "<svg"].iter().find_map(|name| {
            tail.strip_prefix(name)?
                .starts_with([' ', '>'])
                .then_some(())?;
            let close = format!("{}>", name.replace('<', "</"));
            Some(tail.find(&close)? + close.len())
        });
        let end = end.or_else(|| tail.find('>').map(|i| i + 1));
        let (tag, after) = tail.split_at(end.unwrap_or(tail.len()));
        out.push((text, tag));
        rest = after;
    }
    out.push((rest, ""));
    out
}

/// A finished page of ours in `language`, with a `<bdi>` round each run of its texts. The style, the
/// title (which takes no markup) and the pictures stay as they are.
pub fn page(html: String, language: &str) -> String {
    if !is_rtl(language) {
        return html;
    }
    let mut out = String::with_capacity(html.len() + html.len() / 8);
    for (text, tag) in pieces(&html) {
        out.push_str(&node(text));
        out.push_str(tag);
    }
    out
}

/// The texts of a page that [`page`] leaves without marks, because an `&` in them is none of our five
/// entities. The tests of each page ask for it: a value in such a text would lose its order silently.
pub fn unmarked(html: &str) -> Vec<&str> {
    let texts = pieces(html).into_iter().map(|(text, _)| text);
    texts.filter(|text| plain(text).is_none()).collect()
}

#[cfg(test)]
#[path = "bidi_tests.rs"]
mod tests;
