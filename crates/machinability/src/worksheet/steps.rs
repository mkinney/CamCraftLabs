//! The clampings and their steps in words for the Make it page (CamCraftLabs#1295), and what to
//! measure before the part leaves the vise.
//! Provenance: our own wording and order, general shop practice; it promises no hold.

use super::Line;
use super::depth::{PAST, POINT};
use super::features::Features;
use super::route::{Clamp, Kind};
use super::stock::{CLEAR, Stock};
use super::tools::{Tool, fits, size};
use crate::geom::V;
use crate::holdways::{CHUCK_COLLET, SOFT_JAWS};
use crate::settings::Settings;
use crate::text::{f0, f1, sentences, t, tr};

/// How far the outline goes below the part into the rest of the block, mm. Our own choice.
pub const BELOW: f64 = 0.5;
/// The most that may come off the top before the tool gets too near to the jaws, mm: with it the
/// outline still ends more than 1 mm above them.
const SKIM_MOST: f64 = 1.0;
/// The jaws touch little of the part under this share of its length. Our own choice.
const EVEN: f64 = 0.6;

/// A hole that starts this much under the top has its depth from the top, mm.
const LOWER: f64 = 0.01;

/// The end mills of the part: the first for most of it, the last for the narrow places.
pub struct Mills {
    pub all: Vec<f64>,
}

impl Mills {
    fn first(&self) -> Tool {
        Tool::Mill(self.all.first().copied().unwrap_or_default())
    }

    fn last(&self) -> Tool {
        Tool::Mill(self.all.last().copied().unwrap_or_default())
    }

    /// The one for a round hole of `d` mm.
    fn hole(&self, d: f64) -> Tool {
        match self.all.first() {
            Some(first) if fits(*first, d) => self.first(),
            _ => self.last(),
        }
    }
}

/// What the steps used so far, through all clampings.
#[derive(Default)]
pub struct Used {
    /// The tools in the order they are used.
    pub tools: Vec<Tool>,
    /// The threads that wait until the rest of the block is off: before, the drilled hole ends in
    /// it, and the tap would run onto the bottom.
    threads: Vec<(f64, String, bool)>,
}

/// The step that taps the holes of `d` mm; `sure`: the design asks for the thread.
fn tap((d, thread, sure): (f64, String, bool), take: &mut impl FnMut(Tool) -> String) -> Line {
    let tool = Tool::Tap(thread.clone());
    let (id, name) = if sure {
        ("worksheet.step.tap", take(tool))
    } else {
        ("worksheet.step.tap.ask", tool.name())
    };
    let text = tr!(id, d = size(d), thread = thread, tool = name);
    line(text, "worksheet.step.tap.why")
}

fn line(text: String, why: &'static str) -> Line {
    Line {
        text,
        why: t(why).into(),
        ..Line::default()
    }
}

/// What the steps count from: the block, the size of the part along x, y and z, and what the first
/// clamping cut.
pub struct Part<'a> {
    pub stock: &'a Stock,
    pub size: V,
    /// The first clamping cut a pocket, which is down when the part is turned over.
    pub pocket: bool,
    /// The part is turned once more after the second clamping.
    pub more: bool,
}

impl Part<'_> {
    /// How high the part stands along `d`, and its two other sizes.
    fn stands(&self, d: V) -> (f64, [f64; 2]) {
        let k = (0..3).find(|&k| d[k].abs() > 0.5).unwrap_or(2);
        (
            self.size[k],
            [self.size[(k + 1) % 3], self.size[(k + 2) % 3]],
        )
    }
}

fn first_hold(c: &Clamp, stock: &Stock, s: &Settings) -> (Line, bool) {
    let width = f1(stock.width);
    if stock.width > s.vise_width + 1e-6 {
        let vise = f1(s.vise_width);
        let text = tr!("worksheet.hold.wide", width = width, vise = vise);
        return (line(text, "worksheet.hold.wide.why"), false);
    }
    let text = tr!(
        "worksheet.hold.block",
        side = c.setup.side,
        width = width,
        grip = f0((stock.foot - CLEAR).floor())
    );
    let why = tr!("worksheet.hold.block.why", clear = CLEAR);
    (Line::new(text, why), true)
}

