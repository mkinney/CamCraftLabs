//! What a translation may not change (CamCraftLabs#1107): the placeholders, the numbers with their
//! signs and units, and the codes of a text. Provenance: our own code.

/// The units that a number or a placeholder can have.
const UNITS: [&str; 34] = [
    "mm", "mm2", "mm3", "mm/s", "cm", "cm2", "cm3", "m", "m2", "um", "in", "in2", "ft", "deg", "%",
    "x", "C", "F", "K", "s", "min", "h", "g", "kg", "lb", "oz", "J", "kJ", "W", "kW", "MPa", "GPa",
    "bar", "psi",
];
const UNITS_MORE: [&str; 6] = ["kN", "N", "t", "MiB", "MB", "rpm"];
/// Words that stay as they are in every language.
const NAMES: [&str; 4] = ["SolidCraft", "CamCraftLabs", "Moldability", "Preferences"];
/// The case endings that Finnish joins to a name: `SolidCraftin`, `SolidCraftissa`.
const FINNISH: [&str; 5] = ["in", "issa", "ista", "iin", "illa"];
/// Capitals that are plain words: `json` can be `JSON` and an id `ID` in another language.
const WORDS: [&str; 2] = ["ID", "JSON"];
/// The languages that have a word `in`; in the others it is always the inch.
const IN_IS_A_WORD: [&str; 3] = ["en", "de", "nl"];
/// The words after `in` that make it the word and no inch: "the runner 2/3 in the cope". The metal
/// is there for "1 diameter in tool steel, 1.5 in beryllium copper".
const ARTICLES: [&str; 11] = [
    "the",
    "der",
    "den",
    "dem",
    "die",
    "de",
    "het",
    "een",
    "beryllium",
    "berylliumkoper",
    "Berylliumkupfer",
];
const FILES: [&str; 9] = [
    ".json",
    ".md",
    ".step",
    ".stp",
    ".stl",
    ".sc",
    ".solidcraft",
    ".svg",
    ".html",
];

/// True for a sign of Japanese or Chinese, which stands beside a code or a unit without a space.
fn is_wide(c: char) -> bool {
    c >= '\u{2e80}'
}

/// The placeholders that hold inches: an `in` after one is the unit ("{height} in of head").
const INCHES: [&str; 6] = [
    "{inches}",
    "{thinnest}",
    "{height}",
    "{length}",
    "{max}",
    "{d}",
];

/// The length of the placeholder or the number at the start of `c`, 0 for none.
fn number(c: &[char]) -> usize {
    if c.first() == Some(&'{') {
        return c.iter().position(|x| *x == '}').map_or(0, |n| n + 1);
    }
    let mut n = 0;
    while n < c.len() {
        let inner = n > 0 && ".,/".contains(c[n]) && c.get(n + 1).is_some_and(char::is_ascii_digit);
        if !c[n].is_ascii_digit() && !inner {
            break;
        }
        n += 1;
    }
    n
}

/// The unit that follows the number or placeholder `mark`. `in` is one after a digit, but not before
/// an article, and after a placeholder of [`INCHES`], the second of a range too (`{d}-{max} in`; "at
/// {place} in the mold" has none); `um`
/// (German for "by") only after a digit.
fn unit(tag: &str, c: &[char], mark: &str) -> String {
    let after_placeholder = mark.contains('{');
    let start = usize::from(c.first().is_some_and(|s| " \u{a0}\u{202f}-".contains(*s)));
    let word: String = c[start.min(c.len())..]
        .iter()
        .take_while(|x| x.is_ascii_alphanumeric() || "%/".contains(**x))
        .collect();
    let next = c.get(start + word.chars().count());
    let known = UNITS.contains(&word.as_str()) || UNITS_MORE.contains(&word.as_str());
    let rest: String = c[(start + word.chars().count()).min(c.len())..]
        .iter()
        .collect();
    let article = IN_IS_A_WORD.contains(&tag)
        && rest
            .split_whitespace()
            .next()
            .is_some_and(|w| ARTICLES.contains(&w.trim_end_matches(',')));
    let plain = match word.as_str() {
        "in" if after_placeholder => !INCHES.contains(&mark.trim_start_matches('-')),
        "in" => article,
        "um" => after_placeholder,
        _ => false,
    };
    // Turkish joins a suffix to a unit with an apostrophe: `0.25 mm'den`.
    let elided = |x: char| tag != "tr" && "'\u{2019}".contains(x);
    if known && !plain && !next.is_some_and(|x| x.is_alphabetic() && !is_wide(*x) || elided(*x)) {
        format!(" {word}")
    } else {
        String::new()
    }
}

/// True for a code: capitals and digits with `-` or `_` between (`MOLD-WALL`, `PA66`), a name with
/// `_`, an option (`--parting`), a file name or a signed axis (`+X`).
fn is_code(word: &str) -> bool {
    let bare = word.trim_start_matches(['+', '-']);
    let capitals = bare.chars().filter(char::is_ascii_uppercase).count();
    let digits = bare.chars().any(|c| c.is_ascii_digit());
    let shouted =
        !bare.chars().any(|c| c.is_lowercase()) && (capitals > 1 || capitals == 1 && digits);
    let axis = word.len() == 2 && word.starts_with(['+', '-']) && ["X", "Y", "Z"].contains(&bare);
    shouted
        || axis
        || bare.contains('_')
        || word.starts_with("--") && bare.len() > 1
        || FILES.iter().any(|f| bare.ends_with(f))
        || NAMES.contains(&bare)
}

