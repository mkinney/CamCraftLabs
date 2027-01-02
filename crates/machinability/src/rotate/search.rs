//! Which way up helps (CamCraftLabs#1642): each other side alone, then each with the side opposite to it,
//! then the smallest set of sides that makes the part. Each way that a quick look (look.rs) does not
//! rule out is checked with the check itself, and the search stops at the first kind of way that helps.
//! A way that leaves something open, a place out of reach or a corner, is named only when no set of sides
//! makes the whole part: `advise` looks for the sets at one place, before all such ways.
//! With a machine travel, a side that makes the part larger than the machine is no way at all.
//! Provenance: our own rules of order.

use super::{Needs, Rotation, is_made, is_stopped, names, not_held, unreached};
use crate::analysis::Analysis;
use crate::brep::Brep;
use crate::geom::V;
use crate::look::{AT_ONCE, Glance, GoOn, Look, Way};
use crate::outlook::{self, Kind};
use crate::settings::{Settings, label, six_axes};
use crate::text::{sentences, t, tr};

/// So many sets of sides that are not opposite get the whole check; a part that needs more is left with
/// what they said.
const MOST_SETS: usize = 6;

/// The hint for the part that `a` rated with the settings `s`; none for a part that can be made from
/// there, for a check that had other sides already, and when the sides have nothing to say. `go_on` is
/// asked before each check; after its first no the hint has what was found, and says that it is not all.
pub fn advise(
    file: &str,
    brep: &Brep,
    a: &Analysis,
    s: &Settings,
    go_on: &GoOn,
) -> Result<Option<Rotation>, String> {
    if !super::wanted(a, s) {
        return Ok(None);
    }
    let look = Look::new(file, brep, s, go_on)?;
    let (fit, over) = look.sides();
    let no_fit = labels(&over);
    if fit.is_empty() {
        return Ok(Some(Rotation {
            text: t("sideup.no_fit.all").into(),
            no_fit,
            complete: true,
            ..Rotation::default()
        }));
    }
    let mut ways = Ways::new(&look, &fit);
    // First one side, or one side and then the one opposite to it, that makes the whole part.
    let whole = |g: &Glance| g.open.is_empty() && !g.blocked && !g.stopped;
    if let Some(best) = ways.first(&whole, &is_made)? {
        return Ok(Some(rotated(brep, a, best, &look, true)));
    }
    if look.has_ended() {
        return Ok(Some(not_all(no_fit)));
    }
    // Every kind of way below leaves something open. So the sets of sides stand here, before all of them: one
    // that makes the whole part is the answer. None does when a place is out of reach from all the sides, or
    // when something stops the part from each: then they are looked at last, for what they still say.
    let all = look.glance(&fit);
    let mut sets = None;
    if all.open.is_empty() && !look.never {
        let found = smallest(&look, &fit, &all)?;
        if found.make_all() {
            return none(brep, &look, &fit, no_fit, (all, found)).map(Some);
        }
        if look.has_ended() {
            return Ok(Some(not_all(no_fit)));
        }
        sets = Some(found);
    }
    let complete = sets.as_ref().is_none_or(|s| s.complete);
    // From the top a tool reaches all, and the part fits there: what stops it, stops it from each side.
    let is_reached = unreached(a).is_empty() && fit.contains(&six_axes()[0]);
    // What a way must be, and the quick look that does not rule it out: one that leaves some places, which the
    // text names; then one from which a tool reaches all, but another reason stops the part. The last one says
    // that the part "cannot be made", so it needs that all the sets were tried.
    type Kind<'k> = (&'k dyn Fn(&Glance) -> bool, &'k dyn Fn(&Analysis) -> bool);
    let some: Kind = (&|g| !g.blocked && !g.stopped, &|x| !is_stopped(x));
    let never: Kind = (&|g| g.open.is_empty(), &|x| unreached(x).is_empty());
    let last = (complete && !is_reached).then_some(never);
    for (may, fits) in [Some(some), last].into_iter().flatten() {
        if let Some(best) = ways.first(may, fits)? {
            return Ok(Some(rotated(brep, a, best, &look, complete)));
        }
        if look.has_ended() {
            return Ok(Some(not_all(no_fit)));
        }
    }
    if is_reached && complete {
        return Ok(None);
    }
    let sets = match sets {
        Some(sets) => sets,
        None => smallest(&look, &fit, &all)?,
    };
    none(brep, &look, &fit, no_fit, (all, sets)).map(Some)
}

/// The ways with one setup, and those with one side and then the one opposite to it.
struct Ways<'l, 'p> {
    look: &'l Look<'p>,
    fit: &'l [V],
    one: Vec<Way>,
    /// Looked at only when no side alone helps.
    two: Vec<Way>,
}

impl<'l, 'p> Ways<'l, 'p> {
    fn new(look: &'l Look<'p>, fit: &'l [V]) -> Self {
        let others = fit.iter().filter(|d| **d != six_axes()[0]);
        Ways {
            look,
            fit,
            one: others.map(|d| look.way(&[*d])).collect(),
            two: Vec::new(),
        }
    }

