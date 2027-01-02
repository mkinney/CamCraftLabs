//! The Make it page (CamCraftLabs#1295): one proven way to make the part, on one sheet, for a person
//! who has never made one. The material after at most three questions, the bar to buy, each
//! clamping with its steps, the fewest tools with a careful first speed and feed, what to watch out
//! for, the finish and what to measure. Each line has a short why. It is advice: no score changes,
//! and it promises neither that a part holds nor that a program is safe.
//! Provenance: our own form and order of work; the numbers come from data/machinability/worksheet.json,
//! which names the page of each, and the setups, holds and findings from the analysis.

mod depth;
mod far;
pub mod features;
mod grip;
mod necks;
pub mod page;
mod picture;
pub mod places;
mod rims;
pub mod route;
mod slit;
pub mod steps;
pub mod stock;
mod straight;
pub mod table;
pub mod tools;
pub mod words;

use crate::access;
use crate::analysis::{Analysis, analyze};
use crate::brep::Brep;
use crate::directions::six_axes;
use crate::geom::Mesh;
use crate::material;
use crate::settings::Settings;
use crate::text::{sentences, t, tr};
use crate::walls;
use findings::Severity;
use serde::Serialize;

/// The form of the JSON: a reader checks it before it reads on.
pub const SCHEMA: &str = "machinability-worksheet/1";
/// The most findings under Watch out.
const WATCH: usize = 3;
/// Findings that the page says in its own way: the clampings, the material and the lost chips.
const SAID: [&str; 6] = [
    // The page has slower speeds of its own, for its own tools.
    crate::specs::SPINDLE_RULE,
    "MACH-SETUPS",
    "MACH-MATERIAL",
    "MACH-WASTE",
    "MACH-HOLD",
    // A rule about how strong a joint is, and not about how to cut the part.
    "MACH-HOLE-EDGE",
];

/// The three questions; `None` is not answered.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Answers {
    /// Does it carry a heavy load?
    pub load: Option<bool>,
    /// Does it get wet?
    pub wet: Option<bool>,
    /// Does something slide on it?
    pub slide: Option<bool>,
}

impl Answers {
    /// True when a question has an answer, so the page suggests the material.
    pub fn any(&self) -> bool {
        [self.load, self.wet, self.slide]
            .iter()
            .any(Option::is_some)
    }
}

/// One line of the page.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Line {
    /// The number of a step; the steps are counted through all clampings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step: Option<usize>,
    pub text: String,
    /// The small why, which opens.
    pub why: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rpm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feed_mm_min: Option<f64>,
}

impl Line {
    fn new(text: impl Into<String>, why: impl Into<String>) -> Line {
        Line {
            text: text.into(),
            why: why.into(),
            ..Line::default()
        }
    }
}

/// A part of the page with its heading.
#[derive(Debug, Clone, Serialize)]
pub struct Section {
    /// `material`, `other_way`, `setup`, `tools`, `watch`, `finish`, `check`, `unknown` or `start` or `fix_first`.
    pub id: String,
    pub title: String,
    pub lines: Vec<Line>,
    /// The part in the vise, as SVG (a clamping only).
    #[serde(skip)]
    pub picture: Option<String>,
}

/// The whole page.
#[derive(Debug, Clone, Serialize)]
pub struct Sheet {
    pub schema: &'static str,
    pub file: String,
    /// The material's id.
    pub material: String,
    /// False when something must be changed or found out first: the page then gives no steps.
    pub ready: bool,
    pub stock: stock::Stock,
    pub sections: Vec<Section>,
}

fn section(id: &str, title: &'static str, lines: Vec<Line>) -> Section {
    Section {
        id: id.into(),
        title: t(title).into(),
        lines,
        picture: None,
    }
}

/// Another way to make the part (CamCraftLabs#1296), said first when one fits. How much becomes
/// chips is left out: the line about the bar says it.
fn other_way(a: &Analysis) -> Option<Section> {
    let ways = a.other_ways.iter().filter(|w| w.id != "waste");
    let line = |w: &crate::other_ways::OtherWay| {
        let have = match w.have {
            Some(true) => t("way.have"),
            Some(false) => t("way.have_not"),
            None => "",
        };
        // The plate's advice gives the size of the part.
        let room = match w.id.as_str() {
            "plate" => t("worksheet.plate_room"),
            _ => "",
        };
        let mut text = vec![w.what.clone(), room.into(), w.detail.clone(), have.into()];
        text.retain(|x| !x.is_empty());
        Line {
            source: (!w.sources.is_empty()).then(|| w.sources.join("; ")),
            ..Line::new(sentences(&text), w.cost.clone())
        }
    };
    let mut lines: Vec<Line> = ways.map(line).collect();
    if lines.is_empty() {
        return None;
    }
    let milled = t("worksheet.milled.why");
    lines.push(Line::new(t("worksheet.milled"), milled));
    Some(section("other_way", "way.heading", lines))
}

