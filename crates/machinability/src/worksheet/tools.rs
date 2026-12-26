//! The tools of the Make it page (CamCraftLabs#1295): the fewest that make the part, in common
//! sizes, and for each a careful first speed and feed from the table's sources. A tool with no
//! number in the table says what to look up.
//! Provenance: rpm = 12 x surface speed / (pi x diameter) and feed = feed per tooth x teeth x rpm
//! are textbook formulas; the numbers and their pages are in data/machinability/worksheet.json; the
//! choice of the tools is our own.

use super::Line;
use super::table::{Row, Table, inch};
use crate::analysis::Analysis;
use crate::coolant::Coolant;
use crate::text::{f0, f1, sentences, t, tr};

/// An end mill is at most this share of the narrowest place, so that it can move in it. Our own.
const ROOM: f64 = 0.9;
/// The first end mill is no smaller than this when a second one does the narrow places, inches.
const STRONG: f64 = 0.25;
/// A cut deeper than this many diameters needs a long tool; a drill feeds slower from there.
const LONG: f64 = 3.0;
/// The share of the feed for a drill in a deep hole (the drill source, sheet 2), and for one with
/// no flood coolant (sheets 5 and 9).
const DEEP_FEED: f64 = 0.5;
const DRY_FEED: f64 = 0.6;

#[derive(Debug, Clone, PartialEq)]
pub enum Tool {
    /// An end mill, by its size in inches.
    Mill(f64),
    Spot,
    /// A drill, by its size in mm, and the deepest hole it makes.
    Drill(f64, f64),
    Tap(String),
    Chamfer,
}

impl Tool {
    pub fn name(&self) -> String {
        match self {
            Tool::Mill(d) => tr!("worksheet.tool.mill", inch = inch(*d), mm = f1(d * 25.4)),
            Tool::Spot => t("worksheet.tool.spot").into(),
            Tool::Drill(d, _) => tr!("worksheet.tool.drill", d = size(*d)),
            Tool::Tap(thread) => tr!("worksheet.tool.tap", thread = thread),
            Tool::Chamfer => t("worksheet.tool.chamfer").into(),
        }
    }
}

