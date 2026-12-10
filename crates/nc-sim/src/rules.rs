//! Rules of one control, read from ncfacts (control facts with document and page).
//! Provenance: our own reading of the fact files in `data/ncfacts/`; no manual text.
//!
//! A code that the facts do not mention is `Unknown`: the simulator reports
//! "not simulated" for it and never guesses.

use std::collections::BTreeMap;

use ncfacts::{Fact, FactSet};

use crate::motion_facts::MotionFacts;

/// Where a rule comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cite {
    pub document: String,
    pub page: u32,
    /// `control/subject/predicate`.
    pub fact: String,
}

impl Cite {
    pub(crate) fn of(f: &Fact) -> Cite {
        Cite {
            document: f.source.clone(),
            page: f.pdf_page,
            fact: format!("{}/{}/{}", f.control, f.subject, f.predicate),
        }
    }
}

/// A G or M code as letter and number times ten (`G91.1` is `('G', 911)`).
pub type Code = (char, i64);

/// Whether the control accepts a code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Support {
    /// The facts describe the code, and none says it is unsupported.
    Documented(Cite),
    /// A fact says the control does not support the code on this machine kind.
    Unsupported(Cite),
    /// The facts disagree (one says supported, one says not): not simulated.
    Conflict(Cite, Cite),
    /// No fact mentions the code: not simulated.
    Unknown,
}

/// A word that a code needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Need {
    Letter(char),
    AnyAxis,
}

/// Limits that the facts state (each with its citation).
#[derive(Debug, Clone, Default)]
pub struct Limits {
    pub line_chars: Option<(usize, Cite)>,
    pub m_words: Option<(usize, Cite)>,
    pub program_lines: Option<(usize, Cite)>,
    pub tool_max: Option<(i64, Cite)>,
    pub work_offset_max: Option<(i64, Cite)>,
}

/// The rules of one control for one machine kind.
#[derive(Debug, Clone, Default)]
pub struct Rules {
    pub control: String,
    pub kind: String,
    pub support: BTreeMap<Code, Support>,
    pub group: BTreeMap<Code, (u32, Cite)>,
    pub needs: BTreeMap<Code, Vec<(Need, Cite)>>,
    /// `alarm_if` texts by code, kept for the checks that the interpreter implements.
    pub alarms: BTreeMap<Code, Vec<(String, Cite)>>,
    pub limits: Limits,
    /// Dwell units and path modes, for the cycle time.
    pub motion: MotionFacts,
}

/// Parses the leading `G12.3` / `M6` of a subject (`G10 L2` gives `G10`).
pub fn code_of(subject: &str) -> Option<Code> {
    let mut chars = subject.trim().chars();
    let letter = chars.next()?.to_ascii_uppercase();
    if letter != 'G' && letter != 'M' {
        return None;
    }
    let rest: String = chars
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let n: f64 = rest.parse().ok()?;
    Some((letter, (n * 10.0).round() as i64))
}

fn first_int(s: &str) -> Option<i64> {
    let digits: String = s
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit() || *c == ',')
        .filter(|c| *c != ',')
        .collect();
    digits.parse().ok()
}

/// `Group 7 (Cutter compensation)` gives 7; `M Group 4` gives 4.
fn group_number(object: &str) -> Option<u32> {
    let at = object.find("Group")?;
    first_int(&object[at..]).and_then(|n| u32::try_from(n).ok())
}

fn needs_of(object: &str) -> Vec<Need> {
    let o = object.trim();
    if o.starts_with("at least one axis word") {
        return vec![Need::AnyAxis];
    }
    // Only plain lists of letters (`Q, R`, `P`) are read; free text is not simulated.
    let parts: Vec<&str> = o.split([',', ' ']).filter(|s| !s.is_empty()).collect();
    if !parts.is_empty()
        && parts
            .iter()
            .all(|p| p.len() == 1 && p.chars().all(|c| c.is_ascii_uppercase()))
    {
        return parts
            .iter()
            .filter_map(|p| p.chars().next().map(Need::Letter))
            .collect();
    }
    Vec::new()
}

/// What a `note` fact says about support on `kind`: `Some(true)` supported,
/// `Some(false)` not supported, `None` it says nothing about support.
fn note_support(object: &str, kind: &str) -> Option<bool> {
    let o = object.trim().to_ascii_lowercase();
    if o.starts_with("not supported") || o.starts_with("not used or supported") {
        // "not supported on lathe" says nothing about a mill.
        let on = o.strip_prefix("not supported on ").unwrap_or("");
        return if on.is_empty() || on.starts_with(kind) || on.contains(&format!("{kind}/")) {
            Some(false)
        } else {
            None
        };
    }
    if let Some(list) = o.strip_prefix("supported on ") {
        let list = list.trim_end_matches(" in table");
        return Some(list.split([',', ' ']).any(|w| w == kind));
    }
    None
}

