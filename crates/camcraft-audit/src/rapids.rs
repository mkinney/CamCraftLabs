//! The rapids of the posted program against the stock (PRJ-NC-04,
//! CamCraftLabs#93): a rapid whose tool tip runs through material that no
//! earlier cut of the program can have opened. Provenance: our own geometry
//! on the program's own moves (RS-274 G0, read by `crate::nc`) and the
//! project's own stock and tools; no outside limit.
//!
//! The check is one-sided on purpose. It reports only what is certain: the
//! tip is inside the stock block, and no earlier cutting move came within
//! its tool's radius at that height or lower. A near miss, and a rapid over
//! an opened place, are not reported.

use findings::{Finding, Severity};

use crate::audit_project::{Spec, build};
use crate::cached::{Opened, inside, points};
use crate::heights::Frames;
use crate::nc::Program;
use crate::posted::OpHeights;

/// The distance between two tested points of a rapid, mm.
const STEP: f64 = 0.5;

/// The findings, one for each operation. The caller has already left out the
/// programs that are not plain 3-axis milling.
pub(crate) fn check(
    label: &str,
    prog: &Program,
    frames: &Frames,
    ops: &[OpHeights],
) -> Vec<Finding> {
    let Some(block) = frames.block else {
        return Vec::new();
    };
    // Every tool's radius must be known: an unknown one could have opened
    // the place.
    let Some(radii) = ops
        .iter()
        .map(|o| o.radius)
        .collect::<Option<Vec<f64>>>()
        .filter(|r| !r.is_empty())
    else {
        return Vec::new();
    };
    let widest = radii.iter().copied().fold(0.0, f64::max);
    let shift = frames.wcs.unwrap_or([0.0; 3]);
    let part = |p: [f64; 3]| std::array::from_fn(|i| p[i] + shift[i]);
    let mut opened = Opened::default();
    // `(operation, first line, the point, count)`.
    let mut hits: Vec<(String, usize, [f64; 3], usize)> = Vec::new();
    for m in &prog.moves {
        if !m.known {
            if m.rapid {
                continue;
            }
            // A cut from a place the program does not state: what it opened
            // is not known, so nothing after it can be judged.
            break;
        }
        let (from, to) = (part(m.from), part(m.to));
        let owner =
            m.op.as_deref()
                .and_then(|s| crate::program_checks::section_owner(s, ops));
        if !m.rapid {
            let arc = m
                .arc
                .map(|(c, ccw)| ([c[0] + shift[0], c[1] + shift[1]], ccw));
            let r = owner.and_then(|o| o.radius).unwrap_or(widest);
            opened.cut(from, to, arc, r);
            continue;
        }
        let Some(p) = points(from, to, None, STEP)
            .into_iter()
            .find(|p| inside(*p, block) && !opened.at(*p))
        else {
            continue;
        };
        let name = owner.map_or("(no operation)", |o| o.name.as_str());
        match hits.iter_mut().find(|h| h.0 == name) {
            Some(h) => h.3 += 1,
            None => hits.push((name.to_string(), m.line, p, 1)),
        }
    }
    hits.into_iter()
        .map(|(op, line, p, n)| {
            build(label, Spec {
                rule: "PRJ-NC-04",
                severity: Severity::WillFail,
                what: format!("operation `{op}` runs {n} rapid(s) through stock that no earlier cut has opened"),
                detail: format!("operation {op}, NC line {line}"),
                why: "A rapid moves at the machine's full rate and is not a cut: where the stock is still solid, the tool strikes it, which breaks the tool and can move the part.".into(),
                values: Some((
                    format!("tool tip at X{:.3} Y{:.3} Z{:.3} in the part frame", p[0], p[1], p[2]),
                    format!("above the stock top {:.3}, or where a cut has already been", block.1[2]),
                )),
                fixes: vec![
                    ("Raise the rapid above the stock, and enter the material at a feed (plunge, ramp or helix).", "A slower entry takes more time."),
                    ("Check that the stock of the project is the stock on the machine, and that the operation that opens this place runs first.", "A changed order can add a tool change."),
                ],
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Each half of the quaternion of a quarter turn about Z.
    const HALF: f64 = std::f64::consts::FRAC_1_SQRT_2;

    fn frames(extra: Option<serde_json::Value>) -> Frames {
        let mut ents = vec![json!({ "kind": "stock", "translation": [0.0, 0.0, 0.0],
            "rotation": [0.0, 0.0, 0.0, 1.0],
            "stock": { "box": { "dx": 40.0, "dy": 40.0, "dz": 10.0 } } })];
        ents.extend(extra);
        Frames::new(&ents)
    }

    fn run(nc: &str, frames: &Frames) -> Vec<Finding> {
        let op = OpHeights {
            name: "P".into(),
            kind: "pocket".into(),
            clearance: Some(25.0),
            has_retract: false,
            radius: Some(3.0),
        };
        check("p.camproj", &crate::nc::read(nc), frames, &[op])
    }

    const HEAD: &str = "(OPERATION: P - P)\nG90\nG00 X0. Y0. Z25.\n";

    #[test]
    fn a_rapid_into_solid_stock_is_reported_once_for_its_operation() {
        let f = run(
            &format!("{HEAD}G00 Z5.\nG01 X10. F600.\nG00 Z25.\nG00 X-10.\nG00 Z5.\n"),
            &frames(None),
        );
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(f[0].rule_id, "PRJ-NC-04");
        assert!(f[0].what.contains("2 rapid(s)"), "{}", f[0].what);
        assert_eq!(
            f[0].location.detail.as_deref(),
            Some("operation P, NC line 4")
        );
    }

    #[test]
    fn a_rapid_back_into_an_opened_place_is_clean() {
        // The plunge opens X0 Y0 down to Z5; the rapid returns to Z5 there.
        let opened = format!("{HEAD}G01 Z5. F600.\nG00 Z25.\nG00 X2. Y0.\nG00 Z5.\n");
        assert!(run(&opened, &frames(None)).is_empty());
        // One millimetre deeper than the cut is solid again.
        let deeper = format!("{HEAD}G01 Z5. F600.\nG00 Z25.\nG00 X2. Y0.\nG00 Z4.\n");
        assert_eq!(run(&deeper, &frames(None)).len(), 1);
    }

    #[test]
    fn a_full_circle_opens_its_ring_with_or_without_an_end_point() {
        // A plunge at X10 Y0 to Z5, a full circle about X0 Y0, and a rapid
        // down at another place.
        let way = |circle: &str, x: f64, y: f64| {
            format!(
                "{HEAD}G00 X10.\nG01 Z5. F600.\n{circle}\nG00 Z25.\nG00 X{x:.1} Y{y:.1}\nG00 Z5.\n"
            )
        };
        for circle in ["G03 I-10. J0.", "G02 I-10.", "G03 X10. Y0. I-10. J0."] {
            assert!(
                run(&way(circle, 0.0, 10.0), &frames(None)).is_empty(),
                "{circle}"
            );
            // The middle of the ring and a place outside it are still solid.
            for (x, y) in [(0.0, 0.0), (0.0, 16.0)] {
                let f = run(&way(circle, x, y), &frames(None));
                assert_eq!(f.len(), 1, "{circle} at X{x} Y{y}");
                assert_eq!(f[0].rule_id, "PRJ-NC-04");
            }
        }
    }

    #[test]
    fn a_rapid_beside_the_stock_is_clean() {
        let beside = format!("{HEAD}G00 X30. Y0.\nG00 Z2.\nG00 Y25.\n");
        assert!(run(&beside, &frames(None)).is_empty());
    }

    #[test]
    fn a_tool_change_start_that_names_no_z_is_not_judged() {
        // After the home move the program states X and Y first and Z one
        // block later: the Z in between is not known, not zero.
        let nc = format!("{HEAD}G01 Z9. F600.\nG91 G28 Z0\nG90\nG00 X5. Y5.\nG43 H01 Z25.\n");
        assert!(run(&nc, &frames(None)).is_empty());
    }

    #[test]
    fn the_work_offset_shifts_the_program_into_the_stock() {
        let nc = format!("{HEAD}G00 Z-2.\n");
        // At the part origin Z-2 is below the stock, but the way there runs
        // through it; with the offset on top, only Z-2 (part Z8) is inside.
        let top = json!({ "kind": "wcs", "name": "G54", "translation": [0.0, 0.0, 10.0] });
        let f = run(&nc, &frames(Some(top)));
        assert_eq!(f.len(), 1);
        let nc = format!("{HEAD}G00 Z1.\n");
        let top = json!({ "kind": "wcs", "name": "G54", "translation": [0.0, 0.0, 10.0] });
        assert!(run(&nc, &frames(Some(top))).is_empty());
    }

    #[test]
    fn a_turned_work_offset_or_a_second_stock_turns_the_check_off() {
        let nc = format!("{HEAD}G00 Z5.\n");
        let turned = json!({ "kind": "wcs", "translation": [0.0, 0.0, 0.0],
            "rotation": [0.0, 0.0, HALF, HALF] });
        assert!(run(&nc, &frames(Some(turned))).is_empty());
        let flipped =
            json!({ "kind": "wcs", "translation": [0.0, 0.0, 0.0], "flip": { "x": true } });
        assert!(run(&nc, &frames(Some(flipped))).is_empty());
        let second = json!({ "kind": "stock", "translation": [0.0, 0.0, 0.0],
            "rotation": [0.0, 0.0, 0.0, 1.0],
            "stock": { "box": { "dx": 1.0, "dy": 1.0, "dz": 1.0 } } });
        assert!(run(&nc, &frames(Some(second))).is_empty());
    }
}
