//! MOLD-WALL-VAR (CamCraftLabs#1068): tells the thick end of a wall that rises behind a taper from a
//! length through a solid part, by the pair of its skins and the taper next to it.
//! Provenance: our own geometry; the shares are our own choices.

use super::rim::ACROSS;
use super::skin::Skins;
use super::{ALONG, Common, LIKE_MOST, PARALLEL, Part, SAME_LENGTH, on};
use crate::sample::WALL_OPPOSITE;
use machinability::geom::{V, dot, scale, sub};
use std::collections::{BTreeMap, BTreeSet};

/// The skins of the part (`super::skin`) and what the field's rays say of them.
pub(super) struct Pairs {
    skins: Skins,
    /// The skin of each sample.
    own: Vec<usize>,
    /// The skin that each sample's ray meets.
    far: Vec<Option<usize>>,
    /// The thicknesses each skin carries back to the skin its rays meet, sorted: the two skins of a
    /// wall face each other across it (CamCraftLabs#1053).
    rays: BTreeMap<(usize, usize), Vec<f64>>,
    /// The thinnest wall each skin carries to the skin across: a wall measure whose two skins face
    /// each other nearly parallel, and not the height of a narrow end of the part (`narrow`).
    thinnest: BTreeMap<(usize, usize), f64>,
    /// For each wall measure between nearly parallel skins, across the pull or beside a taper: one
    /// of the two is narrower than the nominal wall and stands out of the part
    /// (`super::rim::is_narrow`). False for the others: nothing asks for them.
    pub(super) narrow: Vec<bool>,
    /// The samples whose measure is the height of a rim or a ledge (`super::rim::is_ledge`): they
    /// are in no region.
    pub(super) ledge: Vec<bool>,
}

/// The pairs of the field's rays, by the skin they come from and the skin they meet.
pub(super) fn pairs(p: &Part) -> Pairs {
    let field = p.field;
    let skins = Skins::new(p.brep, p.mesh, p.settings.pull);
    let mut all = Pairs {
        own: field.samples.iter().map(|s| skins.of(s.face)).collect(),
        far: field.ray.iter().map(|r| r.map(|r| skins.of(r.1))).collect(),
        rays: BTreeMap::new(),
        thinnest: BTreeMap::new(),
        narrow: vec![false; field.samples.len()],
        ledge: Vec::new(),
        skins,
    };
    for i in 0..field.samples.len() {
        if let (Some((t, _)), Some(g)) = (field.ray[i], all.far[i]) {
            all.rays.entry((all.own[i], g)).or_default().push(t);
        }
    }
    // The skins that a taper may join: only these need their width, and the skins across the pull,
    // for the ledges.
    let joined: BTreeSet<usize> = (all.own.iter().copied())
        .filter(|&h| all.skins.beside(h).any(|x| all.skins.is_sloped(x)))
        .collect();
    for i in (0..field.samples.len()).filter(|&i| field.facing[i] <= PARALLEL) {
        let (Some(t), Some(g)) = (field.wall(i), all.far[i]) else {
            continue;
        };
        let pair = (all.own[i], g);
        if !(runs_across(p, i) || joined.contains(&pair.0)) {
            continue;
        }
        all.narrow[i] = super::rim::is_narrow(p, i, p.nominal, &all.skins);
        if !all.narrow[i] {
            let least = all.thinnest.entry(pair).or_insert(t);
            *least = least.min(t);
        }
    }
    for list in all.rays.values_mut() {
        list.sort_by(f64::total_cmp);
    }
    all.ledge = (0..field.samples.len())
        .map(|i| (field.wall(i)).is_some_and(|t| super::rim::is_ledge(p, i, t, &all)))
        .collect();
    all
}

/// True when the face of sample `i` runs across the pull.
fn runs_across(p: &Part, i: usize) -> bool {
    dot(p.field.samples[i].n, p.settings.pull).abs() >= ACROSS
}

/// Makes `common` ready for the added measure of CamCraftLabs#1053 and gives its wall measures; None
/// when no measure is of the land behind a taper (`behind`). That measure speaks for nothing else, so a
/// part without one needs none of its work.
///
/// Molded lettering is left out for it: it fills the part under the strokes of a raised label and
/// made the label a wall at some spacings (keychain test part, review of CamCraftLabs#1063). The
/// earlier rule never did, and stays as it was.
pub(super) fn for_the_added(p: &Part, common: &mut Common) -> Option<Vec<(usize, f64)>> {
    let field = p.field;
    let mut within: Vec<(usize, f64)> = (0..field.samples.len())
        .filter(|&i| field.facing[i] <= PARALLEL)
        .filter_map(|i| Some((i, field.ray[i]?.0)))
        .filter(|r| r.1 <= common.top && !on(field, r.0, &common.out_of_it))
        .collect();
    if !behind(p, &within, &common.pairs).contains(&true) {
        return None;
    }
    for island in (crate::text_find::find(p.brep).into_iter()).flat_map(|l| l.islands) {
        common.out_of_it.insert(island.cap);
        common.out_of_it.extend(island.walls);
    }
    within.retain(|r| !on(field, r.0, &common.out_of_it));
    if !behind(p, &within, &common.pairs).contains(&true) {
        return None;
    }
    let at: Vec<usize> = within.iter().map(|r| r.0).collect();
    Some(super::pair::measures(p, &at, common.top))
}

