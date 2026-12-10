//! Threads that the user names (a STEP file has no thread data): is there a standard tap for
//! the size and pitch, is the thread deep, has a blind hole room for the tap's chamfer, is the
//! tap small, is the material hard to tap (CamCraftLabs#33, web research pass).
//! Provenance: thread series from Machinery's Handbook (data/machinability/threads.json); the
//! limits from the sources of MACH-THREAD in rules.json; the reader of designations is our own.

use crate::geom::V;
use crate::material::Material;
use crate::rules::{Hit, HitSpec, Rules, hit};
use crate::settings::ThreadSpec;
use findings::Severity;
use serde::Deserialize;

const THREADS_JSON: &str = include_str!("../../../data/machinability/threads.json");
const INCH: f64 = 25.4;

#[derive(Deserialize)]
struct Unified {
    size: String,
    dia_in: f64,
    unc: Option<f64>,
    unf: Option<f64>,
    unef: Option<f64>,
    #[serde(default)]
    secondary: bool,
}

#[derive(Deserialize)]
struct Metric {
    d: f64,
    choice: u8,
    coarse: Option<f64>,
    fine: Vec<f64>,
    constant: Vec<f64>,
}

#[derive(Deserialize)]
struct Pipe {
    kind: String,
    size: String,
    tpi: f64,
}

#[derive(Deserialize)]
struct Table {
    unified: Vec<Unified>,
    metric: Vec<Metric>,
    pipe: Vec<Pipe>,
}

