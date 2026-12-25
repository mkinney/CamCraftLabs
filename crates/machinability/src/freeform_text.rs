//! The MACH-FREEFORM-FINISH finding, and the 3D-finish estimate added to a MACH-ODD-ANGLE finding
//! on a sloped flat face (CamCraftLabs#335). Provenance: our own wording; the numbers come from
//! freeform.rs and data/machinability/freeform.json.

use super::{RULE, Table, direction, estimate, faces, plan_area, points, stepover, table};
use crate::access::Access;
use crate::brep::Brep;
use crate::edgegeo;
use crate::geom::V;
use crate::material::Material;
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::settings::Settings;
use crate::text::{f0, f1, f2, faces_near, sentences, tr};
use findings::Severity;

/// `about 12 min at 3726 mm/min (24446 rpm, ...)`, or why no time is given.
fn time_words(t: &Table, (id, m): (&str, &Material), ball: f64, path: f64) -> String {
    let Some(feed) = t.feed(id, &m.group) else {
        return tr!("freeform.feed.none", material = m.name);
    };
    let Some((rpm, mm_min)) = feed.rate(2.0 * ball) else {
        return tr!(
            "freeform.feed.small",
            material = feed.material,
            d = f1(2.0 * ball)
        );
    };
    tr!(
        "freeform.time",
        d = f1(2.0 * ball),
        material = feed.material,
        rpm = f0(rpm),
        feed = f0(mm_min),
        source = feed.source,
        minutes = f0((path / mm_min).ceil())
    )
}

/// Costly when the 3D finish takes at least one facing pass of cutting; a small blend is a note.
pub fn severity(ratio: f64) -> Severity {
    if ratio >= 1.0 {
        Severity::Costly
    } else {
        Severity::Note
    }
}

/// The MACH-FREEFORM-FINISH finding of a part: none when it has no face finished in 3D.
pub fn check(
    rules: &Rules,
    brep: &Brep,
    acc: &Access,
    set: &[usize],
    s: &Settings,
    mat: (&str, &Material),
) -> Result<Option<Hit>, String> {
    let t = table()?;
    let (ball, h) = (s.tool_min_radius, t.scallop(s.finish_ra));
    let Some(step) = stepover(ball, h) else {
        return Ok(None);
    };
    let found: Vec<(usize, V)> = faces(brep, s, t.largest_ball_mm())
        .into_iter()
        .map(|i| (i, direction(acc, set, s, i)))
        .collect();
    let e = estimate(brep, &found, step);
    if e.area <= 0.0 {
        return Ok(None);
    }
    // The tool direction of most of the area gives the part's plan for the comparison.
    let main = found
        .iter()
        .max_by(|a, b| {
            let area = |i: usize| brep.faces.get(i).map_or(0.0, |f| f.area);
            area(a.0).total_cmp(&area(b.0))
        })
        .map_or([0.0, 0.0, 1.0], |x| x.1);
    let facing = plan_area(brep, main, brep.frame()) / (2.0 * ball);
    let ratio = if facing > 0.0 { e.path / facing } else { 0.0 };
    let severity = severity(ratio);
    let mut ids: Vec<usize> = found.iter().map(|x| x.0).collect();
    ids.sort_unstable();
    let at = edgegeo::middle(brep, &ids);
    let names: Vec<String> = ids.iter().map(|i| format!("F{i}")).collect();
    let extra = [
        tr!(
            "freeform.why",
            area = f0(e.area),
            height = f1(e.height),
            passes = e.passes,
            ball = ball,
            scallop = f1(h * 1000.0),
            step = f2(step),
            path = f0(e.path),
            ratio = f1(ratio),
            plan = f0(plan_area(brep, main, brep.frame()))
        ),
        tr!(
            "freeform.scallop",
            ratio = t.rz_per_ra,
            ra = s.finish_ra,
            source = t.rz_source
        ),
        time_words(&t, mat, ball, e.path),
    ];
    let mut out = hit(
        rules,
        HitSpec {
            rule: RULE,
            severity: Some(severity),
            what: tr!(
                "freeform.what",
                passes = e.passes,
                area = f0(e.area),
                ratio = f1(ratio)
            ),
            detail: faces_near(&names.join(", "), &p3(at)),
            measure: Some((
                tr!("freeform.measure", area = f0(e.area), passes = e.passes),
                tr!("freeform.limit"),
            )),
            extra: sentences(&extra),
            faces: ids,
            at,
        },
    );
    out.points = Some(points(rules, ratio));
    Ok(Some(out))
}

/// The 3D-finish estimate for the plane faces of a MACH-ODD-ANGLE finding, as a sentence to add
/// to its reason; empty for a hole axis or when no estimate can be made.
pub fn odd_angle_note(
    brep: &Brep,
    acc: &Access,
    set: &[usize],
    s: &Settings,
    faces: &[usize],
) -> String {
    let Ok(t) = table() else {
        return String::new();
    };
    let planes: Vec<(usize, V)> = faces
        .iter()
        .filter(|&&i| brep.faces.get(i).is_some_and(|f| f.kind == "plane"))
        .map(|&i| (i, direction(acc, set, s, i)))
        .collect();
    let (ball, h) = (s.tool_min_radius, t.scallop(s.finish_ra));
    let Some(step) = stepover(ball, h) else {
        return String::new();
    };
    let e = estimate(brep, &planes, step);
    if e.area <= 0.0 {
        return String::new();
    }
    tr!(
        "freeform.odd_angle",
        passes = e.passes,
        area = f0(e.area),
        ball = ball,
        scallop = f1(h * 1000.0),
        path = f0(e.path)
    )
}
