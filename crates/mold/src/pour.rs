//! Advice for the pour (CamCraftLabs#1406, part B): steps in the order of work for somebody who
//! casts a part for the first time in a sand mold or a metal mold, the safety lines first. They
//! are no findings: they do not depend on the part, and no score or finding changes with them.
//! Where the sources differ, the step has both sides. What rests on the practice of one founder
//! says so in its text and names the place in the video. No step gives a pouring temperature.
//! Provenance: our own wording and order; the sources of each step are beside it and in
//! docs/decisions/1406-pour-advice.md.

use crate::catalog::{t, tr};
use crate::rules::{Rules, rules};
use serde::{Deserialize, Serialize};

/// Where a step comes from.
#[derive(Debug, Clone, Copy)]
enum Origin {
    /// A web page of data/mold/sources/, with its printed page when it has one.
    Web(&'static str, Option<&'static str>),
    /// The books of a rule, whose pages are checked there.
    Rule(&'static str),
    /// One founder's practice: the id of the video and the second of the place.
    Video(&'static str, u32),
}
use Origin::{Rule, Video, Web};

/// One step: the ids of its line and of what a click opens, and its sources.
type Step = (&'static str, &'static str, &'static [Origin]);

/// The videos (youtu.be) that the steps name.
const BASIN: &str = "m6W71s-cd_0";
const COIN: &str = "yW4TgZoUsK8";
const CORES: &str = "LJcDWsr3L8I";
const DIES: &str = "82KKr3jGxU8";
const FLAWS: &str = "QCgpVfB4exQ";
const LENS: &str = "IrS_-NalXt0";
const PISTON: &str = "Gt_eLBkGRSc";
const SMALL: &str = "XrIK-8stoiE";
const THICK: &str = "y1wPdnriau4";
const THROTTLE: &str = "NXtTfJ-FG70";
const TILT: &str = "pfkIcKx1dnQ";

const SCHOOL: Origin = Web("w-foundry-safety-school", Some("1"));
const SCULPTURE: Origin = Web("w-foundry-safety-sculpture", None);
const FURNACE: Origin = Web("w-furnace-safety", None);
const MANUAL: Origin = Web("w-foundry-safety-manual", None);
const SPLASH: Origin = Web("w-splash-safety", None);
const WIKI_SAND: Origin = Web("w-wiki-sand", None);
const WIKI_METAL: Origin = Web("w-wiki-permanent", None);
const RUNNER_END: Origin = Web("w-runner-extension", Some("1"));

const fn guide(page: &'static str) -> Origin {
    Web("w-psu-sand-rules", Some(page))
}

#[rustfmt::skip]
const DRY_SAND: Step = ("pour.safe.dry.line", "pour.safe.dry.sand",
    &[SCHOOL, SCULPTURE, SPLASH, WIKI_SAND, Rule("CAST-DRY"), Video(COIN, 1767)]);
#[rustfmt::skip]
const DRY_METAL: Step = ("pour.safe.dry.line", "pour.safe.dry.metal",
    &[SCHOOL, SCULPTURE, SPLASH, Rule("CAST-DRY"), Video(DIES, 218)]);

/// The safety lines after the dry mold, the same for each mold.
#[rustfmt::skip]
const SAFETY: [Step; 5] = [
    ("pour.safe.floor.line", "pour.safe.floor.more", &[SCHOOL, SCULPTURE]),
    ("pour.safe.wear.line", "pour.safe.wear.more", &[SCHOOL, SCULPTURE, FURNACE, Video(FLAWS, 503)]),
    ("pour.safe.people.line", "pour.safe.people.more", &[SCHOOL, SCULPTURE, MANUAL]),
    ("pour.safe.water.line", "pour.safe.water.more", &[SCHOOL, SCULPTURE, FURNACE, MANUAL]),
    ("pour.safe.air.line", "pour.safe.air.more", &[SCHOOL, SCULPTURE, FURNACE]),
];

#[rustfmt::skip]
const FEEDER: Step = ("pour.feeder.line", "pour.feeder.more",
    &[Web("w-wiki-riser", None), guide("6"), Rule("CAST-RISER")]);
#[rustfmt::skip]
const WELL: Step = ("pour.well.line", "pour.well.more",
    &[Rule("CAST-WELL"), guide("9-10"), Video(FLAWS, 1038)]);

#[rustfmt::skip]
const SAND: [Step; 11] = [
    FEEDER,
    ("pour.gate.line", "pour.gate.more", &[Video(SMALL, 1071), Video(PISTON, 798), guide("6")]),
    ("pour.runner.line", "pour.runner.more",
        &[guide("10-11"), RUNNER_END, Rule("CAST-RUNNER-END"), Video(LENS, 597), Rule("CAST-GATING")]),
    WELL,
    ("pour.low.line", "pour.low.more", &[Video(SMALL, 1093), Video(THROTTLE, 1251)]),
    ("pour.basin.line", "pour.basin.more", &[guide("8-9"), Video(BASIN, 466), Video(BASIN, 988)]),
    ("pour.vent.line", "pour.vent.more", &[Video(THROTTLE, 527)]),
    ("pour.trial.line", "pour.trial.more", &[SCULPTURE, Video(LENS, 715), Video(CORES, 637), Video(BASIN, 965)]),
    ("pour.weight.line", "pour.weight.more", &[WIKI_SAND]),
    ("pour.stream.line", "pour.stream.more", &[Video(BASIN, 1113), Video(FLAWS, 689)]),
    ("pour.cool.line", "pour.cool.more", &[WIKI_SAND, Video(THICK, 986)]),
];

#[rustfmt::skip]
const METAL: [Step; 11] = [
    FEEDER,
    ("pour.runner_metal.line", "pour.runner_metal.more", &[Rule("CAST-RUNNER-END"), RUNNER_END]),
    WELL,
    ("pour.low.line", "pour.low_metal.more", &[Video(FLAWS, 737), Video(THROTTLE, 1251)]),
    ("pour.air.line", "pour.air.more", &[WIKI_METAL, Rule("CAST-VENT")]),
    ("pour.coat.line", "pour.coat.more", &[Rule("CAST-COAT"), WIKI_METAL, Video(DIES, 80)]),
    ("pour.warm.line", "pour.warm.more",
        &[WIKI_METAL, Web("w-efunda-permanent-mold", None), Video(DIES, 381)]),
    ("pour.trial_metal.line", "pour.trial_metal.more", &[SCULPTURE, Video(DIES, 591)]),
    ("pour.clamp.line", "pour.clamp.more", &[WIKI_METAL, Video(DIES, 1067)]),
    ("pour.tilt.line", "pour.tilt.more", &[Video(FLAWS, 737), Video(TILT, 31)]),
    ("pour.open.line", "pour.open.more", &[WIKI_METAL, Video(DIES, 1187)]),
];

/// A source of a step as a person reads it, with its address when it has one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Source {
    pub name: String,
    pub url: Option<String>,
}

/// One step of the advice, in the user's language.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Advice {
    pub safety: bool,
    pub line: String,
    /// What a click opens: the reason, and both sides where the sources differ.
    pub more: String,
    pub sources: Vec<Source>,
}

/// The advice with its headings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pour {
    pub title: String,
    pub intro: String,
    pub safety: String,
    pub order: String,
    /// The safety lines first, then the steps in the order of work.
    pub steps: Vec<Advice>,
}