    /// The best way that `fits` takes, of those that the quick look `may` leaves: one side before two.
    fn first(
        &mut self,
        may: &dyn Fn(&Glance) -> bool,
        fits: &dyn Fn(&Analysis) -> bool,
    ) -> Result<Option<(&[V], &Analysis)>, String> {
        self.look.check_all(&mut self.one, may)?;
        if best(&self.one, fits).is_some() {
            return Ok(best(&self.one, fits));
        }
        if self.two.is_empty() && !self.look.has_ended() {
            // A side and its opposite one fit alike, so they stand beside each other.
            self.two = self.fit.chunks(2).map(|d| self.look.way(d)).collect();
        }
        self.look.check_all(&mut self.two, may)?;
        Ok(best(&self.two, fits))
    }
}

/// The best of the checked ways that `fits` takes: the part is held in each setup, then the highest score,
/// then the first.
fn best<'w>(all: &'w [Way], fits: &dyn Fn(&Analysis) -> bool) -> Option<(&'w [V], &'w Analysis)> {
    let checked = all
        .iter()
        .filter_map(|w| Some((&w.sides[..], w.check.as_ref()?)));
    let mut fitting = checked.filter(|(_, a)| !a.setup_plan.is_empty() && fits(a));
    let first = fitting.next()?;
    Some(fitting.fold(first, |b, a| {
        let (free, least) = (not_held(a.1).len(), not_held(b.1).len());
        let better = free < least || free == least && a.1.score > b.1.score + 1e-9;
        if better { a } else { b }
    }))
}

/// The hint when the time was over before a way was found.
fn not_all(no_fit: Vec<String>) -> Rotation {
    Rotation {
        text: sentences(&[too_large(&no_fit), ended(false)]),
        no_fit,
        ..Rotation::default()
    }
}

/// The hint to rotate the part as the check `to` from `ups` has it; `a` is the check from the top, and
/// `complete` is false when a set of sides that does better may have been missed.
fn rotated(
    brep: &Brep,
    a: &Analysis,
    (ups, to): (&[V], &Analysis),
    look: &Look,
    complete: bool,
) -> Rotation {
    let sides = labels(ups);
    let faces = unreached(to);
    let verdict = &to.verdict;
    let head = match (&sides[..], ups) {
        ([first, second], _) => tr!("sideup.two", first = first, second = second),
        (_, [up, ..]) => t(super::side_up(*up)).into(),
        _ => String::new(),
    };
    let outlook = outlook::there(to, look.settings(), &sides);
    // "Can be made" with a way for what the tool leaves: the verdict names it (CamCraftLabs#1644).
    let then = if is_stopped(to) && outlook.kind != Kind::Possible {
        tr!("sideup.stopped", rules = super::stopping(to).join(", "))
    } else if !faces.is_empty() {
        let faces = super::places(brep, &faces);
        tr!("sideup.rest", verdict = verdict, faces = faces)
    } else if sides.len() > 1 {
        tr!("sideup.made.two", verdict = verdict)
    } else {
        tr!("sideup.made", verdict = verdict)
    };
    let gone = super::gone(a, to);
    let no_fit = labels(&look.sides().1);
    let complete = complete && !look.has_ended();
    let text = [
        head,
        then,
        hold_text(to),
        too_large(&no_fit),
        ended(complete),
    ];
    Rotation {
        made: is_made(to),
        verdict: verdict.clone(),
        directions: names(ups),
        gone_text: (!gone.is_empty()).then(|| tr!("sideup.gone", n = gone.len())),
        text: sentences(&text),
        sides,
        faces,
        gone,
        needs: None,
        no_fit,
        outlook: Some(outlook),
        complete,
    }
}

/// No side and no two opposite sides help: what stays out of reach from every side of `fit` (`all`), and the
/// smallest set of them that makes the rest, or why none does, as `sets` has it. With the sides `no_fit` up
/// the part does not fit the machine: then the text speaks of the other sides.
fn none(
    brep: &Brep,
    look: &Look,
    fit: &[V],
    no_fit: Vec<String>,
    (all, sets): (Glance, Sets),
) -> Result<Rotation, String> {
    let mut text = vec![t("sideup.none").to_string(), too_large(&no_fit)];
    if !all.open.is_empty() {
        let id = ["sideup.none.faces_left", "sideup.none.faces"][usize::from(no_fit.is_empty())];
        text.push(tr!(id, faces = super::places(brep, &all.open)));
    }
    let (mut needs, mut outlook) = (None, None);
    let set = match sets.best {
        Some((sides, None)) => look.check(&sides)?.map(|a| (sides, a)),
        Some((sides, Some(a))) => Some((sides, a)),
        None => None,
    };
    // Also when only two opposite sides fit, which were tried before: what stops the part is named.
    if set.is_none() && sets.complete && !look.has_ended() {
        if let Some(every) = look.check(fit)?.filter(is_stopped) {
            let id =
                ["sideup.none.never_left", "sideup.none.never"][usize::from(no_fit.is_empty())];
            text.push(tr!(id, rules = super::stopping(&every).join(", ")));
            let sides = &every.setup_directions;
            outlook = Some(outlook::there(&every, look.settings(), sides));
        }
    } else if let Some((sides, a)) = set {
        let named = labels(&sides).join(", ");
        let there = outlook::there(&a, look.settings(), &labels(&sides));
        text.push(if !is_stopped(&a) || there.kind == Kind::Possible {
            let whole = all.open.is_empty();
            let id = ["sideup.none.rest", "sideup.none.sides"][usize::from(whole)];
            tr!(id, sides = named, verdict = a.verdict)
        } else {
            let whole = all.open.is_empty();
            let id = ["sideup.none.rest_stopped", "sideup.none.stopped"][usize::from(whole)];
            tr!(id, sides = named, rules = super::stopping(&a).join(", "))
        });
        text.push(hold_text(&a));
        outlook = Some(there);
        needs = Some(Needs {
            sides: labels(&sides),
            directions: names(&sides),
            made: !is_stopped(&a),
            verdict: a.verdict,
        });
    }
    let complete = sets.complete && !look.has_ended();
    text.push(ended(complete));
    Ok(Rotation {
        text: sentences(&text),
        faces: all.open,
        needs,
        no_fit,
        outlook,
        complete,
        ..Rotation::default()
    })
}

