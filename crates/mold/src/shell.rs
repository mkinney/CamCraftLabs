//! Whether the rigid shell of a silicone mold (the mother mold) comes off the silicone
//! (CamCraftLabs#961): for each half its way off, what stands in that way, and how much of the
//! surface that it shares with the silicone has no draft.
//! The halves come off in the order in which they are given. A half that is off is in nobody's way.
//! Provenance: our own geometry (`shell_hook`).

use crate::air_columns::open_share;
use crate::catalog::{f1, faces_near, t, tr};
use crate::finished::{Body, TOUCH_MM, touching};
use crate::hit::{HitSpec, hit};
use crate::rules::Rules;
use crate::sample::spacing_at;
use crate::settings::{direction, label};
use crate::shell_hook::{Hook, held_area, hook};
use crate::shell_points::points;
use findings::{Finding, Report};
use machinability::geom::{Mesh, Sample, V, dot};
use serde::Serialize;
use std::collections::BTreeMap;

pub const RULE: &str = "RESIN-SHELL";
/// Less draft than this counts as none, degrees: our own cut for the mesh of the reader, no limit.
pub const STRAIGHT_DEG: f64 = 1.0;
/// About this many points on each body, each with the area that it stands for.
const POINTS: f64 = 4000.0;
/// The points of a small body are not nearer to each other than this, mm.
const SPACING_MM: f64 = 0.5;
/// A mesh with more than this share of its edge length open is not closed.
const OPEN_SHARE: f64 = 0.001;
/// Two surfaces that touch look at each other when their normals are nearer to opposite than to
/// square: a side wall at the edge of the silicone does not lie on it.
const FACING: f64 = -0.5;
/// Two ways off are equally free when what stands in them differs by less than this share of the
/// surface on the silicone.
const SAME_SHARE: f64 = 0.001;
/// The ways that are tried for a half without a pull of its own.
const WAYS: [V; 6] = [
    [0.0, 0.0, 1.0],
    [0.0, 0.0, -1.0],
    [1.0, 0.0, 0.0],
    [-1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, -1.0, 0.0],
];

/// One rigid piece of the shell, and the way it comes off when the user gives one.
pub struct Half {
    pub body: Body,
    pub pull: Option<V>,
}

/// Something in the way of a half.
#[derive(Debug, Clone, Serialize)]
pub struct InWay {
    /// The body that stands in the way.
    pub name: String,
    /// True for a later half of the shell, false for silicone.
    pub rigid: bool,
    #[serde(flatten)]
    pub hook: Hook,
}

#[derive(Debug, Clone, Serialize)]
pub struct Off {
    pub name: String,
    pub pull: V,
    /// True when the pull was chosen here, not given.
    pub chosen: bool,
    /// The surface that lies on the silicone, mm2.
    pub contact_mm2: f64,
    /// The share of it with less than [`STRAIGHT_DEG`] of draft along the pull, per cent, and the
    /// faces of which that is more than half. A place that leans the wrong way is in it.
    pub straight_pct: f64,
    pub straight: Vec<usize>,
    pub in_way: Vec<InWay>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Shell {
    pub halves: Vec<Off>,
    pub report: Report,
}

/// A body made ready: its mesh and the points on it.
struct Solid<'a> {
    name: &'a str,
    mesh: Mesh,
    points: Vec<Sample>,
}

fn solid(body: &Body) -> Result<Solid<'_>, String> {
    let mesh = Mesh::from_brep(&body.brep);
    if mesh.tris.is_empty() || open_share(&body.brep) > OPEN_SHARE {
        return Err(tr!("shell.not_closed", file = body.name));
    }
    let points = points(&mesh, spacing_at(&mesh, SPACING_MM, POINTS));
    Ok(Solid {
        name: &body.name,
        mesh,
        points,
    })
}

/// The points of a half that lie on the silicone and face it.
fn contact(half: &Solid, silicone: &[Solid]) -> Vec<Sample> {
    let on = |p: &Sample, s: &Solid| touching(&s.mesh, p.p).is_some_and(|t| dot(t.n, p.n) < FACING);
    let points = half.points.iter();
    let points = points.filter(|p| silicone.iter().any(|s| on(p, s)));
    points.copied().collect()
}

/// What stands in the way of `half` along `pull`.
fn in_way(half: &Solid, pull: V, silicone: &[Solid], later: &[Solid]) -> Vec<InWay> {
    let soft = silicone.iter().map(|s| (s, false));
    let all = soft.chain(later.iter().map(|s| (s, true)));
    let found = all.filter_map(|(still, rigid)| {
        Some(InWay {
            name: still.name.into(),
            rigid,
            hook: hook(&half.mesh, (&still.mesh, &still.points), pull)?,
        })
    });
    found.collect()
}

