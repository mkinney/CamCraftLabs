//! Text report and the shared finding form (CamCraftLabs#34) of the
//! multi-axis check. The guidance is original, in our own words; the checks
//! are described in docs/clcheck-multiaxis.md.

use std::fmt::Write;

use findings::{Confidence, Location, Severity, Source, Suggestion, Why};

use super::check::{Finding, Kind, Output, Tolerances};

pub const ALL_KINDS: [Kind; 4] = [
    Kind::Gouge,
    Kind::HolderPart,
    Kind::HolderStock,
    Kind::FixtureTouch,
];

pub fn rule_id(kind: Kind) -> &'static str {
    match kind {
        Kind::Gouge => "CLCHECK-MA-GOUGE",
        Kind::HolderPart => "CLCHECK-MA-HOLDER-PART",
        Kind::HolderStock => "CLCHECK-MA-HOLDER-STOCK",
        Kind::FixtureTouch => "CLCHECK-MA-FIXTURE",
    }
}

fn sug(fix: &str, trade_off: &str, sure: bool) -> Suggestion {
    Suggestion {
        fix: fix.into(),
        trade_off: trade_off.into(),
        confidence: if sure {
            Confidence::Sure
        } else {
            Confidence::Unsure
        },
    }
}

/// One finding of the check, in the shared form.
pub fn shared(f: &Finding, case: &str, nc: &str, tol: &Tolerances) -> findings::Finding {
    let (severity, what, why, measure, limit, fixes) = match f.kind {
        Kind::Gouge => (
            Severity::WillFail,
            "The cutting part of the tool goes into the part surface",
            "At this tool axis the flutes are inside the finished part, so the cut removes material that belongs to the part and the part is scrapped or needs repair.",
            "inside the part",
            tol.gouge,
            vec![
                sug(
                    "Tilt the tool axis away from the wall (change the lead or tilt angle of the operation)",
                    "A different surface finish and sometimes a different cusp height",
                    true,
                ),
                sug(
                    "Use a shorter or smaller-diameter cutter if the flutes cannot clear the wall at any allowed tilt",
                    "More passes and less rigidity",
                    false,
                ),
            ],
        ),
        Kind::HolderPart => (
            Severity::Unsafe,
            "The tool shank or holder touches the part",
            "A holder that meets the part stops the cut or breaks the tool, the part or the spindle; it is a crash, not a surface defect.",
            "inside the clearance",
            tol.clearance,
            vec![
                sug(
                    "Pull the tool out further (longer stick-out) or tilt the axis so the holder clears the part",
                    "Less rigidity with a longer tool; the tilt changes the surface the tool cuts",
                    true,
                ),
                sug(
                    "Use a slimmer holder or shrink-fit holder for this operation",
                    "A new holder to buy and set up",
                    false,
                ),
            ],
        ),
        Kind::HolderStock => (
            Severity::Costly,
            "The tool shank or holder is inside the uncut stock",
            "The check uses the whole stock block, with no cutting simulated. If earlier operations have already removed this region the move is safe, so look at the program before you change anything.",
            "inside the clearance",
            tol.clearance,
            vec![sug(
                "Check that an earlier operation removes the stock here; if it does not, pull the tool out or tilt the axis",
                "None if the stock is already cleared; a longer tool otherwise",
                false,
            )],
        ),
        Kind::FixtureTouch => (
            Severity::Unsafe,
            "The tool, shank or holder touches a fixture",
            "A tool that meets a clamp, vise or plate at feed or at rapid is a crash that can break the tool, the fixture and the spindle.",
            "inside the clearance",
            tol.clearance,
            vec![
                sug(
                    "Move the move out of the fixture's reach: raise the clearance, or change the tilt so the holder points away",
                    "A little more air-cutting time, or a different tilt",
                    true,
                ),
                sug(
                    "Move or lower the fixture if it is not needed at this part of the program",
                    "A new set-up",
                    false,
                ),
            ],
        ),
    };
    let rapid = if f.rapid {
        " (a rapid move, so the path between the two poses is assumed straight)"
    } else {
        ""
    };
    findings::Finding {
        tool: "cl-check".into(),
        rule_id: rule_id(f.kind).into(),
        severity,
        what: format!("{what} ({} against {}){rapid}", f.piece, f.obstacle),
        location: Location {
            file: Some(nc.into()),
            line: Some(f.line),
            block: None,
            detail: Some(format!(
                "case {case}, operation {:?}, tip X{:.3} Y{:.3} Z{:.3}, axis I{:.3} J{:.3} K{:.3}",
                f.op, f.tip[0], f.tip[1], f.tip[2], f.axis[0], f.axis[1], f.axis[2]
            )),
        },
        why: Why {
            text: why.into(),
            measured: Some(format!("{:.3} mm {measure}", f.depth)),
            limit: Some(format!("{limit:.3} mm")),
            source: Source {
                document: Some("docs/clcheck-multiaxis.md".into()),
                page: None,
                ncfact: None,
            },
        },
        suggestions: fixes,
        no_safe_suggestion: None,
    }
}

