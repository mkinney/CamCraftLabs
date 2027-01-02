//! A silicone mold that stands built in the design beside its part (CamCraftLabs#961), found by
//! the names that MoldCraft gives its pieces, so that one press of **Check part** checks the part
//! alone and then the mold round it. What it finds is said in plain lines for the panel.
//! Provenance: our own code; the names are those we saw in designs that MoldCraft made
//! (docs/moldability-moldcraft.md), none of its code or text.

use crate::text::{t, tf};
use serde_json::{Value, json};

/// How a body's name begins, in small letters, for each kind of piece.
const SILICONE: [&str; 1] = ["silicone"];
/// A clip of the silicone mold is rigid and no piece of the silicone.
const CLIP: &str = "clip";
const INSERTS: [&str; 1] = ["insert"];
/// The shell and the box: a support shell, a shell, the top and bottom of a mold box, a lid, a
/// floor, a door.
const SHELL: [&str; 6] = ["support", "shell", "mold", "lid", "floor", "door"];

/// The bodies of a design with a silicone mold in it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Built {
    pub silicone: Vec<String>,
    pub inserts: Vec<String>,
    pub shell: Vec<String>,
    /// Every other body: the part, when it is one.
    pub rest: Vec<String>,
}

/// True when `name` begins with one of the words `with`, as a whole word or its plural: "Mold box
/// top", "Silicone_1" and "Inserts" do, "Moldy gear" and "Doorstop" do not, so such a part is not
/// taken for a piece. A capital after a small letter begins a new word: "SiliconeA", "MoldTop".
fn begins(name: &str, with: &[&str]) -> bool {
    let mut last = false;
    let mut words = String::new();
    for c in name.trim().chars() {
        if last && c.is_uppercase() {
            words.push(' ');
        }
        last = c.is_lowercase();
        words.push(c);
    }
    let name = words.to_lowercase();
    let whole = |w: &&str| {
        let rest = name.strip_prefix(*w);
        let rest = rest.map(|r| r.strip_prefix('s').unwrap_or(r));
        rest.is_some_and(|r| !r.starts_with(char::is_alphabetic))
    };
    with.iter().any(whole)
}

/// Sorts `bodies` by their names. None when no body is silicone: the design has no built mold.
pub fn built(bodies: &[String]) -> Option<Built> {
    let mut out = Built::default();
    for name in bodies {
        let clip = name.to_lowercase().contains(CLIP);
        let list = if begins(name, &SILICONE) && !clip {
            &mut out.silicone
        } else if begins(name, &INSERTS) {
            &mut out.inserts
        } else if begins(name, &SHELL) || begins(name, &SILICONE) {
            &mut out.shell
        } else {
            &mut out.rest
        };
        list.push(name.clone());
    }
    (!out.silicone.is_empty()).then_some(out)
}

impl Built {
    /// The part: the one body that is no piece of the mold. The error says which bodies there are.
    pub fn part(&self) -> Result<&String, String> {
        match self.rest.as_slice() {
            [one] => Ok(one),
            rest => {
                let (n, names) = (rest.len(), listed(rest));
                Err(tf("mold.built.parts", &[("n", &n), ("names", &names)]))
            }
        }
    }

    /// The parameters of `check-mold` for these bodies.
    pub fn params(&self, part: &str) -> Value {
        json!({"master": part, "silicone": self.silicone, "inserts": self.inserts,
               "shell": self.shell})
    }

    /// Which body was taken for what.
    pub fn line(&self, part: &str) -> String {
        tf(
            "mold.built.bodies",
            &[
                ("part", &part),
                ("silicone", &listed(&self.silicone)),
                ("inserts", &listed(&self.inserts)),
                ("shell", &listed(&self.shell)),
            ],
        )
    }
}

fn listed(names: &[String]) -> String {
    match names.is_empty() {
        true => t("mold.built.none").into(),
        false => names.join(", "),
    }
}

/// What the reply of `check-mold` says, as lines for the panel: the thinnest silicone of each
/// piece, then each finding, or that nothing is wrong; for a mold that was not checked, why.
pub fn lines(reply: &Value) -> Vec<String> {
    let text = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).unwrap_or("").to_string();
    if reply.get("checked").and_then(Value::as_bool) != Some(true) {
        let (error, todo) = (text(reply, "error"), text(reply, "what_to_do"));
        return vec![tf(
            "mold.built.failed",
            &[("error", &error), ("todo", &todo)],
        )];
    }
    let list = |key: &str| {
        reply
            .get(key)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    };
    let mut out = Vec::new();
    for piece in list("silicone") {
        // A piece that does not lie on the part has no cavity: nothing of it was measured.
        if piece["cavity"].as_array().is_some_and(Vec::is_empty) {
            let name = text(&piece, "name");
            out.push(tf("mold.built.apart", &[("name", &name)]));
            continue;
        }
        if let Some(mm) = piece.pointer("/thinnest/mm").and_then(Value::as_f64) {
            let (name, mm) = (text(&piece, "name"), plugin_panel::mm(mm));
            out.push(tf("mold.built.thinnest", &[("name", &name), ("mm", &mm)]));
        }
    }
    let found = list("findings");
    if found.is_empty() {
        out.push(t("mold.built.ok").into());
    }
    for f in found {
        let named = [
            ("what", text(&f, "what")),
            ("measured", text(&f, "measured")),
            ("fix", text(&f, "fix")),
        ];
        let named: Vec<(&str, &dyn std::fmt::Display)> = named
            .iter()
            .map(|(k, v)| (*k, v as &dyn std::fmt::Display))
            .collect();
        out.push(tf("mold.built.finding", &named));
    }
    out
}