/// How the part is held in `c`. False in the second place: no hold is known.
pub fn hold(c: &Clamp, part: &Part, s: &Settings) -> (Line, bool) {
    if c.kind == Kind::First {
        return first_hold(c, part.stock, s);
    }
    let turned = if c.kind == Kind::Turn {
        t("worksheet.hold.turn").to_string()
    } else {
        let (_, [a, b]) = part.stands(c.setup.direction);
        let (a, b) = (size(a.max(b)), size(a.min(b)));
        tr!("worksheet.hold.side", side = c.setup.side, a = a, b = b)
    };
    let Some(w) = &c.way else {
        let text = tr!("worksheet.hold.none", turned = turned);
        let why = if c.weak {
            "worksheet.hold.none.weak"
        } else {
            "worksheet.hold.none.why"
        };
        return (line(text, why), false);
    };
    let mut why = vec![tr!(
        "worksheet.hold.why",
        reason = w.reason,
        watch = w.watch
    )];
    let mut text = Vec::new();
    if c.kind == Kind::Turn && part.more {
        text.push(t("worksheet.hold.mark").to_string());
    }
    let (way, clear) = (&w.name, CLEAR);
    if let Some(j) = &c.jaws {
        let grip = size((j.grip_height * 10.0 + 1e-6).floor() / 10.0);
        text.push(if c.kind == Kind::Turn {
            let id = "worksheet.hold.jaws_low";
            tr!(id, turned = turned, way = way, grip = grip, clear = clear)
        } else {
            let id = "worksheet.hold.jaws";
            tr!(id, turned = turned, way = way, grip = grip)
        });
        let along: f64 = (0..3).map(|k| j.along()[k].abs() * part.size[k]).sum();
        if j.grip_length < EVEN * along {
            text.push(tr!("worksheet.hold.even", n = f0(j.grip_length.floor())));
        }
        if c.kind == Kind::Turn && part.pocket {
            text.push(t("worksheet.hold.pocket").into());
        }
        why.push(t("worksheet.hold.strip").into());
    } else {
        let id = "worksheet.hold.other";
        text.push(tr!(id, turned = turned, way = way, clear = clear));
    }
    (Line::new(sentences(&text), sentences(&why)), true)
}

/// What to have or to know before the first cut: no surprise comes in the middle of the job.
pub fn start(clamps: &[Clamp], layer: Option<Line>) -> Vec<Line> {
    let mut out = vec![
        line(
            t("worksheet.start.program").into(),
            "worksheet.start.program.why",
        ),
        line(t("worksheet.start.body").into(), "worksheet.start.body.why"),
    ];
    let held = |id: &str| {
        let mut ways = clamps.iter().filter_map(|c| c.way.as_ref());
        ways.find(|w| w.id == id)
    };
    if let Some(w) = held(SOFT_JAWS) {
        let why = tr!("worksheet.start.soft_jaws.why", reason = w.reason);
        out.push(Line::new(t("worksheet.start.soft_jaws"), why));
    }
    if let Some(w) = held(CHUCK_COLLET) {
        let why = tr!("worksheet.start.chuck.why", reason = w.reason);
        out.push(Line::new(t("worksheet.start.chuck"), why));
    }
    out.extend(layer);
    out
}