const LEAFLET: Origin = Web("bbdino-leaflet", None);
const CHART: Origin = Web("bbdino-chart", None);
const DRAGON: Origin = Web("dragonskin", Some("1"));
const DRAGON_NV: Origin = Web("dragonskin-nv", Some("1"));
const SMOOTH_CAST: Origin = Web("smoothcast300", Some("2"));

/// Making a silicone mold and pouring into it (CamCraftLabs#961): one maker's advice for each
/// step, in our own words. The first two come before any silicone is mixed.
#[rustfmt::skip]
const SILICONE_FIRST: [Step; 2] = [
    ("pour.silicone.hardness.line", "pour.silicone.hardness.more", &[LEAFLET, CHART]),
    ("pour.silicone.cure.line", "pour.silicone.cure.more", &[LEAFLET, Rule("RESIN-INHIBIT"), DRAGON]),
];
#[rustfmt::skip]
const SILICONE: [Step; 9] = [
    ("pour.silicone.degas.line", "pour.silicone.degas.more", &[LEAFLET, CHART, DRAGON, DRAGON_NV]),
    ("pour.silicone.mix.line", "pour.silicone.mix.more", &[LEAFLET]),
    ("pour.silicone.pigment.line", "pour.silicone.pigment.more", &[LEAFLET]),
    ("pour.silicone.brush.line", "pour.silicone.brush.more", &[LEAFLET]),
    ("pour.silicone.release.line", "pour.silicone.release.more", &[LEAFLET]),
    ("pour.silicone.vibration.line", "pour.silicone.vibration.more", &[]),
    ("pour.silicone.pressure.line", "pour.silicone.pressure.more", &[SMOOTH_CAST]),
    ("pour.silicone.ready.line", "pour.silicone.ready.more", &[LEAFLET, CHART]),
    ("pour.silicone.temperature.line", "pour.silicone.temperature.more", &[LEAFLET, CHART]),
];

