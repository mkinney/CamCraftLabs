//! Whether a part with a finding that says "cannot be made" can still be made, and by which way
//! (CamCraftLabs#1644). Each such finding needs a way that the shape allows; one without a way leaves the
//! answer open, and only a closed room is never made in one piece. The findings stay as they are.
//! Provenance: our own rules of order on our own geometry; that electrical discharge machining (EDM) works
//! on what conducts, and that its wire is fed through the part: Wikipedia, Electrical discharge machining,
//! sections Generalities and Wire EDM, read 2026-12-31.

use crate::analysis::{Analysis, analyze_on, applied};
use crate::bodies;
use crate::brep::{Brep, edge_dir};
use crate::checks::not_judged;
use crate::cornergeo;
use crate::geom::{Mesh, V, add, dot, scale, unit};
use crate::look::{GoOn, UNDERCUT, stops};
use crate::material::Material;
use crate::rotate::Rotation;
use crate::rules::{Hit, Weights, rules};
use crate::settings::{Settings, label, setups_text, six_axes};
use crate::stock::stands_tilted;
use crate::text::{t, tr};
use findings::{Finding, Severity};
use serde::{Deserialize, Serialize};

const CORNER: &str = "MACH-SHARP-CORNER";
const HOLD: &str = "MACH-HOLD";
const SHEET: &str = "MACH-SHEET-PART";
/// The block, the machine and a closed fold: no setup and no tool changes them, so the verdict stays.
const FIXED: [&str; 3] = ["MACH-STOCK", "MACH-TRAVEL", "MACH-CLOSED-FOLD"];
/// So many slanted axes are tried at once: the choice of the setups doubles with each direction.
const TILTS: usize = 3;
/// How far from the corner, in mm, the line runs that says where a wire or an electrode gets in: a ledge that is
/// wider than this stops it. All sharp corners of the stored parts get the same answer from 0.05 mm down to this.
const AT_CORNER: f64 = 1e-4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Costly, but possible: each finding that stops the part has a way.
    Possible,
    /// A way is missing, or was not looked for.
    NotKnown,
    /// A closed room in the part: no tool gets in from anywhere.
    NotInOnePiece,
    /// Not from this block, not on this machine, or not by milling.
    Impossible,
}

/// A way out of the ordinary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Way {
    /// The part is tilted, so that a slanted hole stands upright.
    Tilt,
    /// The corner goes right through the part, so a wire can cut it.
    WireEdm,
    /// The corner is open to one side, so an electrode can sink into it.
    SinkerEdm,
}

/// What is known of a part that has a finding which says "cannot be made".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Outlook {
    pub kind: Kind,
    /// The sides that need a setup each, on a 3-axis mill; empty when it is the top alone, or when the
    /// directions are those of a machine with more axes.
    pub setups: Vec<String>,
    pub ways: Vec<Way>,
    /// The titles of the rules with a finding for which no way was found.
    pub open: Vec<String>,
}

/// The outlook of a check with the directions of `s` and the findings `hits`; none when nothing stops the part.
pub(crate) fn of(
    (brep, mesh): (&Brep, &Mesh),
    s: &Settings,
    hits: &[Hit],
    material: &Material,
    setups: &[String],
) -> Option<Outlook> {
    let fails = |h: &&Hit| h.finding.severity == Severity::WillFail;
    hits.iter().find(fails)?;
    let rule = |h: &Hit| h.finding.rule_id.clone();
    let shut = hits.iter().filter(fails).filter(|h| rule(h) == UNDERCUT);
    let shut: Vec<usize> = shut.flat_map(|h| h.faces.clone()).collect();
    let mut out = Outlook {
        kind: Kind::Possible,
        setups: own_setups(s, setups),
        ways: Vec::new(),
        open: Vec::new(),
    };
    if !shut.is_empty() && bodies::rooms(brep).iter().any(|f| shut.contains(f)) {
        out.kind = Kind::NotInOnePiece;
        return Some(out);
    }
    if hits
        .iter()
        .any(|h| rule(h) == SHEET || FIXED.contains(&&rule(h)[..]))
    {
        out.kind = Kind::Impossible;
        return Some(out);
    }
    for h in hits
        .iter()
        .filter(|h| is_open(&rule(h), h.finding.severity))
    {
        let is_corner = rule(h) == CORNER;
        match corner(brep, mesh, h, material).filter(|_| is_corner) {
            Some(way) => out.ways.push(way),
            None => out.open.push(title(&h.finding)),
        }
    }
    out.ways.sort_unstable();
    out.ways.dedup();
    Some(out.judged())
}