/// The codes of a run of word signs. A compound (`HDPE-Teil`) gives the codes of its parts.
fn codes(run: &str, out: &mut Vec<String>) {
    let run = run.trim_end_matches(['.', '-']);
    // A file ending in a compound: `Reader-.json`.
    if let Some((_, ending)) = run.split_once("-.") {
        codes(&format!(".{ending}"), out);
    } else if WORDS.contains(&run) {
    } else if let Some(name) = NAMES.iter().find(|n| {
        run.strip_prefix(**n)
            .is_some_and(|end| FINNISH.contains(&end))
    }) {
        out.push((*name).to_string());
    } else if is_code(run) {
        out.push(run.to_string());
    } else if let Some((head, tail)) = run.rsplit_once('-').filter(|(h, _)| !h.is_empty()) {
        codes(head, out);
        codes(tail, out);
    }
}

/// Everything of `text` that a translation must have too, sorted, each as often as it is there.
pub fn marks(tag: &str, text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    // Code between backticks is compared as it is written.
    for code in text.split('`').skip(1).step_by(2) {
        out.push(format!("`{code}`"));
    }
    let c: Vec<char> = text.chars().collect();
    let (mut at, mut run) = (0, String::new());
    while at < c.len() {
        let n = number(&c[at..]);
        let word_before = run.chars().any(|x| x.is_ascii_alphabetic());
        if n > 0 && (!word_before || c[at] == '{') {
            // `F{face}` and `D8` keep their letter, `-5` its sign.
            let before = if run.chars().count() <= 1 {
                run.as_str()
            } else {
                ""
            };
            let mark: String = before
                .chars()
                .chain(c[at..at + n].iter().copied())
                .collect();
            if before.is_empty() {
                codes(&run, &mut out);
            }
            let unit = unit(tag, &c[at + n..], &mark);
            out.push(mark + &unit);
            run.clear();
            at += n;
            continue;
        }
        let x = c[at];
        if x.is_alphanumeric() && !is_wide(x)
            || "_-+".contains(x)
            || x == '.'
                && (!run.is_empty() || c.get(at + 1).is_some_and(|n| n.is_ascii_lowercase()))
        {
            run.push(x);
        } else {
            codes(&run, &mut out);
            run.clear();
        }
        at += 1;
    }
    codes(&run, &mut out);
    out.sort();
    out
}

#[test]
fn marks_are_the_numbers_units_placeholders_and_codes() {
    let of = |text| marks("de", text).join("|");
    assert_eq!(
        of("F{face} is {deg} deg, 0.25 mm"),
        "0.25 mm|F{face}|{deg} deg"
    );
    assert_eq!(
        of("MOLD-WALL: PP, PA66 `a b` --parting"),
        "--parting|MOLD-WALL|PA66|PP|`a b`"
    );
    assert_eq!(of("a .step file, by id, 2/3 in the cope"), ".step|2/3");
    assert_eq!(
        of("eine .step-Datei, nach ID, 2/3 in der Form, {a} um"),
        ".step|2/3|{a}"
    );
    assert_eq!(of("an HDPE part, pull_xyz: +X"), "+X|HDPE|pull_xyz");
    assert_eq!(of("ein HDPE-Teil, pull_xyz: +X"), "+X|HDPE|pull_xyz");
    // A changed unit, digit, sign or placeholder shows.
    for (a, b) in [
        ("{deg} deg", "{deg}°"),
        ("0.25 mm", "0,25 mm"),
        ("at -5 C", "bei 5 C"),
        ("{a} and {b}", "{a} und {a}"),
        ("1/4 in", "1/4 Zoll"),
        ("a hole of {inches} in", "ein Loch von {inches} Zoll"),
        ("{d} in, {d}-{max} in", "{d} in, {d}-{max} Zoll"),
        ("MOLD-WALL", "FORM-WAND"),
    ] {
        assert_ne!(marks("en", a), marks("de", b), "{a}: {b}");
    }
    // Each language has its own `in`, elision and spacing.
    for (tag, a, b) in [
        ("fr", "1.25 in from the plate", "à 1.25 in de la plaque"),
        (
            "fr",
            "1.5 in beryllium copper",
            "à 1.5 dans le cuivre au béryllium",
        ),
        ("fr", "{faces} thins", "{faces} s'amincit"),
        (
            "ja",
            "MOLD-WALL: {t} mm at F{face}",
            "MOLD-WALL：F{face}で{t} mmの壁",
        ),
        ("zh-CN", "PP is 0.25 mm", "PP为0.25 mm厚"),
        ("tr", "under 0.25 mm, {t} mm", "0.25 mm'den az, {t} mm'lik"),
        ("fi", "a SolidCraft limit", "SolidCraftin raja"),
    ] {
        assert_eq!(marks("en", a), marks(tag, b), "{tag}: {a}");
    }
}
