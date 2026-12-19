//! The syntax of a pass/fail requirement line (CamCraftLabs#398): `score` and `setups` with a
//! comparison and a number, and `no` with a severity, a rule id or `findings`.
//! Provenance: our own syntax and code (the go/no-go idea of qsmits/go-no-go, Apache-2.0, ideas
//! only, no code copied).

use super::{EXAMPLE, MAX_LEN};
use crate::text::{field_error, t, tf};

/// A comparison of a number with a limit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Op {
    Ge,
    Gt,
    Le,
    Lt,
    Eq,
}

impl Op {
    fn parse(t: &str) -> Option<Op> {
        Some(match t {
            ">=" => Op::Ge,
            ">" => Op::Gt,
            "<=" => Op::Le,
            "<" => Op::Lt,
            "=" | "==" => Op::Eq,
            _ => return None,
        })
    }
    fn text(self) -> &'static str {
        match self {
            Op::Ge => ">=",
            Op::Gt => ">",
            Op::Le => "<=",
            Op::Lt => "<",
            Op::Eq => "=",
        }
    }
    /// Whether `x` compares so with `limit`.
    pub fn holds(self, x: f64, limit: f64) -> bool {
        match self {
            Op::Ge => x >= limit,
            Op::Gt => x > limit,
            Op::Le => x <= limit,
            Op::Lt => x < limit,
            Op::Eq => x == limit,
        }
    }
}

/// What a `no` term forbids.
#[derive(Debug, Clone, PartialEq)]
pub enum What {
    /// Any finding at all (`no findings`).
    Any,
    /// A finding of this severity, by the id of the shared findings form (`will_fail` for
    /// `no "cannot be made"`, `costly` for `no costly`).
    Severity(&'static str),
    /// A finding of this rule (`no MACH-STOCK`).
    Rule(String),
}

/// One term of the requirement.
#[derive(Debug, Clone, PartialEq)]
pub enum Clause {
    /// The score as the panel shows it, a whole number.
    Score(Op, f64),
    Setups(Op, f64),
    No(What),
}

impl Clause {
    /// The term in the requirement's own syntax.
    pub fn text(&self) -> String {
        let n = |x: &f64| crate::panel::mm(*x);
        match self {
            Clause::Score(op, x) => format!("score{}{}", op.text(), n(x)),
            Clause::Setups(op, x) => format!("setups{}{}", op.text(), n(x)),
            Clause::No(What::Any) => "no findings".into(),
            Clause::No(What::Severity("will_fail")) => "no \"cannot be made\"".into(),
            Clause::No(What::Severity(s)) => format!("no {s}"),
            Clause::No(What::Rule(id)) => format!("no {id}"),
        }
    }
}

/// A requirement: the line as written and its terms.
#[derive(Debug, Clone, PartialEq)]
pub struct Requirement {
    pub text: String,
    pub clauses: Vec<Clause>,
}

/// The words of a requirement line: words, quoted text and comparison signs. Commas and the word
/// `and` only separate terms.
fn tokens(text: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() || c == ',' {
            chars.next();
        } else if c == '"' {
            chars.next();
            let quoted: String = chars.by_ref().take_while(|&q| q != '"').collect();
            out.push(format!("\"{quoted}"));
        } else if "<>=".contains(c) {
            let mut op = String::new();
            while let Some(&o) = chars.peek().filter(|o| "<>=".contains(**o)) {
                op.push(o);
                chars.next();
            }
            out.push(op);
        } else if c.is_alphanumeric() || "_-.".contains(c) {
            let mut word = String::new();
            while let Some(&w) = chars
                .peek()
                .filter(|w| w.is_alphanumeric() || "_-.".contains(**w))
            {
                word.push(w);
                chars.next();
            }
            out.push(word);
        } else {
            return Err(tf(
                "error.requirement.character",
                &[("text", &c), ("example", &EXAMPLE)],
            ));
        }
    }
    Ok(out)
}

fn what(word: &str) -> Result<What, String> {
    let w = word.trim_start_matches('"').trim().to_lowercase();
    let w = w.split_whitespace().collect::<Vec<_>>().join(" ");
    Ok(match w.as_str() {
        "findings" | "finding" | "problems" => What::Any,
        "cannot be made"
        | "cannot be made as designed"
        | "will fail"
        | "will_fail"
        | "will-fail" => What::Severity("will_fail"),
        "unsafe" => What::Severity("unsafe"),
        "costly" => What::Severity("costly"),
        "note" | "notes" => What::Severity("note"),
        id if id.starts_with("mach-") => {
            let id = id.to_uppercase();
            let rules = machinability::rules::rules()?;
            if !rules.rules.contains_key(&id) {
                return Err(tf("error.requirement.rule", &[("rule", &id)]));
            }
            What::Rule(id)
        }
        _ => {
            return Err(tf("error.requirement.no", &[("text", &word)]));
        }
    })
}

fn number(word: Option<&String>, after: &str) -> Result<f64, String> {
    word.and_then(|w| w.parse::<f64>().ok())
        .filter(|x| x.is_finite() && *x >= 0.0)
        .ok_or_else(|| field_error(after, t("error.zero_or_more")))
}

/// Reads a requirement line; `Ok(None)` for a blank one.
pub fn parse(text: &str) -> Result<Option<Requirement>, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    if text.chars().count() > MAX_LEN {
        return Err(tf("error.requirement.long", &[("max", &MAX_LEN)]));
    }
    let words = tokens(text)?;
    let mut it = words.iter();
    let mut clauses = Vec::new();
    while let Some(word) = it.next() {
        let key = word.to_lowercase();
        let clause = match key.as_str() {
            "and" => continue,
            "score" | "setups" | "setup" => {
                let op = it.next().and_then(|o| Op::parse(o)).ok_or_else(|| {
                    field_error(
                        &key,
                        &tf("error.requirement.compare", &[("example", &EXAMPLE)]),
                    )
                })?;
                let x = number(it.next(), &key)?;
                if key == "score" {
                    Clause::Score(op, x)
                } else {
                    Clause::Setups(op, x)
                }
            }
            "no" => Clause::No(what(it.next().ok_or(t("error.requirement.no_what"))?)?),
            _ => {
                let w = word.trim_start_matches('"');
                return Err(tf(
                    "error.requirement.term",
                    &[("text", &w), ("example", &EXAMPLE)],
                ));
            }
        };
        clauses.push(clause);
    }
    Ok(Some(Requirement {
        text: text.to_string(),
        clauses,
    }))
}