impl Pairs {
    /// Finds the ledges among the measures `region` that the ball of the field does not give, when
    /// one of them is of the land behind a taper: the added measure drops every other region, with or
    /// without its ledges, and asking each sample took a sixth of the check of a mold half.
    pub(super) fn ledges_of(&mut self, p: &Part, region: &[(usize, f64)]) {
        if !behind(p, region, self).contains(&true) {
            return;
        }
        for &(i, t) in region {
            if p.field.wall(i).is_none() && runs_across(p, i) {
                self.narrow[i] = super::rim::is_narrow(p, i, p.nominal, &self.skins);
                self.ledge[i] = super::rim::is_ledge(p, i, t, self);
            }
        }
    }

    /// True when the taper `run` (its skins, `Skins::slope_run`) joins the skin `top` of a wall `t`
    /// thick to the wall it rises from: a skin next to the run carries a wall to the same skin `g`
    /// across, thinner than `t` by more than LIKE_MOST. A bevel that slopes away from `top` to the
    /// end of the part joins it to no thinner wall and does not count (review of CamCraftLabs#1080
    /// at fd60e8eb), also with a flat after it that is about as thick as `top` (the ruling at
    /// 1c085261).
    fn joins(&self, run: &BTreeSet<usize>, top: usize, g: usize, t: f64) -> bool {
        let thinner = |h: usize| {
            let least = self.thinnest.get(&(h, g));
            least.is_some_and(|&least| least < (1.0 - LIKE_MOST) * t - SAME_LENGTH)
        };
        run.iter()
            .flat_map(|&at| self.skins.beside(at))
            .any(|h| h != top && h != g && thinner(h))
    }
}

/// True when the measure at sample `i` (thickness `t`) is the thick end of a wall that rises
/// behind a taper (CamCraftLabs#1068), seen from either of its two skins (`led`): the sample's
/// skin may be the land of the edge, or the skin across from it, whose far skin is the land (the
/// bottom under a tapered edge; review of CamCraftLabs#1080). `steep` lets a taper too steep for a
/// wall measure count by its lean alone (`rim::is_ledge`).
pub(super) fn behind_a_taper(p: &Part, i: usize, t: f64, pairs: &Pairs, steep: bool) -> bool {
    let Some(g) = pairs.far[i] else {
        return false;
    };
    let own = pairs.own[i];
    led(p, (own, g), t, pairs, steep) || led(p, (g, own), t, pairs, steep)
}

/// True when the skin `top` is the land of a wall `t` thick to the skin `across` that rises behind
/// a taper: every ray of `top` meets `across` at this one thickness, within LIKE_MOST, so the two
/// skins face each other across a wall of it; and a run of sloped skins from `top` over shared
/// edges -- a taper, whose own rays are too angled for the wall list, with the roundings at its
/// ends -- carries a ray of about the same thickness back to `across`, and joins a thinner wall to
/// it (`Pairs::joins`). The pair is the wall; the taper says the region is the end of the wall it
/// rises from, not a length through a solid part. A taper elsewhere on the part leads no wall up
/// to this skin and certifies nothing (review of CamCraftLabs#1080), and neither does a bevel that
/// slopes away from it to the end of the part (the same review at fd60e8eb).
pub(super) fn led(
    p: &Part,
    (top, across): (usize, usize),
    t: f64,
    pairs: &Pairs,
    steep: bool,
) -> bool {
    let f = p.field;
    let near = |t_o: f64| (t_o - t).abs() <= LIKE_MOST * t + SAME_LENGTH;
    let one = pairs.rays.get(&(top, across)).is_some_and(|list| {
        list.first().is_some_and(|&t_o| near(t_o)) && list.last().is_some_and(|&t_o| near(t_o))
    });
    if !one {
        return false;
    }
    // A steep taper's rays meet the skin across too far off opposite for the window below; its
    // lean -- neither along the pull nor across it -- and the thinner wall it joins are the
    // evidence then (a 45 degree taper from 5 to 6 mm lost main's finding, review of
    // CamCraftLabs#1080).
    let leans = |n: V| {
        let a = dot(n, p.settings.pull).abs();
        a > ALONG && a < ACROSS
    };
    let beside: BTreeSet<usize> = pairs.skins.beside(top).filter(|&h| h != across).collect();
    // A taper too gentle to lean is in the wall list itself: its own measures rise to `t` (an 11
    // degree taper from 2 to 2.4 mm lost main's finding).
    let rises = |h: usize| {
        pairs.rays.get(&(h, across)).is_some_and(|list| {
            list.first().is_some_and(|&a| a < t - SAME_LENGTH)
                && list.last().is_some_and(|&b| near(b))
        })
    };
    if steep
        && beside.iter().any(|&h| {
            rises(h) && {
                let mut run = pairs.skins.slope_run(h, across);
                run.insert(h);
                pairs.joins(&run, top, across, t)
            }
        })
    {
        return true;
    }
    // No sloped skin next to the land: no taper (asked first, for speed).
    if !beside.iter().any(|&h| pairs.skins.is_sloped(h)) {
        return false;
    }
    let run = pairs.skins.slope_run(top, across);
    pairs.joins(&run, top, across, t)
        && (0..f.samples.len()).any(|j| {
            let measures_t = f.facing[j] > PARALLEL
                && f.facing[j] <= WALL_OPPOSITE
                && pairs.far[j] == Some(across)
                && f.ray[j].is_some_and(|(tj, _)| near(tj));
            (measures_t || (steep && leans(f.samples[j].n))) && run.contains(&pairs.own[j])
        })
}

