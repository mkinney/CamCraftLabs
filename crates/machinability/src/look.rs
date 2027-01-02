//! One part looked at from many sides (CamCraftLabs#1642): what its checks have in common is worked out
//! once, and a quick look says which sides cannot help, so that the whole check runs only for the others.
//! The quick look asks the check's own functions for the reach, the sharp corners, the hold and what stops
//! the part from every side; there is no second way to count them.
//! Provenance: our own order of work.

use crate::access::{self, Access, Touch};
use crate::analysis::{Analysis, analyze_on, applied, mesh_of};
use crate::brep::Brep;
use crate::corners;
use crate::geom::{Mesh, V};
use crate::hold;
use crate::plan;
use crate::rules::{Hit, Rules, rules};
use crate::settings::{Settings, six_axes};
use crate::sheet::{self, Fold};
use crate::small;
use crate::stock;
use crate::text::{language, t, with_language};
use crate::walls::{Floor, pocket_floors};
use findings::Severity;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

pub(crate) const UNDERCUT: &str = "MACH-UNDERCUT";

/// So many sets of sides are looked at together: one where there are no threads.
pub(crate) const AT_ONCE: usize = if cfg!(target_arch = "wasm32") { 1 } else { 6 };

/// Asked before each check, and before the quick look from each set of sides, with the share of the work
/// that is done (0 to 1): whether to go on. A clock, a progress bar or a cancel button stands behind it.
pub type GoOn<'a> = dyn Fn(f64) -> bool + Sync + 'a;

/// About so many whole checks are the most that a part takes: for the share of the work that is done.
const MOST: f64 = 12.0;

pub(crate) fn stops(s: Severity) -> bool {
    matches!(s, Severity::WillFail | Severity::Unsafe)
}

fn is_stop(all: &[Hit]) -> bool {
    all.iter().any(|h| stops(h.finding.severity))
}

/// The faces that a tool does not reach, as findings, and what explains the others.
pub(crate) struct Open {
    pub undercuts: Vec<Hit>,
    pub small: Vec<Hit>,
    pub folds: Vec<Fold>,
}

/// The undercuts without the faces that another finding explains. A tool cannot get beside the walls of a
/// feature that is narrower than the tool: the small feature finding says it. No tool enters the gap of a
/// closed fold (the inside of a hem): its walls and the fold are MACH-CLOSED-FOLD's (CamCraftLabs#314).
/// `floors` are the [`pocket_floors`] of the part.
pub(crate) fn open(
    rules: &Rules,
    brep: &Brep,
    floors: &[Floor],
    acc: &Access,
    s: &Settings,
) -> Open {
    let small = small::check(rules, floors, s);
    let folds = sheet::folds(brep, s);
    let mut undercuts = access::undercuts(rules, brep, acc, s);
    let in_small = |f: &usize| small.iter().any(|h| h.faces.contains(f));
    let in_fold = |f: &usize| folds.iter().any(|x| x.faces.contains(f));
    undercuts.retain(|h| !h.faces.iter().all(in_small) && !h.faces.iter().all(in_fold));
    Open {
        undercuts,
        small,
        folds,
    }
}

/// What a quick look from some sides says.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Glance {
    /// The faces out of reach, in whole or in part: the same as the whole check finds.
    pub open: Vec<usize>,
    /// One of them is wholly out of reach, so the part cannot be made from there.
    pub blocked: bool,
    /// Something else is known to stop the part from there: a sharp corner, no way to hold it in any
    /// setup, or what no side changes.
    pub stopped: bool,
}

/// Some sides, what a quick look says of them, and the whole check once it ran.
pub(crate) struct Way {
    pub sides: Vec<V>,
    pub glance: Glance,
    pub check: Option<Analysis>,
}

pub(crate) struct Look<'a> {
    file: &'a str,
    brep: &'a Brep,
    settings: &'a Settings,
    /// The settings as the check uses them.
    applied: Settings,
    rules: Rules,
    mesh: Mesh,
    touch: Touch,
    /// A closed fold, or a part larger than its stock block, stops the part from every side.
    pub never: bool,
    go_on: &'a GoOn<'a>,
    done: AtomicUsize,
    ended: AtomicBool,
}

