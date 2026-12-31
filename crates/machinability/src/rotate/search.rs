//! Which way up helps (CamCraftLabs#1642): each other side alone, then each with the side opposite to it,
//! then the smallest set of sides that makes the part. Each way that a quick look (look.rs) does not
//! rule out is checked with the check itself, and the search stops at the first kind of way that helps.
//! That the part cannot be made with a side up is said last: when no set of sides makes it.
//! With a machine travel, a side that makes the part larger than the machine is no way at all.
//! Provenance: our own rules of order.

use super::{Needs, Rotation, is_made, is_stopped, names, not_held, unreached};
use crate::analysis::Analysis;
use crate::brep::Brep;
use crate::geom::V;
use crate::look::{AT_ONCE, Glance, GoOn, Look, Way};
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
    let top = six_axes()[0];
    // One side, or one side and then flipped over: a side and the one opposite to it.
    let others = fit.iter().filter(|d| **d != top);
    let mut one: Vec<Way> = others.map(|d| look.way(&[*d])).collect();
    let mut two: Vec<Way> = Vec::new();
    let out = unreached(a);
    // From the top a tool reaches all, and the part fits there: what stops it, stops it from each side.
    let is_reached = out.is_empty() && fit.contains(&top);
    let reached = |x: &Analysis| !is_reached && unreached(x).is_empty();
    // What a way must be, and the quick look that does not rule it out: the part can be made; then a way
    // that leaves some places, which the text names; then one from which a tool reaches all, but another
    // reason stops the part.
    type Kind<'k> = (&'k dyn Fn(&Glance) -> bool, &'k dyn Fn(&Analysis) -> bool);
    let kinds: [Kind; 3] = [
        (&|g| g.open.is_empty() && !g.blocked && !g.stopped, &is_made),
        (&|g| !g.blocked && !g.stopped, &|x| !is_stopped(x)),
        (&|g| !is_reached && g.open.is_empty(), &reached),
    ];
    let mut found = None;
    for (n, (may, fits)) in kinds.into_iter().enumerate() {
        if n == 2 && !look.never {
            // The last kind says that the part "cannot be made": first the sets of sides that make it.
            let sets = smallest(&look, &fit)?;
            if sets.is_made() || look.has_ended() {
                return none(brep, &look, &fit, no_fit, sets).map(Some);
            }
            found = Some(sets);
        }
        look.check_all(&mut one, may)?;
        if let Some(best) = best(&one, fits) {
            return Ok(Some(rotated(brep, a, best, &look)));
        }
        if two.is_empty() && !look.has_ended() {
            // A side and its opposite one fit alike, so they stand beside each other.
            two = fit.chunks(2).map(|d| look.way(d)).collect();
        }
        look.check_all(&mut two, may)?;
        if let Some(best) = best(&two, fits) {
            return Ok(Some(rotated(brep, a, best, &look)));
        }
        if look.has_ended() {
            return Ok(Some(Rotation {
                complete: false,
                text: t("sideup.ended").into(),
                no_fit,
                ..Rotation::default()
            }));
        }
    }
    if is_reached {
        return Ok(None);
    }
    let sets = match found {
        Some(sets) => sets,
        None => smallest(&look, &fit)?,
    };
    none(brep, &look, &fit, no_fit, sets).map(Some)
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