/// A finding that needs a way. A place that a tool reaches only in part, a setup in which nothing holds the
/// part, and a hole that was not judged count too: "possible" is said of the whole part.
fn is_open(rule: &str, severity: Severity) -> bool {
    stops(severity) || [UNDERCUT, HOLD, not_judged::RULE].contains(&rule)
}

/// The title of the rule, which a finding's text starts with.
fn title(f: &Finding) -> String {
    crate::card::title(f).0.to_string()
}

/// The setups to name: on a mill with 3 axes, and not the top alone, which needs no word.
fn own_setups(s: &Settings, setups: &[String]) -> Vec<String> {
    let three = s.directions.iter().all(|d| six_axes().contains(d));
    let top = setups.len() == 1 && setups[0] == t("side.top");
    if three && !top {
        setups.to_vec()
    } else {
        Vec::new()
    }
}

/// The way to make a sharp inside corner that the tool leaves round. EDM cuts only what conducts: the metals of
/// the material list. A line beside the corner says where the wire or the electrode gets in. The
/// corner runs along a tool direction (corners.rs), and `within` leaves only those in which the part fits.
fn corner(brep: &Brep, mesh: &Mesh, h: &Hit, material: &Material) -> Option<Way> {
    if !["P", "M", "K", "N", "S"].contains(&&material.group[..]) {
        return None;
    }
    let edge = brep
        .edges
        .iter()
        .find(|e| e.mid == h.at && e.faces == h.faces)?;
    let [na, nb] = cornergeo::walls(brep, edge)?.map(|w| w.normal);
    let beside = add(h.at, scale(unit(add(na, nb)), AT_CORNER));
    let d = edge_dir(edge);
    match [d, scale(d, -1.0)].map(|to| mesh.blocked(beside, to)) {
        [false, false] => Some(Way::WireEdm),
        [true, true] => None,
        _ => Some(Way::SinkerEdm),
    }
}

/// The outlook `found` of a check with the directions of `s`, when it says "possible" with a machine travel: a
/// tilted part that is over the travel gives no setup. MACH-TRAVEL asks a tilted part only whether it fits in
/// some orientation (stock.rs), so the check runs once more with the directions in which it does stand.
pub(crate) fn within(
    found: Option<Outlook>,
    (file, brep, mesh): (&str, &Brep, &Mesh),
    s: &Settings,
    travel: Option<V>,
) -> Result<Option<Outlook>, String> {
    let (Some(o), Some(t)) = (&found, travel) else {
        return Ok(found);
    };
    let mut own = s.clone();
    own.directions.retain(|d| stands_tilted(brep, *d, t));
    if o.kind != Kind::Possible || own.directions.len() == s.directions.len() {
        return Ok(found);
    }
    if own.directions.is_empty() {
        let open = vec![crate::scoring::title(&rules()?, "MACH-TRAVEL")];
        let none = Outlook { open, ..o.clone() };
        return Ok(Some(none.judged()));
    }
    let to = analyze_on(file, brep, mesh, None, &own)?;
    let there = there(&to, s, &to.setup_directions);
    // Nothing stops the part from there: then the ways that were found stand.
    let is_same = there.kind == Kind::Possible && to.outlook.is_none();
    Ok(if is_same { found } else { Some(there) })
}

/// The outlook of a part that is made as the check `to` has it, with a setup from each of `sides`. They are not
/// the setups that the check counts: it leaves out a side that only a corner needs.
pub(crate) fn there(to: &Analysis, s: &Settings, sides: &[String]) -> Outlook {
    let found = to.report.findings.iter();
    let open = found.filter(|f| is_open(&f.rule_id, f.severity));
    let mut out = to.outlook.clone().unwrap_or_else(|| Outlook {
        kind: Kind::Possible,
        setups: Vec::new(),
        ways: Vec::new(),
        open: open.map(title).collect(),
    });
    out.setups = own_setups(s, sides);
    out.judged()
}