/// How easy it is to get a tap for a thread.
#[derive(Debug, Clone, PartialEq)]
pub enum Tap {
    /// A standard tap that shops keep: the label names it.
    Common(String),
    /// A standard series, but the tap is less often in stock: label and why.
    Less(String, String),
    /// No standard tap: why.
    Special(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Thread {
    pub dia_mm: f64,
    pub pitch_mm: f64,
    pub tap: Tap,
    pub pipe: bool,
    pub left_hand: bool,
}

impl Thread {
    fn new(dia_mm: f64, pitch_mm: f64, tap: Tap, pipe: bool, left_hand: bool) -> Self {
        Thread {
            dia_mm,
            pitch_mm,
            tap,
            pipe,
            left_hand,
        }
    }
}

fn table() -> Result<Table, String> {
    serde_json::from_str(THREADS_JSON).map_err(|e| format!("machinability threads.json: {e}"))
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-3
}

/// `1/4`, `3`, `1-1/2` as inches.
fn inches(t: &str) -> Option<f64> {
    let frac = |f: &str| -> Option<f64> {
        let (a, b) = f.split_once('/')?;
        let (a, b) = (a.parse::<f64>().ok()?, b.parse::<f64>().ok()?);
        (b > 0.0).then_some(a / b)
    };
    match t.split_once('-') {
        Some((whole, f)) => Some(whole.parse::<f64>().ok()? + frac(f)?),
        None if t.contains('/') => frac(t),
        None => t.parse().ok(),
    }
}

/// Reads a designation such as `M6x1`, `M10`, `1/4-20 UNC`, `#10-32`, `1-1/2-6`, `1/8-27 NPT`,
/// `G 1/4` or `M8x1 LH`.
pub fn parse(spec: &str) -> Result<Thread, String> {
    let t = table()?;
    let mut s = spec.trim().to_ascii_uppercase();
    let left_hand = s.ends_with("LH");
    if left_hand {
        s = s
            .trim_end_matches("LH")
            .trim_end_matches(['-', ' '])
            .to_string();
    }
    let bad = || format!("thread '{spec}': write it as M6x1, 1/4-20 UNC, #10-32 or G 1/4");
    let words: Vec<&str> = s.split_whitespace().collect();
    let pipe_kind = words.iter().find_map(|w| match *w {
        "NPT" | "NPTF" => Some("NPT"),
        "BSP" | "BSPT" | "BSPP" | "G" | "R" | "RC" | "RP" => Some("BSP"),
        _ => None,
    });
    if let Some(kind) = pipe_kind {
        let main = words
            .iter()
            .find(|w| w.chars().next().is_some_and(|c| c.is_ascii_digit()))
            .ok_or_else(bad)?;
        let (size, tpi) = match main.rsplit_once('-') {
            Some((a, b)) if !b.contains('/') => {
                (a.to_string(), Some(b.parse::<f64>().map_err(|_| bad())?))
            }
            _ => (main.to_string(), None),
        };
        let dia = inches(&size).ok_or_else(bad)? * INCH;
        let row = t.pipe.iter().find(|p| p.kind == kind && p.size == size);
        let (pitch, tap) = match (row, tpi) {
            (Some(p), Some(n)) if !near(p.tpi, n) => (
                INCH / n,
                Tap::Special(format!(
                    "{size} {kind} has {} threads per inch, not {n}",
                    p.tpi
                )),
            ),
            (Some(p), _) => (
                INCH / p.tpi,
                Tap::Less(
                    format!("{size}-{} {kind} pipe tap", p.tpi),
                    "a pipe tap; a taper pipe thread (NPT, R, Rc) also needs a tapered hole".into(),
                ),
            ),
            (None, n) => (
                INCH / n.unwrap_or(1.0),
                Tap::Special(format!("{size} is not a {kind} size in the table")),
            ),
        };
        return Ok(Thread::new(dia, pitch, tap, true, left_hand));
    }
    // the series word (UNC, UNF ...) is not needed: the pitch says which series it is
    let joined = s.replace(' ', "");
    let main = if s.starts_with('M') {
        joined.as_str()
    } else {
        words.first().copied().ok_or_else(bad)?
    };
    if let Some(rest) = main
        .strip_prefix('M')
        .filter(|r| r.starts_with(|c: char| c.is_ascii_digit()))
    {
        let (d, p) = match rest.split_once('X') {
            Some((d, p)) => (
                d.parse::<f64>().map_err(|_| bad())?,
                Some(p.parse::<f64>().map_err(|_| bad())?),
            ),
            None => (rest.parse::<f64>().map_err(|_| bad())?, None),
        };
        let row = t.metric.iter().find(|m| near(m.d, d));
        let label = |p: f64| format!("M{d}x{p}");
        let (pitch, tap) = match row {
            None => (
                p.unwrap_or(0.0),
                Tap::Special(format!("M{d} is not an ISO metric diameter")),
            ),
            Some(m) => {
                let pitch = p.or(m.coarse).unwrap_or(0.0);
                let third = if m.choice == 3 {
                    " (a third-choice diameter, to be avoided)"
                } else {
                    ""
                };
                let tap = if m.coarse.is_some_and(|c| near(c, pitch)) && m.choice < 3 {
                    Tap::Common(format!("{} coarse tap", label(pitch)))
                } else if m.coarse.is_some_and(|c| near(c, pitch))
                    || m.fine.iter().any(|f| near(*f, pitch))
                {
                    Tap::Less(
                        format!("{} tap", label(pitch)),
                        format!("an ISO fine or third-choice size{third}"),
                    )
                } else if m.constant.iter().any(|c| near(*c, pitch)) {
                    Tap::Less(
                        format!("{} tap", label(pitch)),
                        format!("an ISO constant-pitch size, seldom stocked{third}"),
                    )
                } else {
                    Tap::Special(format!("pitch {pitch} mm is not an ISO pitch for M{d}"))
                };
                (pitch, tap)
            }
        };
        if pitch <= 0.0 {
            return Err(format!("thread '{spec}': give the pitch, as M{d}x1"));
        }
        return Ok(Thread::new(d, pitch, tap, false, left_hand));
    }
    // Unified inch threads: SIZE-TPI, with SIZE #n, n (a number size), 1/4, 1 or 1-1/2
    let (size, tpi) = main.rsplit_once('-').ok_or_else(bad)?;
    let tpi: f64 = tpi.parse().map_err(|_| bad())?;
    let number = size
        .strip_prefix('#')
        .or_else(|| (tpi >= 24.0 && size.parse::<u32>().is_ok_and(|n| n <= 12)).then_some(size));
    let row = match number {
        Some(n) => t.unified.iter().find(|u| u.size == format!("#{n}")),
        None => {
            let d = inches(size).ok_or_else(bad)?;
            t.unified.iter().find(|u| near(u.dia_in, d))
        }
    };
    let row = row.ok_or_else(|| format!("thread '{spec}': {size} is not a Unified (UN) size"))?;
    let name = |s: &str| format!("{}-{tpi} {s} tap", row.size);
    let is = |x: Option<f64>| x.is_some_and(|x| near(x, tpi));
    let tap = if is(row.unc) && !row.secondary {
        Tap::Common(name("UNC"))
    } else if is(row.unf) && !row.secondary {
        Tap::Common(name("UNF"))
    } else if is(row.unc) || is(row.unf) {
        Tap::Less(
            name(if is(row.unc) { "UNC" } else { "UNF" }),
            "a secondary Unified size".into(),
        )
    } else if is(row.unef) {
        Tap::Less(
            name("UNEF"),
            "an extra-fine (UNEF) thread, seldom stocked".into(),
        )
    } else {
        Tap::Special(format!(
            "{tpi} threads per inch is not a UNC, UNF or UNEF pitch for {}",
            row.size
        ))
    };
    Ok(Thread::new(
        row.dia_in * INCH,
        INCH / tpi,
        tap,
        false,
        left_hand,
    ))
}

struct Out<'a> {
    rules: &'a Rules,
    spec: &'a ThreadSpec,
    tool: String,
    at: V,
    hits: Vec<Hit>,
}

impl Out<'_> {
    fn add(
        &mut self,
        severity: Severity,
        what: String,
        measure: Option<(String, String)>,
        why: &str,
    ) {
        self.hits.push(hit(
            self.rules,
            HitSpec {
                rule: "MACH-THREAD",
                severity: Some(severity),
                what: format!("{}: {what}", self.spec.spec),
                detail: format!("thread {} (named in the settings)", self.spec.spec),
                measure,
                extra: format!("{why} Tool: {}.", self.tool),
                faces: Vec::new(),
                at: self.at,
            },
        ));
    }
}

