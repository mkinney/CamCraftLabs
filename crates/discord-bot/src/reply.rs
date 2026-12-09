//! Reply bodies and option readers for Discord interactions (JSON shapes from Discord's
//! public interaction documentation; our own code).

use serde_json::{Value, json};

/// Every answer about a machine or a program ends with this.
pub const ADVICE: &str = "Advice, not a guarantee; check your control's manual.";

/// Discord's limit for the text of one message.
pub const MAX_CHARS: usize = 2000;

/// A text answer. Ephemeral (only the caller sees it) unless `public`.
pub struct Reply {
    pub text: String,
    pub public: bool,
}

impl Reply {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            public: false,
        }
    }

    /// The same answer, posted to the channel when `public` is true.
    pub fn visible(mut self, public: bool) -> Self {
        self.public = public;
        self
    }

    /// The interaction response: type 4 (message), flag 64 (ephemeral) by default.
    pub fn to_json(&self) -> Value {
        let mut data = json!({ "content": clip(&self.text), "allowed_mentions": { "parse": [] } });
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
        json!({ "content": clip(&self.text), "allowed_mentions": { "parse": [] } })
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
    if text.chars().count() <= MAX_CHARS {
        return text.to_string();
    }
    const NOTE: &str = "\n... (cut: the answer was too long)";
    let keep: String = text.chars().take(MAX_CHARS - NOTE.len()).collect();
    let cut = keep.rfind('\n').unwrap_or(keep.len());
    format!("{}{NOTE}", &keep[..cut])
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