/// The hint to rotate the part as the check `to` from `ups` has it; `a` is the check from the top.
fn rotated(brep: &Brep, a: &Analysis, (ups, to): (&[V], &Analysis), look: &Look) -> Rotation {
    let sides = labels(ups);
    let faces = unreached(to);
    let verdict = &to.verdict;
    let head = match (&sides[..], ups) {
        ([first, second], _) => tr!("sideup.two", first = first, second = second),
        (_, [up, ..]) => t(super::side_up(*up)).into(),
        _ => String::new(),
    };
    let then = if is_stopped(to) {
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
    Rotation {
        made: is_made(to),
        verdict: verdict.clone(),
        directions: names(ups),
        gone_text: (!gone.is_empty()).then(|| tr!("sideup.gone", n = gone.len())),
        text: sentences(&[head, then, hold_text(to), ended(look)]),
        sides,
        faces,
        gone,
        needs: None,
        no_fit: labels(&look.sides().1),
        complete: !look.has_ended(),
    }
}

/// No side and no two opposite sides help: what stays out of reach from every side of `fit`, and the
/// smallest set of them that makes the rest, or why none does, as `sets` has it. With the sides `no_fit` up
/// the part does not fit the machine: then the text speaks of the other sides.
fn none(
    brep: &Brep,
    look: &Look,
    fit: &[V],
    no_fit: Vec<String>,
    Sets { all, best }: Sets,
) -> Result<Rotation, String> {
    let mut text = vec![t("sideup.none").to_string()];
    if !no_fit.is_empty() {
        text.push(tr!("sideup.no_fit", sides = no_fit.join(", ")));
    }
    if !all.open.is_empty() {
        let id = ["sideup.none.faces_left", "sideup.none.faces"][usize::from(no_fit.is_empty())];
        text.push(tr!(id, faces = super::places(brep, &all.open)));
    }
    let mut needs = None;
    let set = match best {
        Some((sides, None)) => look.check(&sides)?.map(|a| (sides, a)),
        Some((sides, Some(a))) => Some((sides, a)),
        None => None,
    };
    // Also when only two opposite sides fit, which were tried before: what stops the part is named.
    if set.is_none() && !look.has_ended() {
        if let Some(every) = look.check(fit)?.filter(is_stopped) {
            let id =
                ["sideup.none.never_left", "sideup.none.never"][usize::from(no_fit.is_empty())];
            text.push(tr!(id, rules = super::stopping(&every).join(", ")));
        }
    } else if let Some((sides, a)) = set {
        let named = labels(&sides).join(", ");
        text.push(if !is_stopped(&a) {
            let whole = all.open.is_empty();
            let id = ["sideup.none.rest", "sideup.none.sides"][usize::from(whole)];
            tr!(id, sides = named, verdict = a.verdict)
        } else {
            let whole = all.open.is_empty();
            let id = ["sideup.none.rest_stopped", "sideup.none.stopped"][usize::from(whole)];
            tr!(id, sides = named, rules = super::stopping(&a).join(", "))
        });
        text.push(hold_text(&a));
        needs = Some(Needs {
            sides: labels(&sides),
            directions: names(&sides),
            made: !is_stopped(&a),
            verdict: a.verdict,
        });
    }
    text.push(ended(look));
    Ok(Rotation {
        text: sentences(&text),
        faces: all.open,
        needs,
        no_fit,
        complete: !look.has_ended(),
        ..Rotation::default()
    })
}

/// What the sets of sides give.
struct Sets {
    /// The quick look from all the sides that fit.
    all: Glance,
    /// The set to name, with its check; without one when the quick look says that it is stopped.
    best: Option<(Vec<V>, Option<Analysis>)>,
}

impl Sets {
    /// Nothing stops the part from the sides of the set.
    fn is_made(&self) -> bool {
        let check = self.best.as_ref().and_then(|(_, a)| a.as_ref());
        check.is_some_and(|a| !is_stopped(a))
    }
}

/// The smallest set of the sides `fit` from which a tool reaches all that it reaches from any of them and
/// nothing else stops the part; the smallest that reaches so much when each of them is stopped. No smaller
/// set does as well: each was ruled out by the quick look or by its own check. One that holds the part in
/// each setup comes before one of the same size that does not.
fn smallest(look: &Look, fit: &[V]) -> Result<Sets, String> {
    let all = look.glance(fit);
    if all.blocked {
        return Ok(Sets { all, best: None });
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
                    look.end();
                    return Ok(Sets { all, best: free });
                };
                left -= 1;
                if is_stopped(&a) {
                    stopped.get_or_insert((sides, Some(a)));
                } else if not_held(&a).is_empty() {
                    let best = Some((sides, Some(a)));
                    return Ok(Sets { all, best });
                } else {
                    free.get_or_insert((sides, Some(a)));
                }
            }
        }
        if free.is_some() {
            return Ok(Sets { all, best: free });
        }
    }
    Ok(Sets { all, best: stopped })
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

/// The sides on which nothing holds the part, as a sentence; empty when there is none.
fn hold_text(a: &Analysis) -> String {
    let free = not_held(a);
    if free.is_empty() {
        return String::new();
    }
    tr!("sideup.not_held", sides = free.join(", "))
}

/// That not every way was tried, when that is so.
fn ended(look: &Look) -> String {
    let id = look.has_ended().then_some("sideup.ended");
    id.map(|id| t(id).to_string()).unwrap_or_default()
}