/// A size in mm with no more decimals than it needs.
pub fn size(x: f64) -> String {
    let text = format!("{x:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// The end mills for places as narrow as `narrow` (mm): one that fits all of them, or a strong one
/// and a small one; `Err` with the narrowest place when no end mill of the table fits it.
pub fn end_mills(table: &Table, narrow: &[f64]) -> Result<Vec<f64>, f64> {
    let least = narrow.iter().copied().fold(f64::MAX, f64::min);
    let fits = |d: &&f64| **d * 25.4 <= ROOM * least + 1e-6;
    let best = table.end_mills_in.iter().rev().find(fits).ok_or(least)?;
    Ok(if *best >= STRONG {
        vec![*best]
    } else {
        vec![STRONG, *best]
    })
}

/// What to say when the outline goes deeper than `most` diameters of the first end mill; none when
/// it reaches.
pub fn too_far(mills: &[f64], reach: f64, most: f64) -> Option<Line> {
    let d = *mills.first()?;
    (reach > most * d * 25.4).then(|| {
        let tool = Tool::Mill(d).name();
        let text = tr!("worksheet.too_far", reach = f0(reach.ceil()), tool = tool);
        let most = f0(most);
        Line::new(text, tr!("worksheet.too_far.why", most = most))
    })
}

/// What a tool starts with.
struct Start {
    rpm: f64,
    /// Inches per minute.
    feed: f64,
    /// The speed of the table, before the careful share and the machine's limit.
    full: f64,
}

/// Down to a round number that a person types.
fn down(x: f64) -> f64 {
    let step = if x >= 200.0 { 10.0 } else { 5.0 };
    (x / step).floor() * step
}

/// The start for a tool of `d` inches at `sfm` and `per_turn` inches of feed; none when the
/// machine cannot turn so slowly.
fn start(table: &Table, a: &Analysis, sfm: f64, d: f64, per_turn: f64) -> Option<Start> {
    let full = 12.0 * sfm / (std::f64::consts::PI * d);
    let limit = |f: &Option<crate::specs::Fact>| f.as_ref().map(|f| f.value);
    let (low, top) = a
        .machine
        .as_ref()
        .map_or((None, None), |m| (limit(&m.min_rpm), limit(&m.max_rpm)));
    let mut rpm = down((full * table.start_share).min(top.unwrap_or(f64::MAX)));
    if let Some(low) = low.filter(|low| rpm < *low) {
        if low > full {
            return None;
        }
        rpm = low;
    }
    (rpm > 0.0).then_some(Start {
        rpm,
        feed: rpm * per_turn,
        full,
    })
}

/// The line of `tool`: its name, and the first speed and feed or what to look up.
pub fn line(tool: &Tool, reach: f64, table: &Table, row: Option<&Row>, a: &Analysis) -> Line {
    let name = tool.name();
    let (found, source, mut why) = match (tool, row) {
        (Tool::Mill(d), Some(r)) => {
            let at = table.end_mills_in.iter().position(|x| x == d);
            let ipt = at.and_then(|i| r.mill.ipt.get(i));
            let found = ipt.and_then(|ipt| start(table, a, r.mill.sfm, *d, ipt * r.mill.flutes));
            let why = tr!("worksheet.mill.why", flutes = f0(r.mill.flutes));
            (found, Some(&r.mill.source), why)
        }
        (Tool::Drill(mm, deep), Some(r)) => {
            let d = mm / 25.4;
            let fits = |f: &&super::table::DrillFeed| d <= f.up_to_in + 1e-6;
            let mut feed = table.drill_feed.iter().find(fits).map(|f| f.ipr);
            if *deep > LONG * mm + 1e-6 {
                feed = feed.map(|f| f * DEEP_FEED);
            }
            if a.coolant != Coolant::Flood {
                feed = feed.map(|f| f * DRY_FEED);
            }
            let found = feed.and_then(|ipr| start(table, a, r.drill_sfm, d, ipr));
            (
                found,
                Some(&r.drill_source),
                t("worksheet.drill.why").into(),
            )
        }
        (Tool::Tap(_), _) => (None, None, t("worksheet.step.tap.why").into()),
        _ => (None, None, t("worksheet.look_up.why").into()),
    };
    let flutes = row.map_or(0.0, |r| r.mill.flutes);
    // Half of its size at a time: our own careful choice.
    let peck = if let Tool::Drill(mm, _) = tool {
        mm / 2.0
    } else {
        0.0
    };
    let text = match (&found, tool) {
        (Some(s), Tool::Mill(_)) => tr!(
            "worksheet.mill.start",
            tool = name,
            flutes = f0(flutes),
            rpm = f0(s.rpm),
            mm = f0(s.feed * 25.4),
            inch = f1(s.feed)
        ),
        (Some(s), _) => tr!(
            "worksheet.drill.start",
            tool = name,
            peck = f1(peck),
            rpm = f0(s.rpm),
            mm = f0(s.feed * 25.4),
            inch = f1(s.feed)
        ),
        (None, Tool::Tap(_)) => tr!("worksheet.tap.start", tool = name),
        (None, _) => tr!("worksheet.look_up", tool = name),
    };
    if let Some(s) = &found {
        why = sentences(&[why, tr!("worksheet.values.why", full = f0(down(s.full)))]);
    }
    let long = match tool {
        Tool::Mill(d) if reach > LONG * d * 25.4 => tr!("worksheet.mill.long", reach = f0(reach)),
        Tool::Mill(_) => tr!("worksheet.mill.reach", reach = f0(reach.ceil())),
        _ => String::new(),
    };
    Line {
        text: sentences(&[text, long]),
        why,
        source: found.as_ref().and(source).map(|s| match tool {
            Tool::Mill(_) => format!("{s}; {}", table.start_source),
            _ => s.clone(),
        }),
        rpm: found.as_ref().map(|s| s.rpm),
        feed_mm_min: found.as_ref().map(|s| (s.feed * 25.4).round()),
        ..Line::default()
    }
}

/// How deep each layer is: a quarter of the table's limit for a slot. None when no source gives a
/// limit; [`layer_ask`] then says what to look up.
pub fn layer(row: Option<&Row>, mills: &[f64]) -> Option<Line> {
    let mill = &row?.mill;
    let most = mill.slot_depth? * mills.last()? * 25.4;
    Some(Line {
        text: tr!("worksheet.layer", first = f1(most / 4.0)),
        why: tr!("worksheet.layer.why", most = f1(most)),
        source: Some(mill.slot_source.clone()?),
        ..Line::default()
    })
}

/// What stands in for [`layer`] when no source gives a limit.
pub fn layer_ask() -> Line {
    Line::new(t("worksheet.layer.ask"), t("worksheet.layer.ask.why"))
}

/// What the numbers want of the coolant: some materials are not cut without it, and the drill feeds
/// are for coolant that runs unless the settings say otherwise.
pub fn coolant(tools: &[Tool], a: &Analysis, row: Option<&Row>) -> Option<Line> {
    if row.is_some_and(|r| r.coolant_only) {
        let why = t("worksheet.coolant.only.why");
        return Some(Line::new(t("worksheet.coolant.only"), why));
    }
    let drills = tools.iter().any(|t| matches!(t, Tool::Drill(..)));
    let line = || Line::new(t("worksheet.coolant"), t("worksheet.coolant.why"));
    (drills && a.coolant == Coolant::Flood).then(line)
}
