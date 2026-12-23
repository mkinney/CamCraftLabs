//! The largest taper angle of a machine for one setup and one part thickness
//! (CamCraftLabs#1086). Provenance: the values and pages of `machines/wire-edm/`; the formula is
//! the one of the Sodick manuals (docs/decisions/590-wedm-limits-sources.md, section 2).

use crate::wire_limits::{TaperLimit, WireMachine};

/// Room for the rounding of a computed angle or a converted length.
const EPS: f64 = 1e-9;

/// The guides, nozzle or kit that is fitted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Setup {
    /// The machine as delivered: `taper.standard`.
    Standard,
    /// A `setup` text of `taper.other`, in full.
    Other(String),
}

impl Setup {
    /// The setup that `text` names: `standard`, or the first words of a setup in the machine's
    /// file. A text that names none, or more than one, is an error that lists them: a wrong
    /// guess here would pass a program that the machine cannot cut.
    pub fn find(m: &WireMachine, text: &str) -> Result<Setup, String> {
        let want = text.trim().to_lowercase();
        if want == "standard" {
            return Ok(Setup::Standard);
        }
        let names = setups(m);
        let starts = |s: &str| {
            s.to_lowercase()
                .strip_prefix(&want)
                .is_some_and(|rest| !rest.starts_with(char::is_alphanumeric))
        };
        let hits: Vec<&String> = names.iter().filter(|s| starts(s)).collect();
        if let [one] = hits.as_slice()
            && !want.is_empty()
        {
            return Ok(Setup::Other((*one).clone()));
        }
        let others: String = names
            .iter()
            .map(|s| format!(", or the first words of `{s}`"))
            .collect();
        Err(format!(
            "setup `{text}` does not name one setup of the {}; give `standard` (the machine as delivered){others}",
            m.model
        ))
    }

    pub fn name(&self) -> &str {
        match self {
            Setup::Standard => "standard, as delivered",
            Setup::Other(s) => s,
        }
    }
}

/// The named setups of a machine, each once, in the order of its file.
pub fn setups(m: &WireMachine) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for s in m.taper.other.iter().filter_map(|l| l.setup.as_ref()) {
        if !out.contains(s) {
            out.push(s.clone());
        }
    }
    out
}

/// A limit with the page it comes from.
#[derive(Debug, Clone, PartialEq)]
pub struct Cited {
    pub deg: f64,
    /// Only a smaller angle holds.
    pub below: bool,
    /// The limit in words, for example `30 deg at a part height of 87 mm`.
    pub text: String,
    /// Document, edition and printed page.
    pub source: String,
}

impl Cited {
    fn allows(&self, deg: f64) -> bool {
        deg < self.deg || (!self.below && deg <= self.deg + EPS)
    }
}

/// What the machine's file says about one angle.
#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    Over(Cited),
    Within(Cited),
    /// The file does not settle it, and why.
    Unknown(String),
}

/// Judges an angle (degrees either way from vertical) at a part thickness in the file's unit.
pub fn judge(m: &WireMachine, setup: &Setup, thickness: f64, deg: f64) -> Verdict {
    let entries: Vec<&TaperLimit> = match setup {
        Setup::Standard => m.taper.standard.iter().collect(),
        Setup::Other(s) => {
            let same = |l: &&TaperLimit| l.setup.as_ref() == Some(s);
            m.taper.other.iter().filter(same).collect()
        }
    };
    let mut limits = Vec::new();
    let mut open = Vec::new();
    // A thicker part takes less angle, so an entry holds up to its own part height.
    let fits = |l: &&&TaperLimit| l.height.is_none_or(|h| thickness <= h + EPS);
    if let Some(l) = max_by(entries.iter().filter(fits), |l| l.deg) {
        limits.push(cited(m, l));
    } else if let Some(l) = max_by(entries.iter(), |l| l.height.unwrap_or(0.0)) {
        let last = cited(m, l);
        open.push(format!(
            "no limit known at a part thickness of {thickness} {}: the source stops at {}",
            m.units, last.text
        ));
        limits.push(last);
    } else {
        let why = m.taper.standard_no_source.as_deref().unwrap_or("");
        open.push(format!("no limit known for this model and setup ({why})"));
    }
    formula(m, thickness, &mut limits, &mut open);
    if let Some(h) = m.max_part_height.as_ref()
        && thickness > h.value + EPS
    {
        open.push(format!(
            "the part is thicker than the {} {} that this machine takes ({})",
            h.value,
            m.units,
            source(m, &h.doc, &h.page)
        ));
    }
    match max_by(limits.iter(), |l| -l.deg) {
        Some(l) if !l.allows(deg) => Verdict::Over(l.clone()),
        Some(l) if open.is_empty() => Verdict::Within(l.clone()),
        _ => Verdict::Unknown(open.join("; ")),
    }
}

/// The limit by part thickness: atan(U travel each way / (thickness + offset)).
fn formula(m: &WireMachine, thickness: f64, limits: &mut Vec<Cited>, open: &mut Vec<String>) {
    let Some(f) = &m.taper.formula else { return };
    let at = source(m, &f.doc, &f.page);
    let Some(stroke) = m.travel.u.stroke() else {
        open.push(format!(
            "no limit known at this part thickness: it follows from the U travel ({at}), and no source gives the U travel of this model"
        ));
        return;
    };
    let each_way = stroke / 2.0;
    let deg = (each_way / (thickness + f.offset)).atan().to_degrees();
    limits.push(Cited {
        deg,
        below: false,
        text: format!(
            "{deg:.2} deg, from atan({each_way} / ({thickness} + {})) in {}",
            f.offset, m.units
        ),
        source: at,
    });
}

fn cited(m: &WireMachine, l: &TaperLimit) -> Cited {
    let under = if l.below { "under " } else { "" };
    let height = l.height.map_or(String::new(), |h| {
        format!(" at a part height of {h} {}", m.units)
    });
    Cited {
        deg: l.deg,
        below: l.below,
        text: format!("{under}{} deg{height}", l.deg),
        source: source(m, &l.doc, &l.page),
    }
}

fn source(m: &WireMachine, doc: &str, page: &str) -> String {
    let (title, edition) = match m.documents.get(doc) {
        Some(d) => (d.title.as_str(), d.edition.as_deref()),
        None => (doc, None),
    };
    let edition = edition.map_or(String::new(), |e| format!(", {e}"));
    format!("{title}{edition}, p. {page}")
}

fn max_by<T>(items: impl Iterator<Item = T>, key: impl Fn(&T) -> f64) -> Option<T> {
    items.max_by(|a, b| key(a).total_cmp(&key(b)))
}