/// The findings of one thread in a part of this material.
pub fn check(rules: &Rules, spec: &ThreadSpec, m: &Material, at: V) -> Result<Vec<Hit>, String> {
    let t = parse(&spec.spec)?;
    let tool = match &t.tap {
        Tap::Common(l) => format!("a {l} (standard)"),
        Tap::Less(l, _) => format!("a {l}"),
        Tap::Special(_) => {
            "no standard tap: a thread mill, a single-point thread, or a special tap".into()
        }
    };
    let mut o = Out {
        rules,
        spec,
        tool,
        at,
        hits: Vec::new(),
    };
    match &t.tap {
        Tap::Common(_) => {}
        Tap::Less(_, why) => o.add(
            Severity::Note,
            why.clone(),
            None,
            "The tap may have to be bought for this part.",
        ),
        Tap::Special(why) => o.add(
            Severity::Costly,
            format!("not a standard thread: {why}"),
            None,
            "A special tap costs more and takes time to get; a thread mill can cut most pitches.",
        ),
    }
    if t.left_hand {
        o.add(
            Severity::Note,
            "left-hand thread".into(),
            None,
            "Left-hand taps are made, but shops seldom keep them.",
        );
    }
    if !t.pipe && t.dia_mm < 2.0 - 1e-9 {
        o.add(
            Severity::Costly,
            format!("small thread, {:.2} mm across", t.dia_mm),
            Some((
                format!("{:.2} mm", t.dia_mm),
                "2 mm (M2 or #2) or more".into(),
            )),
            "Taps under M2 or #2 break easily and are seldom offered.",
        );
    }
    let ratio = spec.depth / t.dia_mm;
    let hard = matches!(m.group.as_str(), "M" | "S");
    if !t.pipe && ratio > 2.0 {
        let blind_hard = hard && spec.hole_depth.is_some();
        let severity = if ratio > 3.0 || blind_hard {
            Severity::Costly
        } else {
            Severity::Note
        };
        o.add(
            severity,
            format!("thread {:.1} mm deep, {ratio:.1} x its diameter", spec.depth),
            Some((format!("{ratio:.1} x diameter"), if blind_hard { "2 x in a blind hole in this material".into() } else { "2 x (note), 3 x (costly)".into() })),
            "Thread engagement beyond about 1.5 to 2 diameters adds little strength, and a deep thread needs a slower tap and more care with chips.",
        );
    }
    if let Some(hole) = spec.hole_depth {
        let room = (hole - spec.depth) / t.pitch_mm;
        if hole < spec.depth - 1e-9 {
            o.add(
                Severity::Costly,
                format!(
                    "the hole ({hole} mm) is shallower than the thread ({} mm)",
                    spec.depth
                ),
                None,
                "The thread cannot be deeper than its hole.",
            );
        } else if room < 1.5 - 1e-9 {
            o.add(
                Severity::Costly,
                format!("blind hole with {room:.1} threads of room below the thread"),
                Some((format!("{room:.1} pitches"), "1.5 pitches or more (bottoming tap); 5 for a plug tap alone".into())),
                "Every tap has a tapered start that cuts no full thread: 1 to 1.5 threads on a bottoming tap, 3 to 5 on a plug tap.",
            );
        } else if room < 5.0 - 1e-9 {
            o.add(
                Severity::Note,
                format!("blind hole with {room:.1} threads of room below the thread"),
                Some((format!("{room:.1} pitches"), "5 pitches or more for a plug tap alone".into())),
                "A plug tap's tapered start is 3 to 5 threads long, so the last threads need a bottoming tap after it.",
            );
        }
    }
    if hard {
        o.add(
            Severity::Note,
            format!("tapped in {}", m.name),
            None,
            "This material work-hardens or is tough, so taps wear and break more easily: use a plug or spiral-point tap, not a taper tap, plenty of coolant, or a thread mill.",
        );
    }
    Ok(o.hits)
}