/// The advice for a silicone mold.
fn silicone_advice() -> Result<Pour, String> {
    let rules = rules()?;
    let first = SILICONE_FIRST.iter().map(|s| (true, s));
    let steps = first
        .chain(SILICONE.iter().map(|s| (false, s)))
        .map(|(safety, step)| told(&rules, safety, step))
        .collect::<Result<_, _>>()?;
    Ok(Pour {
        title: t("pour.silicone.title").into(),
        intro: t("pour.silicone.intro").into(),
        safety: t("pour.silicone.safety").into(),
        order: t("pour.silicone.order").into(),
        steps,
    })
}

/// The advice for a casting process in a sand mold or a metal mold, or for a silicone mold; none
/// for any other process.
pub fn advice(process: &str) -> Result<Option<Pour>, String> {
    if crate::silicone_check::is_silicone_check(process) {
        return silicone_advice().map(Some);
    }
    let (dry, work) = match process {
        "gravity-sand" => (DRY_SAND, SAND),
        "gravity-permanent" | "zamak-gravity" => (DRY_METAL, METAL),
        _ => return Ok(None),
    };
    let rules = rules()?;
    let safe = std::iter::once(&dry).chain(&SAFETY).map(|s| (true, s));
    let steps = safe
        .chain(work.iter().map(|s| (false, s)))
        .map(|(safety, step)| told(&rules, safety, step))
        .collect::<Result<_, _>>()?;
    Ok(Some(Pour {
        title: t("pour.title").into(),
        intro: t("pour.intro").into(),
        safety: t("pour.safety").into(),
        order: t("pour.order").into(),
        steps,
    }))
}

fn told(rules: &Rules, safety: bool, (line, more, from): &Step) -> Result<Advice, String> {
    let sources = from.iter().map(|f| source(rules, f));
    Ok(Advice {
        safety,
        line: t(line).into(),
        more: t(more).into(),
        sources: sources.collect::<Result<_, _>>()?,
    })
}

fn source(rules: &Rules, from: &Origin) -> Result<Source, String> {
    Ok(match from {
        Web(id, page) => {
            let entry = rules.sources.get(*id).ok_or_else(|| id.to_string())?;
            // The cite of a web page ends with its address.
            let (name, url) = match entry.cite.rfind("http") {
                Some(at) => {
                    let (name, url) = entry.cite.split_at(at);
                    (
                        name.trim_end_matches([',', ' ']).to_string(),
                        Some(url.to_string()),
                    )
                }
                None => (entry.cite.clone(), None),
            };
            let name = match page {
                Some(p) => format!("{name}, p. {p}"),
                None => name,
            };
            Source { name, url }
        }
        Rule(id) => {
            let rule = rules.rules.get(*id).ok_or_else(|| id.to_string())?;
            Source {
                name: format!("{id}: {}", rule.document()),
                url: None,
            }
        }
        Video(id, at) => Source {
            name: tr!("pour.video", at = format!("{}:{:02}", at / 60, at % 60)),
            url: Some(format!("https://youtu.be/{id}?t={at}")),
        },
    })
}
