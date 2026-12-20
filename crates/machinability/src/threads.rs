//! Threads the user names (CamCraftLabs#33) or confirms (tapped.rs, #616): standard tap, deep
//! thread, tap room in a blind hole (taproom.rs), small tap, hard material, too short to hold
//! (engage.rs, #635). Provenance: thread series from Machinery's Handbook (threads.json); limits
//! from the sources of MACH-THREAD in rules.json; the reader of designations is our own.

use crate::engage::{self, Length};
use crate::geom::V;
use crate::material::Material;
use crate::rules::{Hit, HitSpec, Rules, hit};
use crate::settings::ThreadSpec;
use crate::taproom;
use crate::text::{f1, f2, tr};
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
    serde_json::from_str(THREADS_JSON).map_err(|e| tr!("data.threads", error = e))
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

/// Reads a designation: `M6x1`, `M10`, `1/4-20 UNC`, `#10-32`, `1-1/2-6`, `1/8-27 NPT`, `M8x1 LH`.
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
    let bad = || tr!("thread.parse", spec = spec);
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
                Tap::Special(tr!(
                    "thread.pipe.pitch",
                    size = size,
                    kind = kind,
                    tpi = p.tpi,
                    given = n
                )),
            ),
            (Some(p), _) => (
                INCH / p.tpi,
                Tap::Less(
                    tr!("thread.tap.pipe", size = size, tpi = p.tpi, kind = kind),
                    tr!("thread.pipe.less"),
                ),
            ),
            (None, n) => (
                INCH / n.unwrap_or(1.0),
                Tap::Special(tr!("thread.pipe.size", size = size, kind = kind)),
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
        let (pitch, tap) = match row {
            None => (
                p.unwrap_or(0.0),
                Tap::Special(tr!("thread.metric.diameter", d = d)),
            ),
            Some(m) => {
                let pitch = p.or(m.coarse).unwrap_or(0.0);
                let less = |why, third_choice| {
                    Tap::Less(
                        tr!("thread.tap.metric", d = d, pitch = pitch),
                        tr!(if m.choice == 3 { third_choice } else { why }),
                    )
                };
                let tap = if m.coarse.is_some_and(|c| near(c, pitch)) && m.choice < 3 {
                    Tap::Common(tr!("thread.tap.coarse", d = d, pitch = pitch))
                } else if m.coarse.is_some_and(|c| near(c, pitch))
                    || m.fine.iter().any(|f| near(*f, pitch))
                {
                    less("thread.metric.fine", "thread.metric.fine_third")
                } else if m.constant.iter().any(|c| near(*c, pitch)) {
                    less("thread.metric.constant", "thread.metric.constant_third")
                } else {
                    Tap::Special(tr!("thread.metric.pitch", pitch = pitch, d = d))
                };
                (pitch, tap)
            }
        };
        if pitch <= 0.0 {
            return Err(tr!("thread.no_pitch", spec = spec, d = d));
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
    let row = row.ok_or_else(|| tr!("thread.unified.size", spec = spec, size = size))?;
    let name = |s: &str| tr!("thread.tap.unified", size = row.size, tpi = tpi, series = s);
    let is = |x: Option<f64>| x.is_some_and(|x| near(x, tpi));
    let tap = if is(row.unc) && !row.secondary {
        Tap::Common(name("UNC"))
    } else if is(row.unf) && !row.secondary {
        Tap::Common(name("UNF"))
    } else if is(row.unc) || is(row.unf) {
        Tap::Less(
            name(if is(row.unc) { "UNC" } else { "UNF" }),
            tr!("thread.unified.secondary"),
        )
    } else if is(row.unef) {
        Tap::Less(name("UNEF"), tr!("thread.unified.extra_fine"))
    } else {
        Tap::Special(tr!("thread.unified.pitch", tpi = tpi, size = row.size))
    };
    Ok(Thread::new(
        row.dia_in * INCH,
        INCH / tpi,
        tap,
        false,
        left_hand,
    ))
}

/// Where a thread is, and what named it (the settings, a hole feature, a tap drill match).
pub struct Place<'a> {
    pub at: V,
    pub faces: &'a [usize],
    pub from: &'a str,
}