/// The page for the part. The tool may come from all six sides, since the page says how to turn
/// the part; the answers pick the material, and without an answer it is the one of the settings.
/// A part at an angle is laid along its own sides first, so the page is that of the straight part.
pub fn make(file: &str, brep: &Brep, s: &Settings, answers: &Answers) -> Result<Sheet, String> {
    let mut s = s.clone();
    let lies = straight::Straight::of(brep);
    s.directions = lies.sides();
    if answers.any() {
        s.material = stock::choose(answers).into();
    }
    // The findings name their places as the drawing has them; all the rest is for the straight part.
    let mut a = analyze(file, brep, &s)?;
    lies.turn_setups(&mut a);
    let brep = lies.part.as_ref().unwrap_or(brep);
    let table = table::table()?;
    let row = table.materials.get(&a.material);
    let mesh = Mesh::from_brep(brep);
    // The same settings as the analysis: the material moves some limits.
    let (_, m) = material::lookup(&s.material)?;
    let mut s = material::apply(&s, &m);
    s.directions = six_axes();
    let clamps = route::route(brep, &mesh, &a, &s)?;
    let up = clamps
        .first()
        .map_or([0.0, 0.0, 1.0], |c| c.setup.direction);
    let axis = (0..3).find(|&k| up[k].abs() > 0.5).unwrap_or(2);
    let bars = row.and_then(|r| r.bars.as_ref());
    let full = stock::full_size(brep);
    let stock = stock::block(brep, full, axis, bars);
    let mut sections = Vec::new();
    sections.extend(other_way(&a));
    let lines = stock::lines((&a.material, row), answers, &stock)?;
    sections.push(section("material", "worksheet.title.material", lines));

    let mut all: Vec<features::Features> = clamps
        .iter()
        .enumerate()
        .map(|(i, c)| features::find((brep, &mesh), &a, c, &clamps[i + 1..], &s))
        .collect();
    let acc = access::compute(brep, &mesh, &s);
    let floors = walls::pocket_floors(brep, &mesh, &acc, &s);
    let widths: Vec<f64> = floors.iter().map(|f| f.width).collect();
    let mills = tools::end_mills(
        &table,
        &features::narrow(brep, &mesh, &widths, &clamps, &all),
    );
    if let Ok(mills) = &mills {
        features::cut_slits(&mut all, mills);
        let part = places::Part {
            brep,
            mesh: &mesh,
            floors: &floors,
            acc: &acc,
            directions: &s.directions,
        };
        places::share(&mut all, &clamps, &part, mills, s.max_depth_ratio);
    }
    let part = steps::Part {
        stock: &stock,
        size: full,
        pocket: all.first().is_some_and(|f| f.pocket.is_some()),
        more: clamps.len() > 2,
    };
    let held: Vec<(Line, bool)> = clamps.iter().map(|c| steps::hold(c, &part, &s)).collect();

    let mut first = fix_first(&a);
    let tall = full[axis];
    let own = mills.as_deref().unwrap_or_default();
    let far = far::Far::of(&clamps, &all, tall, own);
    match &mills {
        Err(narrow) => {
            let text = tr!("worksheet.narrow", d = tools::size(*narrow));
            first.push(Line::new(text, t("worksheet.narrow.why")));
        }
        Ok(mills) => first.extend(far.stops(mills, s.max_depth_ratio)),
    }
    // Without a known hold there is no way to show: the line says what to ask.
    let loose = held.iter().filter(|(_, sure)| !sure);
    first.extend(loose.map(|(line, _)| line.clone()));
    let ready = first.is_empty();
    // A hold that is not known names a side, and it is a side of the turned part.
    if held.iter().any(|(_, sure)| !sure) {
        first.extend(lies.line());
    }
    if ready {
        let mills = steps::Mills {
            all: mills.unwrap_or_default(),
        };
        let layer = tools::layer(row, &mills.all);
        let ask = layer.is_none().then(tools::layer_ask);
        let mut start = steps::start(&clamps, ask);
        start.splice(0..0, lies.line());
        sections.push(section("start", "worksheet.title.start", start));
        let mut used = steps::Used::default();
        let mut step = 0;
        let titles = [
            "worksheet.title.first",
            "worksheet.title.turn",
            "worksheet.title.side",
        ];
        for (i, ((c, f), (hold, _))) in clamps.iter().zip(&all).zip(held).enumerate() {
            let mut lines = vec![hold];
            for mut l in steps::steps(c, f, &part, &mills, &mut used) {
                step += 1;
                l.step = Some(step);
                lines.push(l);
            }
            let title = titles[i.min(titles.len() - 1)];
            let mut part = section("setup", title, lines);
            part.picture = picture::svg(brep, &mesh, c, &stock);
            sections.push(part);
        }
        let mut lines: Vec<Line> = used
            .tools
            .iter()
            .map(|tool| tools::line(tool, far.reach(tool, &mills.all), &table, row, &a))
            .collect();
        lines.extend(layer);
        lines.extend(tools::coolant(&used.tools, &a, row));
        lines.push(Line::new(t("worksheet.listen"), t("worksheet.listen.why")));
        sections.push(section("tools", "worksheet.title.tools", lines));
    } else {
        // Nobody buys a bar for a part that is not ready.
        let buy = sections.iter_mut().filter(|x| x.id == "material");
        buy.for_each(|x| x.lines.truncate(1));
        sections.push(section("fix_first", "worksheet.title.fix_first", first));
    }
    if ready {
        sections.push(section("watch", "worksheet.title.watch", watch(&a, row)));
        sections.push(section("finish", "worksheet.title.finish", finish(row)));
        let mut plan = [full[(axis + 1) % 3], full[(axis + 2) % 3]];
        plan.sort_by(f64::total_cmp);
        let lines = steps::check((&clamps, &all), plan, tall, stock::beside(brep));
        sections.push(section("check", "worksheet.title.check", lines));
    }
    let unknown = t("worksheet.unknown.list");
    let lines = vec![Line::new(unknown, t("worksheet.unknown.list.why"))];
    sections.push(section("unknown", "worksheet.title.unknown", lines));
    Ok(Sheet {
        schema: SCHEMA,
        file: file.into(),
        material: a.material.clone(),
        ready,
        stock,
        sections,
    })
}

