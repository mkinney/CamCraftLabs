//! The alarm-number rule of `data_batch_9.rs`, shared by the batch tests of CamCraftLabs#539.

/// Controls with public documentation: their alarm facts stay in `data/` (audit section e).
pub const OPEN_DOC: [&str; 5] = [
    "linuxcnc",
    "grbl",
    "grblhal",
    "fluidnc",
    "tormach-pathpilot",
];

/// Letter codes that FANUC puts before an alarm number (`PS0271`, `SV 417`).
const CODED: [&str; 10] = ["ps", "sr", "ex", "sv", "ot", "bg", "io", "ds", "oh", "sp"];

/// Words that can stand between "alarm" or "error" and its number (`P/S alarm No. 10`).
const FILL: [&str; 11] = [
    "ps", "no", "nos", "number", "numbers", "code", "codes", "a", "b", "c", "d",
];

/// True if the text names an error number with a letter prefix: after "alarm", "error", "fault" or
/// "message" (`error P77`, `alarm No. E12`), or a P number after a verb (`unlisted G-codes cause P77`).
/// G and M words are program words, and a P word in another clause is a parameter.
fn names_prefixed_error(text: &str) -> bool {
    let text = text.to_lowercase().replace("no. ", "no ");
    let number = |w: &str| {
        let n = w.trim_start_matches(|c: char| c.is_ascii_alphabetic());
        let digits = (2..=3).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_digit());
        digits.then(|| w[..w.len() - n.len()].to_string())
    };
    text.split([';', ',', '.']).any(|clause| {
        let words: Vec<&str> = clause
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|w| !w.is_empty())
            .collect();
        words.iter().enumerate().any(|(i, w)| {
            let rest = &words[i + 1..];
            let named = ["alarm", "error", "fault", "message"].contains(&w.trim_end_matches('s'))
                && rest
                    .iter()
                    .find(|n| !FILL.contains(*n))
                    .and_then(|n| number(n))
                    .is_some_and(|p| (1..=3).contains(&p.len()) && p != "g" && p != "m");
            let verb = ["caus", "trigger", "rais"].iter().any(|v| {
                w.strip_prefix(v)
                    .is_some_and(|end| ["", "e", "es", "ed", "ing", "s"].contains(&end))
            });
            let caused = verb && rest.first().and_then(|n| number(n)).as_deref() == Some("p");
            named || caused
        })
    })
}

/// True if the text names an alarm or error number: "alarm" or "error" and then a number
/// (`Alarm 61183`, `error-1002`, `alarm P/S 186`), or a letter code with one (`P/S 034`, `PS34`).
pub fn names_alarm_number(text: &str) -> bool {
    if names_prefixed_error(text) {
        return true;
    }
    let text = text.to_lowercase().replace('/', "");
    let words: Vec<&str> = text
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let digits = |w: &str, lo: usize, hi: usize| {
        (lo..=hi).contains(&w.len()) && w.bytes().all(|b| b.is_ascii_digit())
    };
    words.iter().enumerate().any(|(i, w)| {
        let rest = &words[i + 1..];
        let named = matches!(*w, "alarm" | "alarms" | "error" | "errors")
            && rest
                .iter()
                .find(|n| !FILL.contains(*n))
                .is_some_and(|n| digits(n, 1, 6));
        let split = CODED.contains(w) && rest.first().is_some_and(|n| digits(n, 2, 4));
        let joined = CODED
            .iter()
            .any(|c| w.strip_prefix(c).is_some_and(|n| digits(n, 2, 4)));
        named || split || joined
    })
}
