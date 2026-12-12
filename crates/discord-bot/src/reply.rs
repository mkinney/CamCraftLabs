//! Reply bodies and option readers for Discord interactions (JSON shapes from Discord's
//! public interaction documentation; our own code).

use serde_json::{Value, json};

/// Every answer about a machine or a program ends with this.
pub const ADVICE: &str = "Advice, not a guarantee; check your control's manual.";

/// Discord's limit for the text of one message.
pub const MAX_CHARS: usize = 2000;

/// Findings shown in one answer; the rest are counted.
const MAX_SHOWN: usize = 5;

/// A text answer. Ephemeral (only the caller sees it) unless `public`.
pub struct Reply {
    pub text: String,
    /// The closing lines (advice, warnings): they stay when a long text is cut.
    pub end: String,
    pub public: bool,
}

impl Reply {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            end: String::new(),
            public: false,
        }
    }

    /// The same answer with closing lines that are never cut.
    pub fn ending(mut self, end: impl Into<String>) -> Self {
        self.end = end.into();
        self
    }

    /// The text of the message, inside Discord's limit.
    fn content(&self) -> String {
        if self.end.is_empty() {
            return clip(&self.text);
        }
        let room = MAX_CHARS.saturating_sub(self.end.chars().count() + 1);
        let text = cut(&self.text, room);
        let gap = if text.ends_with('\n') { "" } else { "\n" };
        clip(&format!("{text}{gap}{}", self.end))
    }

    /// The same answer, posted to the channel when `public` is true.
    pub fn visible(mut self, public: bool) -> Self {
        self.public = public;
        self
    }

    /// The interaction response: type 4 (message), flag 64 (ephemeral) by default.
    pub fn to_json(&self) -> Value {
        let mut data = json!({ "content": self.content(), "allowed_mentions": { "parse": [] } });
        if !self.public {
            data["flags"] = json!(64);
        }
        json!({ "type": 4, "data": data })
    }
}

impl Reply {
    /// The body that edits the "working" message: only the text (the ephemeral flag was
    /// set when the bot answered "working" and cannot change now).
    pub fn to_followup(&self) -> Value {
        json!({ "content": self.content(), "allowed_mentions": { "parse": [] } })
    }
}

/// The answer "working" (response type 5): the result follows as an edit.
pub fn deferred(public: bool) -> Value {
    if public {
        json!({ "type": 5 })
    } else {
        json!({ "type": 5, "data": { "flags": 64 } })
    }
}

/// Cuts text to Discord's limit at a line end, and says so.
pub fn clip(text: &str) -> String {
    cut(text, MAX_CHARS)
}

/// Cuts text to `max` characters at a line end, and says so.
fn cut(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    const NOTE: &str = "\n... (cut: the answer was too long)";
    let keep: String = text.chars().take(max.saturating_sub(NOTE.len())).collect();
    let at = keep.rfind('\n').unwrap_or(keep.len());
    format!("{}{NOTE}", &keep[..at])
}

/// One message: `head`, the whole `items` that fit, the count of the rest of `total`, and
/// `end`, which always stays. An item that is too long on its own is cut.
pub fn list(head: &str, items: &[String], total: usize, end: &str) -> String {
    let len = |s: &str| s.chars().count();
    let more = |shown: usize| match total.saturating_sub(shown) {
        0 => String::new(),
        n => format!("... and {n} more.\n"),
    };
    let room = |shown: usize| MAX_CHARS.saturating_sub(len(head) + len(&more(shown)) + len(end));
    let mut body = String::new();
    let mut shown = 0;
    for item in items {
        if len(&body) + len(item) > room(shown + 1) {
            break;
        }
        body.push_str(item);
        shown += 1;
    }
    if let (0, Some(first)) = (shown, items.first()) {
        shown = 1;
        body = format!("{}\n", cut(first, room(1).saturating_sub(1)));
    }
    format!("{head}{body}{}{end}", more(shown))
}

/// The answer about a checked file: `head`, the first findings in the CamCraftLabs#34 form
/// (`found` is sorted, most serious first), that the file was not kept, and the advice.
pub fn file_answer(head: &str, found: &[findings::Finding]) -> String {
    let items: Vec<String> = found
        .iter()
        .take(MAX_SHOWN)
        .map(|f| findings::render_markdown(std::slice::from_ref(f)))
        .collect();
    let end = format!("The file was checked in memory and was not kept.\n{ADVICE}");
    list(head, &items, found.len(), &end)
}

/// A list of autocomplete choices (response type 8), at most 25, each name and value
/// cut to Discord's 100 characters.
pub fn choices(items: &[String]) -> Value {
    let list: Vec<Value> = items
        .iter()
        .take(25)
        .map(|s| {
            let s: String = s.chars().take(100).collect();
            json!({ "name": s, "value": s })
        })
        .collect();
    json!({ "type": 8, "data": { "choices": list } })
}

fn find<'a>(options: &'a [Value], name: &str) -> Option<&'a Value> {
    options.iter().find(|o| o["name"] == name)
}

pub fn opt_str<'a>(options: &'a [Value], name: &str) -> Option<&'a str> {
    find(options, name)?["value"].as_str()
}

pub fn opt_f64(options: &[Value], name: &str) -> Option<f64> {
    find(options, name)?["value"].as_f64()
}

pub fn opt_bool(options: &[Value], name: &str) -> bool {
    find(options, name).is_some_and(|o| o["value"] == true)
}

/// The sub-command (option of type 1) and its own options.
pub fn subcommand(options: &[Value]) -> Option<(&str, &[Value])> {
    let o = options.iter().find(|o| o["type"] == 1)?;
    let inner = o["options"].as_array().map_or(&[][..], |a| &a[..]);
    Some((o["name"].as_str()?, inner))
}
