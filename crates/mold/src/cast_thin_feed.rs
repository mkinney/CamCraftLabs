//! CAST-THIN-FEED (CamCraftLabs#1406, part A, point 5): a thin section of a casting that no feeder
//! stands on or near, which can be padded thicker so that the feed metal reaches it. This is one
//! founder's practice with no second source, so the note gives advice and takes no points.
//! Provenance: one founder's practice, read by the automatic subtitles of the video that the rule's
//! file names; our own geometry and thin share; the reach is the feeding distance that CAST-RISER
//! cites (docs/decisions/1406-thin-feed.md).

use crate::cast::Feeder;
use crate::cast_thin_way::Ways;
use crate::catalog::{f1, faces_near, t, tr};
use crate::hit::{Hit, HitSpec, face_list, hit, p3};
use crate::rules::Rules;
use crate::sample::Field;
use machinability::geom::{Mesh, Sample, V, len, sub};

pub const RULE: &str = "CAST-THIN-FEED";

/// The thinnest place of the part that no feeder stands on or near and that the feed metal does not
/// reach through the metal ([`Ways::feeds`]), as (the point, the wall in mm, the face); None when
/// there is no such place. A feeder stands near a place when it is within `reach` times its own
/// section of it, or stands on its face.
pub fn place(
    (mesh, field): (&Mesh, &Field),
    feeders: &[Feeder],
    thin_below: f64,
    reach: f64,
    pull: V,
) -> Option<(V, f64, usize)> {
    let fed = |sm: &Sample| {
        feeders
            .iter()
            .any(|f| f.faces.contains(&sm.face) || len(sub(f.at, sm.p)) <= reach * f.section)
    };
    let mut thin: Vec<(&Sample, f64)> = field
        .samples
        .iter()
        .enumerate()
        .filter_map(|(i, sm)| Some((sm, field.wall(i)?)))
        .filter(|(sm, wall)| *wall < thin_below - 1e-9 && !fed(sm))
        .collect();
    // The thinnest first; walls that differ by a rounding stay in the order of the samples.
    thin.sort_by_key(|(_, wall)| (wall * 1e6).round() as i64);
    let mut ways = Ways::new(mesh, feeders, thin.first()?.1, pull);
    thin.into_iter()
        .find(|(sm, wall)| {
            !ways
                .as_mut()
                .is_some_and(|w| w.feeds((sm.p, sm.n, *wall), reach))
        })
        .map(|(sm, wall)| (sm.p, wall, sm.face))
}

/// The note of the part, or nothing when every thin place has a feeder near it or gets thicker
/// towards one. `feeders` are the places for a feeder on the part (the thickest place when no thick section has one).
pub fn check(
    rules: &Rules,
    mesh: &Mesh,
    field: &Field,
    feeders: &[Feeder],
    pull: V,
) -> Result<Vec<Hit>, String> {
    if feeders.is_empty() {
        return Ok(Vec::new());
    }
    let share = rules.limit(RULE, "thin_below_share")?;
    let reach = rules.limit(RULE, "fed_within_sections")?;
    let thickest = feeders.iter().map(|f| f.section).fold(0.0, f64::max);
    let thin_below = share * thickest;
    let Some((at, wall, face)) = place((mesh, field), feeders, thin_below, reach, pull) else {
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