/// The hint with a tilted setup for each slanted hole that stays out of reach from the six sides: the check runs
/// more with the axes of these holes beside the sides, and then with the setups that it takes alone. It counts
/// only when they leave nothing open. A direction in which the part, as it stands tilted, is over the machine
/// travel is not tried.
pub(crate) fn tilted(
    (file, brep): (&str, &Brep),
    s: &Settings,
    hint: &Rotation,
    go_on: &GoOn,
) -> Result<Option<Outlook>, String> {
    let is_open = (hint.outlook.as_ref()).is_some_and(|o| o.kind == Kind::NotKnown);
    let mut axes: Vec<V> = Vec::new();
    for f in hint.faces.iter().filter_map(|f| brep.faces.get(*f)) {
        let Some(axis) = f.axis.filter(|_| f.kind == "cylinder").map(unit) else {
            continue;
        };
        let known = |d: &V| dot(*d, axis).abs() > 0.9999;
        if !six_axes().iter().any(known) && !axes.iter().any(known) {
            axes.push(axis);
        }
    }
    let travel = applied(s)?.0.travel;
    let stands = |d: &V| travel.is_none_or(|t| stands_tilted(brep, *d, t));
    axes.retain(stands);
    if !is_open || axes.is_empty() || axes.len() > TILTS || !go_on(0.95) {
        return Ok(None);
    }
    let mut own = s.clone();
    own.directions = six_axes();
    own.directions
        .extend(axes.iter().flat_map(|a| [*a, scale(*a, -1.0)]));
    own.directions.retain(stands);
    let sides = crate::analysis::analyze(file, brep, &own)?.setup_directions;
    own.directions.retain(|d| sides.contains(&label(*d)));
    let to = crate::analysis::analyze(file, brep, &own)?;
    let mut out = there(&to, s, &sides);
    out.ways.insert(0, Way::Tilt);
    Ok(Some(out).filter(|o| o.kind == Kind::Possible))
}

/// Puts what the other sides give, the outlook of the hint (rotate.rs), in the verdict and the score of `a`.
/// A closed room stays one.
pub fn settle(a: &mut Analysis, there: Option<&Outlook>) -> Result<(), String> {
    let is_room = |o: &Outlook| o.kind == Kind::NotInOnePiece;
    let (Some(there), false) = (there, a.outlook.as_ref().is_some_and(is_room)) else {
        return Ok(());
    };
    let points: f64 = a.deductions.iter().map(|d| d.points).sum();
    let w = rules()?.weights;
    let is_sheet = a.report.findings.iter().any(|f| f.rule_id == SHEET);
    a.score = there.cap(&w).min((100.0 - points).max(0.0));
    if is_sheet {
        a.score = a.score.min(w.sheet_score_cap);
    }
    a.verdict = crate::verdict::verdict(Some(there), is_sheet, a.score);
    a.outlook = Some(there.clone());
    Ok(())
}

impl Outlook {
    /// Possible only when nothing is open; each rule is named once.
    fn judged(mut self) -> Outlook {
        let mut seen = Vec::new();
        self.open.retain(|x| {
            let is_new = !seen.contains(x);
            seen.push(x.clone());
            is_new
        });
        if self.kind == Kind::Possible && !self.open.is_empty() {
            self.kind = Kind::NotKnown;
        }
        self
    }

    /// The highest score of such a part.
    pub(crate) fn cap(&self, w: &Weights) -> f64 {
        match self.kind {
            Kind::Possible => w.possible_score_cap,
            _ => w.impossible_score_cap,
        }
    }

    /// The verdict of the part, in words.
    pub(crate) fn text(&self) -> String {
        match self.kind {
            Kind::Impossible => t("verdict.impossible").into(),
            Kind::NotInOnePiece => t("verdict.one_piece").into(),
            Kind::NotKnown => tr!("verdict.not_known", rules = self.open.join(", ")),
            Kind::Possible => {
                let setups = setups_text(&self.setups);
                let setups = match self.setups.len() {
                    0 => None,
                    1 => Some(setups),
                    _ => Some(tr!("verdict.axes", setups = setups)),
                };
                let ways = self.ways.iter().map(|w| match w {
                    Way::Tilt => t("verdict.tilt").to_string(),
                    Way::WireEdm => t("verdict.wire").into(),
                    Way::SinkerEdm => t("verdict.sinker").into(),
                });
                let all: Vec<String> = setups.into_iter().chain(ways).collect();
                tr!("verdict.costly", ways = all.join("; "))
            }
        }
    }
}