/// A finding in one line. What stops the part names its place; what to watch out for is its title
/// with the first fix, and the place is under the why.
fn said(a: &Analysis, g: &crate::groups::Group, stops: bool) -> Option<Line> {
    let f = g.findings.first().and_then(|&i| a.report.findings.get(i))?;
    let fix = f.suggestions.first();
    let fix = fix.map_or(String::new(), |x| tr!("worksheet.watch.fix", fix = x.fix));
    // The finding starts with its title already.
    let what = tr!("worksheet.watch.line", what = f.what);
    let why = f.why.text.clone();
    Some(if stops {
        Line::new(what, sentences(&[why, fix]))
    } else {
        let title = tr!("worksheet.watch.line", what = g.title);
        Line::new(sentences(&[title, fix]), sentences(&[what, why]))
    })
}

/// What stops the part from being made as it is drawn.
fn fix_first(a: &Analysis) -> Vec<Line> {
    let bad = |g: &&crate::groups::Group| {
        g.severity == Severity::WillFail || g.severity == Severity::Unsafe
    };
    a.groups
        .iter()
        .filter(bad)
        .filter_map(|g| said(a, g, true))
        .collect()
}

/// The findings that cost most, in the order of the score table, and never none: a page without a
/// warning would read as a promise.
fn watch(a: &Analysis, row: Option<&table::Row>) -> Vec<Line> {
    let rules = a.deductions.iter().map(|d| &d.rule_id);
    let rules = rules.filter(|r| !SAID.contains(&r.as_str()));
    let groups = rules.filter_map(|r| a.groups.iter().find(|g| g.rule_id == *r));
    let care = row.and_then(|r| r.care.clone().map(|c| Line::new(c, r.reason.clone())));
    let found = groups.filter_map(|g| said(a, g, false));
    let mut out: Vec<Line> = care.into_iter().chain(found).take(WATCH).collect();
    if out.is_empty() {
        out.push(Line::new(
            t("worksheet.watch.none"),
            t("worksheet.watch.none.why"),
        ));
    }
    out
}

/// Deburr first, then what suits the material.
fn finish(row: Option<&table::Row>) -> Vec<Line> {
    let mut out = vec![Line::new(
        t("worksheet.finish.deburr"),
        t("worksheet.finish.deburr.why"),
    )];
    out.push(match row {
        Some(r) => Line {
            source: r.finish_source.clone(),
            ..Line::new(
                sentences(&[r.finish.clone(), r.finish_effect.clone()]),
                t("worksheet.finish.why"),
            )
        },
        None => Line::new(t("worksheet.finish.ask"), t("worksheet.finish.why")),
    });
    out
}