impl<'a> Look<'a> {
    pub fn new(
        file: &'a str,
        brep: &'a Brep,
        settings: &'a Settings,
        go_on: &'a GoOn<'a>,
    ) -> Result<Look<'a>, String> {
        let mesh = mesh_of(file, brep)?;
        let mut applied = applied(settings)?.0;
        applied.directions = six_axes();
        let rules = rules()?;
        let mut never = sheet::fold_hits(&rules, brep, &sheet::folds(brep, &applied), &applied);
        let size = stock::check(&rules, brep, &applied).into_iter();
        never.extend(size.filter(|h| h.finding.rule_id == "MACH-STOCK"));
        Ok(Look {
            touch: access::touches(brep, &mesh, &applied),
            never: is_stop(&never),
            rules,
            file,
            brep,
            settings,
            applied,
            mesh,
            go_on,
            done: AtomicUsize::new(0),
            ended: AtomicBool::new(false),
        })
    }

    pub fn settings(&self) -> &Settings {
        self.settings
    }

    /// Whether `go_on` said no: some of what was asked for was not checked.
    pub fn has_ended(&self) -> bool {
        self.ended.load(Ordering::Relaxed)
    }

    fn goes_on(&self) -> bool {
        let share = self.done.load(Ordering::Relaxed) as f64 / MOST;
        if !self.has_ended() && !(self.go_on)(share.min(0.95)) {
            self.ended.store(true, Ordering::Relaxed);
        }
        !self.has_ended()
    }

    /// The six sides with which the part fits the machine travel, and those with which it does not.
    pub fn sides(&self) -> (Vec<V>, Vec<V>) {
        let six = six_axes();
        let over = stock::too_large(self.brep, &self.applied, &six);
        let fit = six.into_iter().filter(|d| !over.contains(d)).collect();
        (fit, over)
    }

    pub fn glance(&self, sides: &[V]) -> Glance {
        let mut s = self.applied.clone();
        s.directions = sides.to_vec();
        // All six sides were looked along, so the other branch is for a side that is not one of them.
        let seen = self.touch.from(sides);
        let acc = seen.unwrap_or_else(|| access::compute(self.brep, &self.mesh, &s));
        let floors = pocket_floors(self.brep, &self.mesh, &acc, &s);
        let hits = open(&self.rules, self.brep, &floors, &acc, &s).undercuts;
        let mut open: Vec<usize> = hits.iter().flat_map(|h| h.faces.clone()).collect();
        open.sort_unstable();
        open.dedup();
        let blocked = is_stop(&hits);
        let set = acc.setups(self.brep, &s);
        let sharp = || corners::sharp(&self.rules, self.brep, &self.mesh, &acc, &s, &set);
        let loose = || {
            let plan = plan::plan(self.brep, &self.mesh, &acc, &set, &s);
            hold::check(&self.rules, self.brep, &plan, &s)
        };
        Glance {
            open,
            blocked,
            stopped: !blocked && (self.never || is_stop(&sharp()) || is_stop(&loose())),
        }
    }

    /// The quick look from each of `sets`, side by side where there are threads; none for those that were
    /// left when the time was over.
    pub fn glances(&self, sets: &[Vec<V>]) -> Result<Vec<Option<Glance>>, String> {
        let one = |sides: &Vec<V>| self.goes_on().then(|| self.glance(sides));
        if sets.len() < 2 {
            return Ok(sets.iter().map(one).collect());
        }
        let language = language();
        let run = |sides| with_language(language, || one(sides));
        let run = &run;
        std::thread::scope(|threads| {
            let all: Vec<_> = sets.iter().map(|w| threads.spawn(move || run(w))).collect();
            // Every thread is joined first, as in `check_all`.
            let done: Vec<_> = all.into_iter().map(|t| t.join()).collect();
            let broke = |_| t("sideup.broke").to_string();
            done.into_iter().map(|r| r.map_err(broke)).collect()
        })
    }

    pub fn way(&self, sides: &[V]) -> Way {
        Way {
            sides: sides.to_vec(),
            glance: self.glance(sides),
            check: None,
        }
    }

    /// The whole check from `sides`; none when the time is over.
    pub fn check(&self, sides: &[V]) -> Result<Option<Analysis>, String> {
        if !self.goes_on() {
            return Ok(None);
        }
        let mut s = self.settings.clone();
        s.directions = sides.to_vec();
        let a = analyze_on(self.file, self.brep, &self.mesh, Some(&self.touch), &s)?;
        self.done.fetch_add(1, Ordering::Relaxed);
        Ok(Some(a))
    }

    /// Runs the whole check of the ways whose quick look `may` help: side by side where there are threads.
    pub fn check_all(&self, ways: &mut [Way], may: impl Fn(&Glance) -> bool) -> Result<(), String> {
        let todo = ways.iter_mut();
        let todo = todo.filter(|w| w.check.is_none() && may(&w.glance));
        if cfg!(target_arch = "wasm32") {
            for w in todo {
                w.check = self.check(&w.sides)?;
            }
            return Ok(());
        }
        let language = language();
        let run = |w: &mut Way| -> Result<(), String> {
            w.check = with_language(language, || self.check(&w.sides))?;
            Ok(())
        };
        let run = &run;
        std::thread::scope(|threads| {
            let all: Vec<_> = todo.map(|w| threads.spawn(move || run(w))).collect();
            // Every thread is joined first: one that was not would end the program with its own panic.
            let done: Vec<_> = all.into_iter().map(|t| t.join()).collect();
            done.into_iter()
                .try_for_each(|r| r.unwrap_or_else(|_| Err(t("sideup.broke").into())))
        })
    }
}
