//! The clampings and their steps in words for the Make it page (CamCraftLabs#1295), and what to
//! measure before the part leaves the vise.
//! Provenance: our own wording and order, general shop practice; it promises no hold.

use super::Line;
use super::features::{Features, Holes};
use super::route::{Clamp, Kind};
use super::stock::{CLEAR, Stock};
use super::tools::{Tool, size};
use crate::settings::Settings;
use crate::text::{f0, f1, t, tr};

/// How far the outline goes below the part into the rest of the block, mm. Our own choice.
pub const BELOW: f64 = 0.5;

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

/// How the part is held in `c`. `None` in the second place: no hold is known.
pub fn hold(c: &Clamp, stock: &Stock, s: &Settings) -> (Line, bool) {
    if c.kind == Kind::First {
        let (width, grip) = (f1(stock.width), f0((stock.foot - CLEAR).floor()));
        if stock.width > s.vise_width + 1e-6 {
            let vise = f1(s.vise_width);
            let text = tr!("worksheet.hold.wide", width = width, vise = vise);
            return (line(text, "worksheet.hold.wide.why"), false);
        }
        let text = tr!(
            "worksheet.hold.block",
            side = c.setup.side,
            width = width,
            grip = grip,
            clear = CLEAR
        );
        return (line(text, "worksheet.hold.block.why"), true);
    }
    let turned = match c.kind {
        Kind::Turn => t("worksheet.hold.turn").to_string(),
        _ => tr!("worksheet.hold.side", side = c.setup.side),
    };
    let Some(w) = &c.way else {
        let text = tr!("worksheet.hold.none", turned = turned);
        return (line(text, "worksheet.hold.none.why"), false);
    };
    let text = match &c.jaws {
        Some(j) => {
            let id = if c.kind == Kind::Turn {
                "worksheet.hold.jaws_low"
            } else {
                "worksheet.hold.jaws"
            };
            let grip = f0(j.grip_height.floor());
            tr!(
                id,
                turned = turned,
                way = w.name,
                grip = grip,
                clear = CLEAR
            )
        }
        None => tr!("worksheet.hold.way", turned = turned, way = w.name),
    };
    let mut out = line(text, "worksheet.hold.block.why");
    out.why = tr!("worksheet.hold.watch", reason = w.reason, watch = w.watch);
    (out, true)
}

/// The steps of the clamping.
pub fn steps(c: &Clamp, f: &Features, tall: f64, mills: &Mills, used: &mut Used) -> Vec<Line> {
    let mut out = Vec::new();
    let Used { tools, threads } = used;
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
                tr!("worksheet.step.top", tool = tool),
                "worksheet.step.top.why",
            ));
            let deep = f1(tall + BELOW);
            let text = tr!("worksheet.step.outline", tool = tool, deep = deep);
            out.push(line(text, "worksheet.step.outline.why"));
        }
        Kind::Turn => {
            let text = tr!("worksheet.step.foot", tool = tool, tall = size(tall));
            out.push(line(text, "worksheet.step.foot.why"));
            out.extend(threads.drain(..).map(|thread| tap(thread, &mut take)));
        }
        Kind::Side => {}
    }
    if let Some(deep) = f.pocket {
        let tool = take(mills.last());
        let text = tr!("worksheet.step.pocket", tool = tool, deep = size(deep));
        out.push(line(text, "worksheet.step.pocket.why"));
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
        let tool = take(Tool::Drill(h.diameter, h.depth));
        let (n, d) = (h.count, size(h.diameter));
        let text = match (h.through, c.kind) {
            (true, Kind::First) => tr!("worksheet.step.drill.foot", n = n, d = d, tool = tool),
            (true, _) => tr!("worksheet.step.drill.through", n = n, d = d, tool = tool),
            (false, _) => {
                let deep = size(h.depth);
                tr!(
                    "worksheet.step.drill.blind",
                    n = n,
                    d = d,
                    tool = tool,
                    deep = deep
                )
            }
        };
        out.push(line(text, "worksheet.step.drill.why"));
        if let Some((name, sure)) = &h.thread {
            let thread = (h.diameter, name.clone(), *sure);
            if h.through && c.kind == Kind::First {
                threads.push(thread);
            } else {
                out.push(tap(thread, &mut take));
            }
        }
    }
    for h in f.holes.iter().filter(|h| h.milled) {
        let tool = take(mills.last());
        let deep = if h.through && c.kind == Kind::First {
            h.depth + BELOW
        } else {
            h.depth
        };
        let (n, d, deep) = (h.count, size(h.diameter), size(deep));
        let text = tr!(
            "worksheet.step.bore",
            n = n,
            d = d,
            tool = tool,
            deep = deep
        );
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
/// holes and pockets, the second the height.
pub fn check(clamps: &[Clamp], all: &[Features], plan: [f64; 2], tall: f64) -> Vec<Line> {
    let mut out = Vec::new();
    let sizes = tr!(
        "worksheet.check.outline",
        long = size(plan[1]),
        wide = size(plan[0])
    );
    out.push(line(sizes, "worksheet.check.why"));
    if let Some(deep) = all.iter().filter_map(|f| f.pocket).reduce(f64::max) {
        let text = tr!("worksheet.check.pocket", deep = size(deep));
        out.push(line(text, "worksheet.check.why"));
    }
    let mut seen: Vec<String> = Vec::new();
    for h in all.iter().flat_map(|f| &f.holes) {
        let d = hole(h);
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

fn hole(h: &Holes) -> String {
    tr!("worksheet.check.hole", d = size(h.diameter))
}
