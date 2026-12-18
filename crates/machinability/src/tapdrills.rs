//! Standard drills beyond the plain metric and 1/64 inch steps: metric tap drills, number drills
//! and letter drills, and the thread that a tap drill size is for.
//! Provenance: L.S. Starrett, Inch/Metric Tap Drill Sizes and Decimal Equivalents, Bulletin 1317
//! (06/09), named in CamCraftLabs#611; the metric tap drill is the major diameter minus the pitch
//! (Machinery's Handbook, tapping); number and letter drills are the ANSI wire-gauge series.

const MM_PER_INCH: f64 = 25.4;

/// ISO metric threads, coarse and fine: (major diameter, pitch), mm.
const METRIC: [(f64, f64); 30] = [
    (1.6, 0.35),
    (2.0, 0.4),
    (2.5, 0.45),
    (3.0, 0.5),
    (3.5, 0.6),
    (4.0, 0.7),
    (5.0, 0.8),
    (6.0, 1.0),
    (8.0, 1.25),
    (10.0, 1.5),
    (12.0, 1.75),
    (14.0, 2.0),
    (16.0, 2.0),
    (18.0, 2.5),
    (20.0, 2.5),
    (22.0, 2.5),
    (24.0, 3.0),
    (27.0, 3.0),
    (30.0, 3.5),
    (8.0, 1.0),
    (10.0, 1.25),
    (10.0, 1.0),
    (12.0, 1.5),
    (12.0, 1.25),
    (14.0, 1.5),
    (16.0, 1.5),
    (18.0, 1.5),
    (20.0, 1.5),
    (22.0, 1.5),
    (24.0, 2.0),
];

/// Tap drills besides D−P that name a thread: (major diameter, pitch, drill), mm. M8 x 1.25 and
/// M12 x 1.75 are the rows of the table in CamCraftLabs#611 (6.7 and 10.2); 6.8 for M8 x 1.25 was
/// in the first version of this module. Add a row only with a source for the size.
const CHART_ALTERNATES: [(f64, f64, f64); 3] =
    [(8.0, 1.25, 6.7), (8.0, 1.25, 6.8), (12.0, 1.75, 10.2)];

/// Number drills No. 1 to No. 80, inch: `NUMBER[n - 1]` is No. n.
const NUMBER: [f64; 80] = [
    0.2280, 0.2210, 0.2130, 0.2090, 0.2055, 0.2040, 0.2010, 0.1990, 0.1960, 0.1935, //
    0.1910, 0.1890, 0.1850, 0.1820, 0.1800, 0.1770, 0.1730, 0.1695, 0.1660, 0.1610, //
    0.1590, 0.1570, 0.1540, 0.1520, 0.1495, 0.1470, 0.1440, 0.1405, 0.1360, 0.1285, //
    0.1200, 0.1160, 0.1130, 0.1110, 0.1100, 0.1065, 0.1040, 0.1015, 0.0995, 0.0980, //
    0.0960, 0.0935, 0.0890, 0.0860, 0.0820, 0.0810, 0.0785, 0.0760, 0.0730, 0.0700, //
    0.0670, 0.0635, 0.0595, 0.0550, 0.0520, 0.0465, 0.0430, 0.0420, 0.0410, 0.0400, //
    0.0390, 0.0380, 0.0370, 0.0360, 0.0350, 0.0330, 0.0320, 0.0310, 0.0292, 0.0280, //
    0.0260, 0.0250, 0.0240, 0.0225, 0.0210, 0.0200, 0.0180, 0.0160, 0.0145, 0.0135, //
];

/// Letter drills A to Z, inch: `LETTER[i]` is the letter `'A' + i`.
const LETTER: [f64; 26] = [
    0.234, 0.238, 0.242, 0.246, 0.250, 0.257, 0.261, 0.266, 0.272, 0.277, 0.281, 0.290,
    0.295, //
    0.302, 0.316, 0.323, 0.332, 0.339, 0.348, 0.358, 0.368, 0.377, 0.386, 0.397, 0.404,
    0.413, //
];

/// Unified inch threads (UNC and UNF) and their tap drill, inch.
const INCH_TAP: [(&str, f64); 17] = [
    ("#0-80", 3.0 / 64.0),
    ("#2-56", NUMBER[49]),
    ("#4-40", NUMBER[42]),
    ("#6-32", NUMBER[35]),
    ("#8-32", NUMBER[28]),
    ("#10-24", NUMBER[24]),
    ("#10-32", NUMBER[20]),
    ("1/4-20", NUMBER[6]),
    ("1/4-28", NUMBER[2]),
    ("5/16-18", LETTER[5]),
    ("5/16-24", LETTER[8]),
    ("3/8-16", 5.0 / 16.0),
    ("3/8-24", LETTER[16]),
    ("7/16-14", LETTER[20]),
    ("7/16-20", 25.0 / 64.0),
    ("1/2-13", 27.0 / 64.0),
    ("1/2-20", 29.0 / 64.0),
];

/// Two sizes are the same drill within this (mm), as in [`crate::holes::is_common_size`].
pub const SAME: f64 = 0.02;

/// The tap drill sizes of one metric thread, mm: the major diameter minus the pitch, and that
/// value rounded down and up to 0.1 mm (the steps of the metric drill series that charts give).
fn metric_drills(d: f64, p: f64) -> [f64; 3] {
    let x = d - p;
    [
        x,
        (x * 10.0 + 1e-6).floor() / 10.0,
        (x * 10.0 - 1e-6).ceil() / 10.0,
    ]
}

fn metric_name(d: f64, p: f64) -> String {
    let short = |v: f64| {
        let s = format!("{v:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    };
    format!("M{} x {}", short(d), short(p))
}

/// Each size of this module, mm.
pub fn sizes() -> Vec<f64> {
    let metric = METRIC.iter().flat_map(|&(d, p)| metric_drills(d, p));
    let inch = NUMBER.iter().chain(LETTER.iter()).map(|x| x * MM_PER_INCH);
    metric.chain(inch).collect()
}

/// True when `d` (mm) is one of [`sizes`].
pub fn is_standard(d: f64) -> bool {
    sizes().iter().any(|x| (d - x).abs() < SAME)
}

/// The thread that a hole of `d` (mm) is the tap drill for, as "M5 x 0.8" or "1/4-20"; the
/// metric series first, then the inch series.
///
/// A thread is named only for its own tap drill: the major diameter minus the pitch, or one of the
/// sizes in [`CHART_ALTERNATES`]. A drill that is only a rounded D−P is a common size but it is
/// not a tap drill: M1.6 x 0.35 needs at least 1.221 mm (OSG) and M2.5 x 0.45 needs 2.013 to
/// 2.138 mm (Guhring), so 1.2 and 2.0 mm name no thread.
pub fn thread_for(d: f64) -> Option<String> {
    let is_tap_drill = |m: f64, p: f64| {
        (d - (m - p)).abs() < SAME
            || CHART_ALTERNATES
                .iter()
                .any(|&(am, ap, x)| am == m && ap == p && (d - x).abs() < SAME)
    };
    let metric = METRIC
        .iter()
        .find(|&&(m, p)| is_tap_drill(m, p))
        .map(|&(m, p)| metric_name(m, p));
    metric.or_else(|| {
        INCH_TAP
            .iter()
            .find(|(_, x)| (d - x * MM_PER_INCH).abs() < SAME)
            .map(|(name, _)| (*name).to_string())
    })
}

#[cfg(test)]
#[path = "tapdrills_tests.rs"]
mod tests;