impl Place<'_> {
    /// `thread M6x1 (named in the settings)`.
    pub(crate) fn text(&self, spec: &ThreadSpec) -> String {
        tr!("thread.at", thread = spec.spec, from = self.from)
    }
}

struct Out<'a> {
    rules: &'a Rules,
    spec: &'a ThreadSpec,
    tool: String,
    place: Place<'a>,
    hits: Vec<Hit>,
}

impl Out<'_> {
    fn add(
        &mut self,
        severity: Severity,
        what: String,
        measure: Option<(String, String)>,
        why: String,
    ) {
        self.hits.push(hit(
            self.rules,
            HitSpec {
                rule: "MACH-THREAD",
                severity: Some(severity),
                what: format!("{}: {what}", self.spec.spec),
                detail: self.place.text(self.spec),
                measure,
                extra: tr!("thread.extra", why = why, tool = self.tool),
                faces: self.place.faces.to_vec(),
                at: self.place.at,
            },
        ));
    }
}

/// The findings of one thread named in the settings, in a part of this material.
pub fn check(rules: &Rules, spec: &ThreadSpec, m: &Material, at: V) -> Result<Vec<Hit>, String> {
    let place = Place {
        at,
        faces: &[],
        from: &tr!("thread.from_settings"),
    };
    check_at(rules, spec, Length::Given(spec.depth), m, place)
}

/// The findings of one thread at `place`; `have` is the length MACH-THREAD-ENGAGE compares.
pub fn check_at(
    rules: &Rules,
    spec: &ThreadSpec,
    have: Length,
    m: &Material,
    place: Place,
) -> Result<Vec<Hit>, String> {
    let t = parse(&spec.spec)?;
    let tool = match &t.tap {
        Tap::Common(l) => tr!("thread.tool.standard", tap = l),
        Tap::Less(l, _) => tr!("thread.tool.other", tap = l),
        Tap::Special(_) => tr!("thread.tool.none"),
    };
    let mut o = Out {
        rules,
        spec,
        tool,
        place,
        hits: Vec::new(),
    };
    match &t.tap {
        Tap::Common(_) => {}
        Tap::Less(_, why) => o.add(Severity::Note, why.clone(), None, tr!("thread.less.why")),
        Tap::Special(why) => o.add(
            Severity::Costly,
            tr!("thread.special.what", why = why),
            None,
            tr!("thread.special.why"),
        ),
    }
    if t.left_hand {
        o.add(
            Severity::Note,
            tr!("thread.left.what"),
            None,
            tr!("thread.left.why"),
        );
    }
    if !t.pipe && t.dia_mm < 2.0 - 1e-9 {
        o.add(
            Severity::Costly,
            tr!("thread.small.what", d = f2(t.dia_mm)),
            Some((
                tr!("thread.small.measure", d = f2(t.dia_mm)),
                tr!("thread.small.limit"),
            )),
            tr!("thread.small.why"),
        );
    }
    let ratio = spec.depth / t.dia_mm;
    let hard = m.is_tough();
    if !t.pipe && ratio > 2.0 {
        let times = f1(ratio);
        let blind_hard = hard && spec.hole_depth.is_some();
        let severity = if ratio > 3.0 || blind_hard {
            Severity::Costly
        } else {
            Severity::Note
        };
        let limit = if blind_hard {
            "thread.deep.limit_blind"
        } else {
            "thread.deep.limit"
        };
        o.add(
            severity,
            tr!("thread.deep.what", depth = f1(spec.depth), ratio = times),
            Some((tr!("thread.deep.measure", ratio = times), tr!(limit))),
            tr!("thread.deep.why"),
        );
    }
    if let Some(hole) = spec.hole_depth
        && let Some(r) = taproom::check(&t, spec.depth, hole)
    {
        o.add(r.severity, r.what, r.measure, r.why);
    }
    if hard {
        o.add(
            Severity::Note,
            tr!("thread.tough.what", material = m.name),
            None,
            tr!("thread.tough.why"),
        );
    }
    o.hits
        .extend(engage::check(rules, &t, spec, have, m, &o.place));
    Ok(o.hits)
}
