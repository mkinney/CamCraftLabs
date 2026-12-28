//! CAST-THIN-FEED (CamCraftLabs#1406, part A, point 5): a thin section of a casting that no feeder
//! stands on or near, which can be padded thicker so that the feed metal reaches it. This is one
//! founder's practice with no second source, so the note gives advice and takes no points.
//! Provenance: one founder's practice, read by the automatic subtitles of the video that the rule's
//! file names; our own geometry and thin share; the reach is the feeding distance that CAST-RISER
//! cites (docs/decisions/1406-thin-feed.md).

use crate::cast::Feeder;
use crate::catalog::{f1, faces_near, t, tr};
use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::rules::Rules;
use crate::sample::Field;
use machinability::geom::{V, len, sub};

pub const RULE: &str = "CAST-THIN-FEED";

/// The thinnest place of the part that no feeder stands on or near, as (the point, the wall in
/// mm, the face); None when every thin place has a feeder near it. A feeder stands near a place
/// when it is within `reach` times its own section of it, or stands on its face.
pub fn place(
    field: &Field,
    feeders: &[Feeder],
    thin_below: f64,
    reach: f64,
) -> Option<(V, f64, usize)> {
    let mut least: Option<(V, f64, usize)> = None;
    for (i, sm) in field.samples.iter().enumerate() {
        let Some(wall) = field.wall(i) else {
            continue;
        };
        if wall >= thin_below - 1e-9 {
            continue;
        }
        let fed = feeders
            .iter()
            .any(|f| f.faces.contains(&sm.face) || len(sub(f.at, sm.p)) <= reach * f.section);
        if fed {
            continue;
        }
        if least.as_ref().is_none_or(|(_, w, _)| wall < *w - 1e-9) {
            least = Some((sm.p, wall, sm.face));
        }
    }
    least
}

/// The note of the part, or nothing when every thin place has a feeder near it. `feeders` are
/// the places for a feeder on the part (the thickest place when no thick section has one).
pub fn check(rules: &Rules, field: &Field, feeders: &[Feeder]) -> Result<Vec<Hit>, String> {
    if feeders.is_empty() {
        return Ok(Vec::new());
    }
    let share = rules.limit(RULE, "thin_below_share")?;
    let reach = rules.limit(RULE, "fed_within_sections")?;
    let thickest = feeders.iter().map(|f| f.section).fold(0.0, f64::max);
    let thin_below = share * thickest;
    let Some((at, wall, face)) = place(field, feeders, thin_below, reach) else {
        return Ok(Vec::new());
    };
    let what = tr!(
        "cast_thin_feed.what",
        at = p3(at),
        wall = f1(wall),
        faces = face_list(&[face]),
        limit = f1(thin_below)
    );
    Ok(vec![hit(
        rules,
        HitSpec {
            rule: RULE,
            severity: None,
            what,
            detail: faces_near(&[face], at),
            measure: None,
            extra: t("cast_thin_feed.more").to_string(),
            first_fix: None,
            faces: vec![face],
            at,
        },
    )])
}