impl Rules {
    /// Builds the rules of `control` for machine kind `kind` (`mill`).
    /// Facts with another qualifier (for example `lathe`) are not read.
    pub fn from_facts(facts: &FactSet, control: &str, kind: &str) -> Rules {
        let mut r = Rules {
            control: control.to_string(),
            kind: kind.to_string(),
            ..Rules::default()
        };
        let mut yes: BTreeMap<Code, Cite> = BTreeMap::new();
        let mut no: BTreeMap<Code, Cite> = BTreeMap::new();
        let mut described: BTreeMap<Code, Cite> = BTreeMap::new();
        for f in facts.by_control(control) {
            if !f.qualifier.is_empty() && f.qualifier != kind {
                continue;
            }
            r.read_limit(f);
            let Some(code) = code_of(&f.subject) else {
                continue;
            };
            let cite = Cite::of(f);
            described.entry(code).or_insert_with(|| cite.clone());
            match f.predicate.as_str() {
                "note" => match note_support(&f.object, kind) {
                    Some(true) => {
                        yes.entry(code).or_insert(cite);
                    }
                    Some(false) => {
                        no.entry(code).or_insert(cite);
                    }
                    None => {}
                },
                "in_modal_group" => {
                    if let Some(g) = group_number(&f.object) {
                        r.group.entry(code).or_insert((g, cite));
                    }
                }
                "requires_word" => {
                    for n in needs_of(&f.object) {
                        r.needs.entry(code).or_default().push((n, cite.clone()));
                    }
                }
                "alarm_if" => {
                    r.alarms
                        .entry(code)
                        .or_default()
                        .push((f.object.to_ascii_lowercase(), cite));
                }
                _ => {}
            }
        }
        for (code, cite) in described {
            let s = match (yes.get(&code), no.get(&code)) {
                (Some(y), Some(n)) => Support::Conflict(y.clone(), n.clone()),
                (None, Some(n)) => Support::Unsupported(n.clone()),
                _ => Support::Documented(cite),
            };
            r.support.insert(code, s);
        }
        r.motion = MotionFacts::read(
            facts
                .by_control(control)
                .filter(|f| f.qualifier.is_empty() || f.qualifier == kind),
        );
        r
    }

    /// What the facts say about a code.
    pub fn support_of(&self, code: Code) -> &Support {
        self.support.get(&code).unwrap_or(&Support::Unknown)
    }

    /// The alarm texts of a code that contain `needle`, with their citation.
    pub fn alarm(&self, code: Code, needle: &str) -> Option<&Cite> {
        self.alarms
            .get(&code)?
            .iter()
            .find(|(t, _)| t.contains(needle))
            .map(|(_, c)| c)
    }

    fn read_limit(&mut self, f: &Fact) {
        if f.predicate != "limit" {
            return;
        }
        let cite = Cite::of(f);
        let o = f.object.as_str();
        let n = first_int(o);
        match (f.subject.as_str(), n) {
            ("block-format", Some(n)) if o.contains("characters") => {
                self.limits.line_chars = Some((n as usize, cite));
            }
            ("block-format", Some(n)) if o.contains("M words") => {
                // "0 to 4 M words per block": the largest number is the limit.
                let max = o
                    .split(|c: char| !c.is_ascii_digit())
                    .filter_map(|s| s.parse::<usize>().ok())
                    .max()
                    .unwrap_or(n as usize);
                self.limits.m_words = Some((max, cite));
            }
            ("program", Some(n)) if o.contains("lines") => {
                self.limits.program_lines = Some((n as usize, cite));
            }
            ("T", _) if o.contains(" to ") => {
                let max = o
                    .split(|c: char| !c.is_ascii_digit())
                    .filter_map(|s| s.parse::<i64>().ok())
                    .max();
                self.limits.tool_max = max.map(|m| (m, cite));
            }
            ("#<_work_offset_number>", _) | ("work-offsets", _) => {
                let max = o
                    .split(|c: char| !c.is_ascii_digit())
                    .filter_map(|s| s.parse::<i64>().ok())
                    .max();
                self.limits.work_offset_max = max.map(|m| (m, cite));
            }
            _ => {}
        }
    }
}