/// The steps of the clamping.
pub fn steps(c: &Clamp, f: &Features, part: &Part, mills: &Mills, used: &mut Used) -> Vec<Line> {
    let mut out = Vec::new();
    let Used { tools, threads } = used;
    let (high, _) = part.stands(c.setup.direction);
    let mut take = |tool: Tool| {
        let name = tool.name();
        match tools.iter_mut().find(|t| t.name() == name) {
            // The deepest hole of a drill sets its feed.
            Some(Tool::Drill(_, deep)) => {
                if let Tool::Drill(_, new) = tool {
                    *deep = deep.max(new);
                }
            }
            Some(_) => {}
            None => tools.push(tool),
        }
        name
    };
    let tool = take(mills.first());
    match c.kind {
        Kind::First => {
            out.push(line(
                tr!("worksheet.step.top", tool = tool, most = SKIM_MOST),
                "worksheet.step.top.why",
            ));
            let deep = f1(high + BELOW);
            let text = tr!("worksheet.step.outline", tool = tool, deep = deep);
            out.push(line(text, "worksheet.step.outline.why"));
        }
        Kind::Turn => {
            let text = tr!(
                "worksheet.step.foot",
                high = f1(high + part.stock.foot),
                tool = tool,
                tall = size(high)
            );
            out.push(line(text, "worksheet.step.foot.why"));
            out.extend(threads.drain(..).map(|thread| tap(thread, &mut take)));
        }
        Kind::Side => {}
    }
    // One end mill cuts all floors; of two, the first one those where it fits.
    let floors = match (&mills.all[..], f.share.wide) {
        ([_, _, ..], Some(wide)) => Some((mills.first(), wide)),
        _ => f.pocket.map(|deep| (mills.last(), deep)),
    };
    if let Some((mill, deep)) = floors {
        let tool = take(mill);
        let text = tr!("worksheet.step.pocket", tool = tool, deep = size(deep));
        out.push(line(text, "worksheet.step.pocket.why"));
    }
    if let ([_, _, ..], Some(_), Some(deep)) = (&mills.all[..], f.share.wide, f.share.tight) {
        let (first, tool) = (mills.first().name(), take(mills.last()));
        let id = "worksheet.step.narrow";
        let text = tr!(id, first = first, tool = tool, deep = size(deep));
        out.push(line(text, "worksheet.step.pocket.why"));
    }
    if let Some(deep) = f.share.corners {
        let (first, tool) = (mills.first().name(), take(mills.last()));
        let id = "worksheet.step.corners";
        let text = tr!(id, first = first, tool = tool, deep = size(deep));
        out.push(line(text, "worksheet.step.corners.why"));
    }
    if let Some(r) = f.share.stay {
        let first = mills.first().name();
        let text = tr!("worksheet.step.corners.stay", r = size(r), first = first);
        out.push(line(text, "worksheet.step.corners.stay.why"));
    }
    if f.opening {
        let tool = take(mills.last());
        let text = tr!("worksheet.step.opening", tool = tool);
        out.push(line(text, "worksheet.step.opening.why"));
    }
    let drilled = || f.holes.iter().filter(|h| !h.milled);
    if drilled().next().is_some() {
        let tool = take(Tool::Spot);
        let text = tr!("worksheet.step.spot", tool = tool);
        out.push(line(text, "worksheet.step.spot.why"));
    }
    for h in drilled() {
        take(Tool::Drill(h.diameter, h.depth));
        let (n, d) = (h.count, size(h.diameter));
        // With nothing behind the hole the drill goes on to the bottom: a counterbore from there may
        // not be cut yet.
        let end = if h.behind { h.end } else { high };
        let tip = f1(end + POINT * h.diameter + PAST);
        let text = match (h.through, c.kind) {
            (true, _) if h.behind => tr!("worksheet.step.drill.wall", n = n, d = d, tip = tip),
            (true, Kind::First) => tr!("worksheet.step.drill.first", n = n, d = d, tip = tip),
            (true, _) => {
                // Room for the point of the drill, and 2 mm more.
                let free = f0((POINT * h.diameter + PAST + 2.0).ceil());
                let id = "worksheet.step.drill.through";
                tr!(id, n = n, d = d, tip = tip, free = free)
            }
            // The hole starts lower than the top, in a pocket or under a counterbore.
            (false, _) if h.start > LOWER => {
                let deep = size(h.end);
                tr!("worksheet.step.drill.low", n = n, d = d, deep = deep)
            }
            (false, _) => {
                let deep = size(h.depth);
                tr!("worksheet.step.drill.blind", n = n, d = d, deep = deep)
            }
        };
        out.push(line(text, "worksheet.step.drill.why"));
        if let Some((name, sure)) = &h.thread {
            let thread = (h.diameter, name.clone(), *sure);
            if h.through && !h.behind && c.kind == Kind::First {
                threads.push(thread);
            } else {
                out.push(tap(thread, &mut take));
            }
        }
    }
    for h in f.holes.iter().filter(|h| h.milled) {
        let tool = take(mills.hole(h.diameter));
        // As for a drill: a hole that starts lower than the top has its depth from the top.
        let (id, deep) = if h.start > LOWER {
            ("worksheet.step.bore.low", h.end)
        } else {
            ("worksheet.step.bore", h.depth)
        };
        let deep = size(deep + h.below(c.kind == Kind::First));
        let (n, d) = (h.count, size(h.diameter));
        let text = tr!(id, n = n, d = d, tool = tool, deep = deep);
        out.push(line(text, "worksheet.step.bore.why"));
    }
    if f.chamfer {
        let tool = take(Tool::Chamfer);
        let text = tr!("worksheet.step.chamfer", tool = tool);
        out.push(line(text, "worksheet.step.chamfer.why"));
    }
    if !f.shaped.is_empty() {
        let text = tr!(
            "worksheet.step.shaped",
            faces = crate::plan::faces_text(&f.shaped)
        );
        out.push(line(text, "worksheet.step.shaped.why"));
    }
    let edges = "worksheet.step.edges.why";
    out.push(line(t("worksheet.step.edges").into(), edges));
    out
}

/// What to measure while the part is still in the vise: the first clamping gives the outline, its
/// holes and pockets, the second the height. `beside` is the diameter of a round side that a caliper
/// finds only beside its slots.
pub fn check(
    (clamps, all): (&[Clamp], &[Features]),
    plan: [f64; 2],
    tall: f64,
    beside: Option<f64>,
) -> Vec<Line> {
    let mut out = Vec::new();
    let sizes = tr!(
        "worksheet.check.outline",
        long = size(plan[1]),
        wide = size(plan[0])
    );
    out.push(line(sizes, "worksheet.check.why"));
    if let Some(d) = beside {
        let text = tr!("worksheet.check.round", d = size(d));
        out.push(line(text, "worksheet.check.round.why"));
    }
    if let Some(deep) = all.iter().filter_map(|f| f.pocket).reduce(f64::max) {
        let text = tr!("worksheet.check.pocket", deep = size(deep));
        out.push(line(text, "worksheet.check.why"));
    }
    let mut seen: Vec<String> = Vec::new();
    // No screw goes into a hole that waits for its thread.
    let holes = all.iter().flat_map(|f| &f.holes);
    for h in holes.filter(|h| h.thread.is_none()) {
        let d = size(h.diameter);
        if !seen.contains(&d) {
            seen.push(d);
        }
    }
    if !seen.is_empty() {
        let text = tr!("worksheet.check.holes", list = seen.join(", "));
        out.push(line(text, "worksheet.check.holes.why"));
    }
    if clamps.iter().any(|c| c.kind == Kind::Turn) {
        let text = tr!("worksheet.check.tall", tall = size(tall));
        out.push(line(text, "worksheet.check.why"));
    }
    out
}