/// The way with the least in it. Of ways that are as free, the one that the surface on the
/// silicone looks away from most: a half leaves the side that it covers.
fn best(half: &Solid, on: &[Sample], silicone: &[Solid], later: &[Solid]) -> V {
    let area: f64 = on.iter().map(|p| p.w).sum();
    let mut best: Option<(f64, f64, V)> = None;
    for pull in WAYS {
        let others = silicone.iter().chain(later);
        let held: f64 = others.map(|s| held_area(&half.mesh, &s.points, pull)).sum();
        let away: f64 = on.iter().map(|p| -p.w * dot(p.n, pull)).sum();
        let better = best.is_none_or(|(h, a, _)| {
            if (held - h).abs() <= SAME_SHARE * area {
                away > a + SAME_SHARE * area
            } else {
                held < h
            }
        });
        if better {
            best = Some((held, away, pull));
        }
    }
    best.map_or(WAYS[0], |(_, _, pull)| pull)
}

/// The share of the points with no draft along `pull`, per cent, and the faces that are mostly so.
/// A point of the half looks at the silicone, so it has draft when it looks against the pull. One
/// that looks along the pull leans the wrong way: that is less than no draft, and counts here too.
fn straight(on: &[Sample], pull: V) -> (f64, Vec<usize>) {
    let least = STRAIGHT_DEG.to_radians().sin();
    let mut faces: BTreeMap<usize, (f64, f64)> = BTreeMap::new();
    for p in on {
        let (all, flat) = faces.entry(p.face).or_default();
        *all += p.w;
        if dot(p.n, pull) > -least {
            *flat += p.w;
        }
    }
    let sum = faces
        .values()
        .fold((0.0, 0.0), |s, f| (s.0 + f.0, s.1 + f.1));
    let mostly = faces.iter().filter(|(_, (all, flat))| *flat > all / 2.0);
    (100.0 * sum.1 / sum.0, mostly.map(|(id, _)| *id).collect())
}

fn finding(rules: &Rules, off: &Off, w: &InWay) -> Finding {
    let (depth, pull) = (f1(w.hook.depth_mm), label(off.pull));
    let (what, extra) = if w.rigid {
        let what = tr!("shell.rigid.what", other = w.name, pull = pull);
        (what, t("shell.rigid.extra"))
    } else {
        let what = tr!("shell.soft.what", other = w.name, pull = pull);
        (what, t("shell.soft.extra"))
    };
    let mut f = hit(
        rules,
        HitSpec {
            rule: RULE,
            severity: None,
            what,
            detail: faces_near(&w.hook.faces, w.hook.at),
            measure: Some((
                tr!("shell.measure", depth = depth),
                tr!("shell.limit", touch = TOUCH_MM),
            )),
            extra: extra.to_string(),
            first_fix: None,
            faces: w.hook.faces.clone(),
            at: w.hook.at,
        },
    )
    .finding;
    f.location.file = Some(off.name.clone());
    f
}

/// Looks at each half of a shell round its silicone, all in the same coordinates.
pub fn shell(rules: &Rules, silicone: &[Body], halves: &[Half]) -> Result<Shell, String> {
    let silicone = silicone.iter().map(solid).collect::<Result<Vec<_>, _>>()?;
    let solids = halves.iter().map(|h| solid(&h.body));
    let solids = solids.collect::<Result<Vec<_>, _>>()?;
    let mut out = Vec::new();
    for (i, (half, own)) in halves.iter().zip(&solids).enumerate() {
        let later = solids.get(i + 1..).unwrap_or_default();
        let on = contact(own, &silicone);
        if on.is_empty() {
            return Err(tr!("shell.apart", file = own.name));
        }
        // Only a half without a pull gets one from here: a given pull with no direction is refused.
        let pull = match half.pull {
            None => best(own, &on, &silicone, later),
            Some(p) => direction(p)
                .ok_or_else(|| tr!("settings.direction.zero", text = format!("{p:?}")))?,
        };
        let (straight_pct, straight) = straight(&on, pull);
        out.push(Off {
            name: own.name.into(),
            pull,
            chosen: half.pull.is_none(),
            contact_mm2: on.iter().map(|p| p.w).sum(),
            straight_pct,
            straight,
            in_way: in_way(own, pull, &silicone, later),
        });
    }
    let each =
        |o: &Off| -> Vec<Finding> { o.in_way.iter().map(|w| finding(rules, o, w)).collect() };
    let findings = out.iter().flat_map(each).collect();
    Ok(Shell {
        halves: out,
        report: Report::new(findings),
    })
}