/// What the sets of sides give.
struct Sets {
    /// The set to name, with its check; without one when the quick look says that it is stopped.
    best: Option<(Vec<V>, Option<Analysis>)>,
    /// Each set was checked or ruled out, or a smaller one was found.
    complete: bool,
}

impl Sets {
    /// The set makes the whole part: a tool reaches every place, and nothing else stops it.
    fn make_all(&self) -> bool {
        let check = self.best.as_ref().and_then(|(_, a)| a.as_ref());
        check.is_some_and(is_made)
    }
}

/// The smallest set of the sides `fit` from which a tool reaches all that it reaches from any of them (`all`)
/// and nothing else stops the part; the smallest that reaches so much when each of them is stopped. No smaller
/// set does as well: each was ruled out by the quick look or by its own check. One that holds the part in
/// each setup comes before one of the same size that does not.
fn smallest(look: &Look, fit: &[V], all: &Glance) -> Result<Sets, String> {
    let found = |best, complete| Ok(Sets { best, complete });
    if all.blocked {
        return found(None, true);
    }
    let mut stopped = None;
    let mut left = MOST_SETS;
    for size in 2..=6 {
        let mut free = None;
        let mut sets = sets(size);
        sets.retain(|sides| sides.iter().all(|d| fit.contains(d)));
        for some in sets.chunks(AT_ONCE) {
            for (sides, glance) in some.iter().zip(look.glances(some)?) {
                let is_open = |g: &Glance| g.blocked || g.open != all.open;
                if glance.as_ref().is_some_and(is_open) {
                    continue;
                }
                let sides = sides.clone();
                if glance.as_ref().is_some_and(|g| g.stopped) {
                    stopped.get_or_insert((sides, None));
                    continue;
                }
                let may = glance.is_some() && left > 0;
                let checked = if may { look.check(&sides)? } else { None };
                let Some(a) = checked else {
                    // Not all were checked, so nothing is said of the others.
                    return found(free, false);
                };
                left -= 1;
                if is_stopped(&a) {
                    stopped.get_or_insert((sides, Some(a)));
                } else if not_held(&a).is_empty() {
                    return found(Some((sides, Some(a))), true);
                } else {
                    free.get_or_insert((sides, Some(a)));
                }
            }
        }
        if free.is_some() {
            return found(free, true);
        }
    }
    found(stopped, true)
}

/// The sets of `size` of the six sides that are not two opposite ones, those with the top first.
fn sets(size: u32) -> Vec<Vec<V>> {
    let six = six_axes();
    let mut all: Vec<u32> = (1u32..64).filter(|b| b.count_ones() == size).collect();
    all.sort_by_key(|b| b & 1 == 0);
    let of = |bits: u32| -> Vec<V> {
        let own = six.iter().enumerate().filter(|(k, _)| bits >> k & 1 == 1);
        own.map(|(_, d)| *d).collect()
    };
    let flipped = |s: &Vec<V>| s.len() == 2 && s[0] == s[1].map(|x| -x);
    all.into_iter().map(of).filter(|s| !flipped(s)).collect()
}

fn labels(sides: &[V]) -> Vec<String> {
    sides.iter().map(|d| label(*d)).collect()
}

/// The sides with which the part is larger than the machine, as a sentence; empty when there is none.
fn too_large(sides: &[String]) -> String {
    if sides.is_empty() {
        return String::new();
    }
    tr!("sideup.no_fit", sides = sides.join(", "))
}

/// The sides on which nothing holds the part, as a sentence; empty when there is none.
fn hold_text(a: &Analysis) -> String {
    let free = not_held(a);
    if free.is_empty() {
        return String::new();
    }
    tr!("sideup.not_held", sides = free.join(", "))
}

/// That not every way was tried, when that is so.
fn ended(complete: bool) -> String {
    let id = (!complete).then_some("sideup.ended");
    id.map(|id| t(id).to_string()).unwrap_or_default()
}
