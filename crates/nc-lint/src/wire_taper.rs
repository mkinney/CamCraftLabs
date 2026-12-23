//! The wire EDM taper check (CamCraftLabs#1086): the largest programmed taper angle against the
//! limit of one machine, with the setup that is fitted and the part thickness. Provenance: the
//! limits of `machines/wire-edm/` and the word meanings of `data/ncfacts`, each with its page.
//!
//! The control's own range is not the limit: a ROBOFIL accepts 45 deg, and a ROBOFIL 240 as
//! delivered cuts under 10 deg. What the inputs or the sources do not settle is said, never
//! passed in silence.

mod inputs;
mod limit;
mod shared;
mod words;

pub use inputs::{Inputs, Machine, length};
pub use limit::{Cited, Setup, Verdict, judge, setups};
pub use words::{Angle, AngleWord, OpenKind, OpenPlace, Scan, scan};

/// The rule id of every result of this check.
pub const RULE: &str = "WIRE-TAPER";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// The angle is over the machine's limit: the run fails.
    Error,
    /// The check was asked for and could not be completed.
    Warning,
    /// The check was not asked for.
    Note,
}

/// One result of the check.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub level: Level,
    pub line: Option<usize>,
    pub block: Option<String>,
    pub message: String,
    /// The programmed angle and the limit, when the angle is over it.
    pub measured: Option<(String, String)>,
    /// The document and printed page, or the file of this repository that says it.
    pub source: String,
}

/// The results for one program.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Report {
    pub items: Vec<Item>,
    /// One sentence when an angle was compared and is within the limit, or there is no taper.
    pub summary: Option<String>,
}

impl Report {
    fn only(level: Level, message: String, source: &str) -> Report {
        let mut r = Report::default();
        r.add(level, None, message, source);
        r
    }

    fn add(&mut self, level: Level, at: Option<(usize, &str)>, message: String, source: &str) {
        self.items.push(Item {
            level,
            line: at.map(|a| a.0),
            block: at.map(|a| a.1.to_string()),
            message,
            measured: None,
            source: source.to_string(),
        });
    }
}

/// Checks a program. With an input missing, the only result is a note that says which.
pub fn check(program: &str, inputs: &Inputs) -> Report {
    let (Some(machine), Some(thickness), Some(setup)) =
        (&inputs.machine, inputs.thickness, &inputs.setup)
    else {
        let text = format!("taper check skipped: it needs {}", inputs.missing());
        return Report::only(Level::Note, text, "docs/wire-taper-check.md");
    };
    let m = &machine.limits;
    let file = format!("machines/wire-edm/{}.toml", machine.id);
    let Some(word) = m.taper_word else {
        let text = format!(
            "taper not checked: no source says how a program gives the taper angle on the {}",
            m.model
        );
        return Report::only(Level::Warning, text, &file);
    };
    let scan = scan(program, word);
    let job = format!("{} with setup `{}`", m.model, setup.name());
    let judge = |deg| judge(m, setup, thickness, deg);
    let mut out = Report::default();
    if let Some((w, deg)) = largest(&scan, |a| matches!(a, Angle::Deg(_))) {
        let at = Some((w.line, w.block.as_str()));
        match judge(deg) {
            Verdict::Over(l) => {
                let text = format!(
                    "taper `{}` is {deg} deg; for a part {thickness} {} thick, the limit of the {job} is {}",
                    w.raw, m.units, l.text
                );
                out.add(Level::Error, at, text, &l.source);
                if let Some(i) = out.items.last_mut() {
                    i.measured = Some((format!("{deg} deg"), l.text));
                }
            }
            Verdict::Within(l) => out.summary = Some(within(w, &job, &l)),
            Verdict::Unknown(why) => {
                let text = format!("taper `{}` not checked on the {job}: {why}", w.raw);
                out.add(Level::Warning, at, text, &file);
            }
        }
    }
    if let Some((w, deg)) = largest(&scan, |a| matches!(a, Angle::AtMost(_))) {
        // Within the limit as whole degrees is within it at every smaller scale too.
        let why = match judge(deg) {
            Verdict::Within(l) => {
                if out.items.is_empty() && out.summary.is_none() {
                    out.summary = Some(within(w, &job, &l));
                }
                None
            }
            Verdict::Over(l) => Some(format!(
                "it has no decimal point, so its scale is not known; as whole degrees it is over the limit, {} ({})",
                l.text, l.source
            )),
            Verdict::Unknown(why) => Some(why),
        };
        if let Some(why) = why {
            let text = format!("taper `{}` not checked on the {job}: {why}", w.raw);
            out.add(Level::Warning, Some((w.line, &w.block)), text, &file);
        }
    }
    let unread = scan.angles.iter().find(|w| w.angle == Angle::Unread);
    if let Some(w) = unread {
        let text = format!(
            "taper not checked here: {} (a variable, an expression or a macro argument)",
            w.raw
        );
        out.add(Level::Warning, Some((w.line, &w.block)), text, &file);
    }
    let tapered = unread.is_some() || largest(&scan, |_| true).is_some();
    open_places(&mut out, &scan, tapered, &file);
    if !tapered && out.items.is_empty() {
        out.summary = Some(format!(
            "no taper angle ({} word) in the program, so there is nothing to compare on the {}",
            word.letter(),
            m.model
        ));
    }
    out
}

/// The first place of each kind where the wire leans in a way that no angle word gives.
fn open_places(out: &mut Report, scan: &Scan, tapered: bool, file: &str) {
    let first = |kind| scan.open.iter().find(|p| p.kind == kind);
    if let Some(p) = first(OpenKind::UpperGuide) {
        let text = "taper not checked here: the upper guide moves on its own, and the program does not give its lean as an angle";
        let at = Some((p.line, p.block.as_str()));
        out.add(Level::Warning, at, text.into(), file);
    }
    if let Some(p) = first(OpenKind::Slug) {
        let text = "taper not checked here: G48 and G49 lean the wire to cut the attachment of the slug, and this check does not read how far";
        let source = "Charmilles ROBOFIL 190/290P/310P/510P NC manual 205 952 110, part 2/3, PDF pp. 120 and 122";
        let at = Some((p.line, p.block.as_str()));
        out.add(Level::Warning, at, text.into(), source);
    }
    // With no angle there is no taper for the corner to add to.
    if let Some(p) = first(OpenKind::Corner).filter(|_| tapered) {
        let text = "taper not checked in the corners: G29 and G30 tilt the wire more in a corner than the programmed angle";
        let source =
            "Charmilles ROBOFIL 190/290P/310P/510P NC manual 205 952 110, part 2, p. 7.2.9";
        let at = Some((p.line, p.block.as_str()));
        out.add(Level::Warning, at, text.into(), source);
    }
}

fn within(w: &AngleWord, job: &str, l: &Cited) -> String {
    format!(
        "the largest programmed taper that could be compared, `{}` on line {}, is within the limit of the {job}: {} ({})",
        w.raw, w.line, l.text, l.source
    )
}

/// The word with the largest angle over zero among those that `pick` takes; the first of equals.
fn largest(scan: &Scan, pick: impl Fn(&Angle) -> bool) -> Option<(&AngleWord, f64)> {
    let mut best: Option<(&AngleWord, f64)> = None;
    for w in scan.angles.iter().filter(|w| pick(&w.angle)) {
        if let Angle::Deg(d) | Angle::AtMost(d) = w.angle
            && d > best.map_or(0.0, |b| b.1)
        {
            best = Some((w, d));
        }
    }
    best
}