/// Brief text form; at most `limit` findings are listed.
pub fn text(case: &str, out: &Output, limit: usize) -> String {
    let mut s = String::new();
    let st = &out.stats;
    let _ = writeln!(
        s,
        "== {case} ({} findings): {} moves, {} poses, {:.2} s{}",
        out.findings.len(),
        st.moves,
        st.poses,
        st.seconds,
        st.coarsened.map_or(String::new(), |f| format!(
            ", sampling coarsened {f:.2}x to fit the budget"
        )),
    );
    for f in out.findings.iter().take(limit) {
        let op = if f.op.is_empty() {
            String::new()
        } else {
            format!(" [{}]", f.op)
        };
        let _ = writeln!(
            s,
            "  {:?} line {}{op}: {} against {}{} depth {:.3} mm at X{:.3} Y{:.3} Z{:.3} ({} poses)",
            f.kind,
            f.line,
            f.piece,
            f.obstacle,
            if f.rapid { " (rapid)" } else { "" },
            f.depth,
            f.tip[0],
            f.tip[1],
            f.tip[2],
            f.samples
        );
    }
    if out.findings.len() > limit {
        let _ = writeln!(s, "  ... {} more", out.findings.len() - limit);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::multiaxis::check::Stats;

    fn finding(kind: Kind) -> Finding {
        Finding {
            kind,
            line: 8,
            op: "Wall".into(),
            rapid: false,
            obstacle: "part".into(),
            piece: "flutes".into(),
            depth: 1.25,
            tip: [20.0, 2.0, 0.0],
            axis: [0.0, -0.3, 0.95],
            samples: 7,
        }
    }

    const TOL: Tolerances = Tolerances {
        gouge: 0.01,
        clearance: 0.1,
    };

    #[test]
    fn every_kind_has_its_own_valid_shared_finding() {
        let mut ids = Vec::new();
        for k in ALL_KINDS {
            let s = shared(&finding(k), "wall-run", "wall.nc", &TOL);
            assert_eq!(s.validate(), Ok(()));
            assert_eq!(s.location.line, Some(8));
            let unit = if k == Kind::Gouge {
                "inside the part"
            } else {
                "inside the clearance"
            };
            assert_eq!(s.why.measured, Some(format!("1.250 mm {unit}")));
            ids.push(s.rule_id);
        }
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), ALL_KINDS.len(), "one rule id each");
    }

    #[test]
    fn a_rapid_is_said_to_assume_a_straight_path() {
        let f = Finding {
            rapid: true,
            ..finding(Kind::FixtureTouch)
        };
        assert!(shared(&f, "c", "n.nc", &TOL).what.contains("rapid move"));
    }

    #[test]
    fn text_lists_findings_truncates_and_says_when_it_coarsened() {
        let out = Output {
            findings: vec![finding(Kind::Gouge), finding(Kind::FixtureTouch)],
            stats: Stats {
                moves: 4,
                poses: 90,
                seconds: 0.5,
                coarsened: Some(1.5),
            },
            refused: None,
        };
        let t = text("c", &out, 1);
        assert!(t.contains("== c (2 findings): 4 moves, 90 poses"));
        assert!(t.contains("coarsened 1.50x"));
        assert!(t.contains("Gouge line 8 [Wall]: flutes against part depth 1.250 mm"));
        assert!(t.contains("... 1 more"));
    }
}
