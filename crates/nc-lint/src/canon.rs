//! Reader for the canonical-machining-function text that an external RS-274/NGC
//! interpreter prints (the NIST RS-274/NGC canonical functions: STRAIGHT_TRAVERSE,
//! STRAIGHT_FEED, ARC_FEED, SET_FEED_RATE, SELECT_PLANE), plus its error lines.

/// One canonical move, in program units.
#[derive(Debug, Clone, PartialEq)]
pub struct CanonMove {
    pub kind: CanonKind,
    /// End point X, Y, Z, A, B, C.
    pub end: [f64; 6],
    /// Feed rate in force (for feed moves).
    pub feed: f64,
    /// Arc centre X, Y, Z (the axis normal to the plane is the end value) and
    /// counter-clockwise flag.
    pub arc: Option<([f64; 3], bool)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanonKind {
    Traverse,
    Feed,
    Arc,
    Probe,
    /// A move of an interpreter that reports end positions only (Grbl simulator).
    Unknown,
}

/// An interpreter error and the block text it names.
#[derive(Debug, Clone, PartialEq)]
pub struct CanonError {
    pub message: String,
    pub block: String,
}

/// A parsed interpreter run.
#[derive(Debug, Clone, Default)]
pub struct CanonRun {
    pub moves: Vec<CanonMove>,
    pub errors: Vec<CanonError>,
}

fn args(line: &str) -> Option<(&str, Vec<f64>)> {
    let open = line.find('(')?;
    let close = line.rfind(')')?;
    let name = line[..open].trim();
    let nums = line[open + 1..close]
        .split([',', ' '])
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse().ok())
        .collect();
    Some((name, nums))
}

/// Strips the `   12 N..... ` prefix of a canonical line.
fn canon_body(line: &str) -> Option<&str> {
    let t = line.trim_start();
    let digits = t.find(|c: char| !c.is_ascii_digit())?;
    if digits == 0 {
        return None;
    }
    t[digits..].trim_start().strip_prefix("N..... ")
}

/// Parses interpreter output. Lines that are not canonical calls come in
/// pairs: an error message, then the block it refers to.
pub fn parse(text: &str) -> CanonRun {
    let mut run = CanonRun::default();
    let mut feed = 0.0;
    let mut plane = "XY";
    let mut pending: Option<String> = None;
    for line in text.lines() {
        let Some(body) = canon_body(line) else {
            if line.trim() == "executing" || line.trim().is_empty() {
                continue;
            }
            match pending.take() {
                None => pending = Some(line.trim().to_string()),
                Some(message) => run.errors.push(CanonError {
                    message,
                    block: line.trim().to_string(),
                }),
            }
            continue;
        };
        let Some((name, a)) = args(body) else {
            continue;
        };
        match name {
            "SET_FEED_RATE" if !a.is_empty() => feed = a[0],
            "SELECT_PLANE" => {
                plane = if body.contains("PLANE_YZ") {
                    "YZ"
                } else if body.contains("PLANE_XZ") {
                    "XZ"
                } else {
                    "XY"
                }
            }
            "STRAIGHT_TRAVERSE" | "STRAIGHT_FEED" | "STRAIGHT_PROBE" if a.len() >= 6 => {
                let kind = match name {
                    "STRAIGHT_TRAVERSE" => CanonKind::Traverse,
                    "STRAIGHT_FEED" => CanonKind::Feed,
                    _ => CanonKind::Probe,
                };
                let end = [a[0], a[1], a[2], a[3], a[4], a[5]];
                run.moves.push(CanonMove {
                    kind,
                    end,
                    feed,
                    arc: None,
                });
            }
            "ARC_FEED" if a.len() >= 9 => {
                // first_end, second_end, first_axis, second_axis, rotation, axis_end, a, b, c
                let (e1, e2, c1, c2, rot, ax) = (a[0], a[1], a[2], a[3], a[4], a[5]);
                let (end, center) = match plane {
                    "YZ" => ([ax, e1, e2], [ax, c1, c2]),
                    "XZ" => ([e2, ax, e1], [c2, ax, c1]),
                    _ => ([e1, e2, ax], [c1, c2, ax]),
                };
                run.moves.push(CanonMove {
                    kind: CanonKind::Arc,
                    end: [end[0], end[1], end[2], a[6], a[7], a[8]],
                    feed,
                    arc: Some((center, rot > 0.0)),
                });
            }
            _ => {}
        }
    }
    if let Some(message) = pending {
        run.errors.push(CanonError {
            message,
            block: String::new(),
        });
    }
    run
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_feeds_arcs_and_errors() {
        let text = "executing
    1 N..... SET_FEED_RATE(300.0000)
    2 N..... STRAIGHT_FEED(1.0000, 2.0000, 3.0000, 0.0000, 0.0000, 0.0000)
Unknown g code used
G31 X0. F300.
    3 N..... SELECT_PLANE(CANON_PLANE_XZ)
    4 N..... ARC_FEED(5.0000, 6.0000, 7.0000, 8.0000, -1, 9.0000, 0.0000, 0.0000, 0.0000)
10000 N..... STRAIGHT_TRAVERSE(0.0000, 0.0000, 45.0000, 0.0000, 0.0000, 0.0000)
";
        let run = parse(text);
        assert_eq!(run.moves.len(), 3);
        assert_eq!(run.moves[0].feed, 300.0);
        assert_eq!(run.moves[1].end[..3], [6.0, 9.0, 5.0]);
        assert_eq!(run.moves[1].arc, Some(([8.0, 9.0, 7.0], false)));
        assert_eq!(run.moves[2].kind, CanonKind::Traverse);
        assert_eq!(run.errors.len(), 1);
        assert_eq!(run.errors[0].block, "G31 X0. F300.");
    }
}
