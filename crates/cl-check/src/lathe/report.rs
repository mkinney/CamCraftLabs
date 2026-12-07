//! Text report and the shared finding form (CamCraftLabs#34) of the lathe
//! check. The guidance is original, in our own words; the check is described
//! in docs/clcheck-lathe.md.

use std::fmt::Write;

use findings::{Confidence, Location, Severity, Source, Suggestion, Why};

use super::check::{Finding, Kind, Output, Tolerances};

pub const ALL_KINDS: [Kind; 3] = [Kind::Gouge, Kind::RapidGouge, Kind::Leftover];

pub fn rule_id(kind: Kind) -> &'static str {
    match kind {
        Kind::Gouge => "CLCHECK-LATHE-GOUGE",
        Kind::RapidGouge => "CLCHECK-LATHE-RAPID",
        Kind::Leftover => "CLCHECK-LATHE-LEFTOVER",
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

/// X as the program writes it (a diameter) and Z, for a point (r, z).
fn xz(p: [f64; 2], diameter: bool) -> String {
    let x = if diameter { p[0] * 2.0 } else { p[0] };
    format!("X{x:.3} Z{:.3}", p[1])
}

/// One finding of the check, in the shared form.
pub fn shared(
    f: &Finding,
    case: &str,
    nc: &str,
    tol: &Tolerances,
    diameter: bool,
) -> findings::Finding {
    let (severity, what, why, limit, fixes) = match f.kind {
        Kind::Gouge => (
            Severity::WillFail,
            "The cutting insert goes into the finished profile",
            "At this move the insert is inside the turned profile of the part, so the cut removes material that belongs to the part and the part is scrapped or needs repair.",
            tol.gouge,
            vec![
                sug(
                    "Check the X and Z values of this block against the drawing, and the tool offsets of the tool (the nose radius and the tip direction)",
                    "None if the offsets were wrong; a new proof of the program otherwise",
                    true,
                ),
                sug(
                    "Leave stock on the finished profile in this operation and cut it with a finishing pass",
                    "One more pass",
                    false,
                ),
            ],
        ),
        Kind::RapidGouge => (
            Severity::Unsafe,
            "A rapid move takes the insert into the finished profile",
            "A rapid has no feed control. An insert that meets the part at rapid is a crash that can break the insert, the part and the turret.",
            tol.gouge,
            vec![sug(
                "Move the rapid out to a clearance diameter and clearance Z first, then to the next start point",
                "A little more air-cutting time",
                true,
            )],
        ),
        Kind::Leftover => (
            Severity::Costly,
            "The operation leaves material that it was meant to cut",
            "No feed move of this operation comes within the stock to leave of this point of the profile, so the part stays oversize here, and a later operation or a re-cut has to remove it.",
            0.0,
            vec![
                sug(
                    "Extend the feed move so that the insert reaches this point, or add a pass",
                    "More cutting time",
                    true,
                ),
                sug(
                    "Check that the case data for this operation (window and stock to leave) is right",
                    "None",
                    false,
                ),
            ],
        ),
    };
    let measure = if f.kind == Kind::Leftover {
        "beyond the stock to leave"
    } else {
        "into the profile"
    };
    let limit = if f.kind == Kind::Leftover {
        "the operation tolerance".to_string()
    } else {
        format!("{limit:.3} mm")
    };
    let where_ = if f.kind == Kind::Leftover {
        format!("profile point {}", xz(f.at, diameter))
    } else {
        format!("insert tip {}", xz(f.at, diameter))
    };
    findings::Finding {
        tool: "cl-check".into(),
        rule_id: rule_id(f.kind).into(),
        severity,
        what: what.into(),
        location: Location {
            file: Some(nc.into()),
            line: Some(f.line),
            block: None,
            detail: Some(format!("case {case}, operation {:?}, {where_}", f.op)),
        },
        why: Why {
            text: why.into(),
            measured: Some(format!("{:.3} mm {measure}", f.depth)),
            limit: Some(limit),
            source: Source {
                document: Some("docs/clcheck-lathe.md".into()),
                page: None,
                ncfact: None,
            },
        },
        suggestions: fixes,
        no_safe_suggestion: None,
    }
}

/// Brief text form; at most `limit` findings are listed.
pub fn text(case: &str, out: &Output, limit: usize, diameter: bool) -> String {
    let mut s = String::new();
    let st = &out.stats;
    let _ = writeln!(
        s,
        "== {case} ({} findings): {} operations, {} moves, {} samples, {} profile points, {} unreachable, smallest margin {:.3} mm",
        out.findings.len(),
        st.ops,
        st.moves,
        st.samples,
        st.profile_points,
        st.unreachable,
        st.min_margin
    );
    for f in out.findings.iter().take(limit) {
        let _ = writeln!(
            s,
            "  {:?} line {} [{}]: depth {:.3} mm at {} ({} samples)",
            f.kind,
            f.line,
            f.op,
            f.depth,
            xz(f.at, diameter),
            f.count
        );
    }
    if out.findings.len() > limit {
        let _ = writeln!(s, "  ... {} more", out.findings.len() - limit);
    }
    for n in &out.notes {
        let _ = writeln!(s, "  note: {n}");
    }
    s
}

#[cfg(test)]
#[path = "report_tests.rs"]
mod tests;