/// True when a taper leads up to the region from a thinner wall, whichever way the pull is: from one
/// of the two skins of a measure, a run of skins that lean against it (`Skins::leaning_run`) comes to
/// a skin that carries a wall to the same skin across, thinner than `t`, the thinnest measure of the
/// region, by more than LIKE_MOST. `led` asks for a taper that leans against the pull, and sees none
/// on a wall that stands along the pull and thickens towards an edge along it (CamCraftLabs#1177).
pub(super) fn rises_to(p: &Part, region: &[(usize, f64)], t: f64, pairs: &Pairs) -> bool {
    let f = p.field;
    let thinner = |h: usize, across: usize| {
        (0..f.samples.len()).any(|j| {
            pairs.own[j] == h
                && pairs.far[j] == Some(across)
                && f.facing[j] <= PARALLEL
                && f.wall(j)
                    .is_some_and(|w| w < (1.0 - LIKE_MOST) * t - SAME_LENGTH)
        })
    };
    let mut asked = BTreeSet::new();
    region.iter().any(|&(i, _)| {
        let Some(g) = pairs.far[i] else {
            return false;
        };
        let own = pairs.own[i];
        [(own, f.samples[i].n, g), (g, f.back[i], own)]
            .into_iter()
            .any(|(top, n, across)| {
                asked.insert((top, across)) && {
                    let run = pairs.skins.leaning_run(p.mesh, (top, n), across);
                    run.iter()
                        .flat_map(|&at| pairs.skins.beside(at))
                        .chain(run.iter().copied())
                        .collect::<BTreeSet<usize>>()
                        .into_iter()
                        .any(|h| h != top && h != across && thinner(h, across))
                }
            })
    })
}

/// The two skins of the land behind a taper are within about 3.6 degrees of parallel (our own
/// choice): its rays are then at most 0.2 % longer than it is thick. A rounding between the taper
/// and the land leans more, and its rays are a few percent longer.
const LAND: f64 = -0.998;

/// Which measures of the region (sample, thickness) are of the land behind a taper
/// (`behind_a_taper`, `LAND`): only they may be a main wall by the added measure of
/// CamCraftLabs#1053 alone.
pub(super) fn behind(p: &Part, region: &[(usize, f64)], pairs: &Pairs) -> Vec<bool> {
    let mut seen: BTreeMap<(usize, Option<usize>, u64), bool> = BTreeMap::new();
    region
        .iter()
        .map(|&(i, t)| {
            p.field.facing[i] <= LAND
                && *seen
                    .entry((pairs.own[i], pairs.far[i], t.to_bits()))
                    .or_insert_with(|| behind_a_taper(p, i, t, pairs, true))
        })
        .collect()
}

/// True when a taper leads the region up from a thinner wall at an end of the part: most of the
/// region's samples behind a taper (`led`, from either skin) have the land of the edge at
/// the end (`super::rim::at_the_end`), the land being the skin that the taper leads up to. A ridge with
/// sloped sides has a few such samples, where a corner of its top gives a short chord to its own
/// end; the land of a tapered edge has them all (review of CamCraftLabs#1080). The taper test is
/// the same for every sample of one skin, one skin across and one thickness.
pub(super) fn led_to_the_end(p: &Part, region: &[(usize, f64)], pairs: &Pairs) -> bool {
    let f = p.field;
    let mut behind: BTreeMap<(usize, usize, u64), bool> = BTreeMap::new();
    let mut led = |top: usize, across: usize, t: f64| {
        *behind
            .entry((top, across, t.to_bits()))
            .or_insert_with(|| led(p, (top, across), t, pairs, false))
    };
    let (mut count, mut ends) = (0usize, 0usize);
    for &(i, t) in region {
        let Some(g) = pairs.far[i] else {
            continue;
        };
        let (own, s) = (pairs.own[i], &f.samples[i]);
        let (land, at) = if led(own, g, t) {
            (own, (s.p, s.n))
        } else if led(g, own, t) {
            (g, (sub(s.p, scale(s.n, t)), f.back[i]))
        } else {
            continue;
        };
        count += 1;
        ends += usize::from(super::rim::at_the_end(p, &pairs.skins, land, at, t));
    }
    count > 0 && 2 * ends >= count
}
