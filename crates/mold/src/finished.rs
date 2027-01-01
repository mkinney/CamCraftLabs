//! A look at a finished silicone mold as it was made (CamCraftLabs#961): the thinnest silicone, the
//! silicone between each insert and the part, and the scale of the master beside the shrinkage.
//! The mold is not designed here, and a measured thickness has no limit. The silicone under a face
//! that the cavity runs out at is in `finished_open`, the scale in `finished_scale`.
//! Provenance: our own geometry.

use crate::air_columns::open_share;
use crate::air_mesh::WELD_MM;
use crate::catalog::{f2, faces_near, t, tr};
use crate::finished_gap::{Gap, filled, gap};
use crate::finished_open::to_opening;
pub use crate::finished_scale::Scale;
use crate::finished_scale::scaled;
use crate::hit::{HitSpec, hit};
use crate::make_checks::{inside, tris};
use crate::rules::Rules;
use crate::topo::closest_on_triangle;
use findings::{Finding, Report};
use machinability::brep::{Brep, Face};
use machinability::geom::{Mesh, Tri, V, add, dot, len, scale, sub};
use serde::Serialize;
use std::collections::{BTreeSet, HashMap};

pub const INSERT_RULE: &str = "RESIN-INSERT";
pub const SCALE_RULE: &str = "RESIN-SCALE";
/// Two surfaces this near are taken as touching, mm: each mesh of the reader lies up to 0.1 mm off
/// a round surface.
pub const TOUCH_MM: f64 = 0.2;
/// A mesh with more than this share of its edge length open is not closed.
const OPEN_SHARE: f64 = 0.001;
/// The largest shrinkage that is taken, per cent; below 0 the material grows.
pub const MOST_SHRINK_PCT: f64 = 10.0;

/// A body with the name that its texts use.
pub struct Body {
    pub name: String,
    pub brep: Brep,
}

/// The bodies of one mold, in the same coordinates.
pub struct Mold {
    pub master: Body,
    /// The pieces of silicone: one, two halves, or a face coat and its backing.
    pub silicone: Vec<Body>,
    pub inserts: Vec<Body>,
    /// The part as it should come out, and the shrinkage in per cent.
    pub part: Option<(Body, f64)>,
}

/// One piece of silicone.
#[derive(Debug, Clone, Serialize)]
pub struct Piece {
    pub name: String,
    /// The faces that lie on the master, and their share of its surface.
    pub cavity: Vec<usize>,
    pub cavity_pct: f64,
    /// The faces that the cavity runs out at: the opening, the parting face, a spout, a vent, or a
    /// hole that nobody wanted.
    pub openings: Vec<usize>,
    /// From the cavity to the nearest other face, through the silicone.
    pub thinnest: Option<Gap>,
    /// The least silicone between the cavity and one of `openings`, straight in from a cavity
    /// face that does not itself meet that opening.
    pub to_opening: Option<Gap>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Cover {
    Silicone,
    /// One of the two bodies is wholly in the other.
    Within,
    /// The surfaces touch or cross.
    Touches,
    /// None of the silicone pieces lies between the two.
    NoSilicone,
    /// No silicone body was given, so nobody looked.
    Unknown,
}

#[derive(Debug, Clone, Serialize)]
pub struct Insert {
    pub name: String,
    pub cover: Cover,
    /// From the insert to the part.
    pub nearest: Gap,
}

#[derive(Debug, Clone, Serialize)]
pub struct Finished {
    pub silicone: Vec<Piece>,
    pub inserts: Vec<Insert>,
    pub scale: Option<Scale>,
    pub report: Report,
}

pub(crate) fn mesh_of(body: &Body) -> Result<Mesh, String> {
    let mesh = Mesh::from_brep(&body.brep);
    if mesh.tris.is_empty() || open_share(&body.brep) > OPEN_SHARE {
        return Err(tr!("finished.not_closed", file = body.name));
    }
    Ok(mesh)
}

/// The triangles of `mesh` on the faces that `keep` takes.
fn only(mesh: &Mesh, keep: impl Fn(usize) -> bool) -> Mesh {
    Mesh {
        tris: mesh.tris.iter().filter(|t| keep(t.face)).cloned().collect(),
        lo: mesh.lo,
        hi: mesh.hi,
        index: Default::default(),
    }
}

/// The nearest triangle of `mesh` that `p` touches.
pub(crate) fn touching(mesh: &Mesh, p: V) -> Option<&Tri> {
    let far = |t: &Tri, _: f64| len(sub(closest_on_triangle(p, t.a, t.b, t.c), p));
    let (i, _) = mesh.nearest(p, TOUCH_MM, None, far)?;
    mesh.tris.get(i)
}

/// The faces of the silicone that lie on the master. Each corner of their mesh is on it, and they
/// look into it: the outside of a very thin skin of silicone lies as near, but looks away.
fn cavity(silicone: &Body, mesh: &Mesh, master: &Mesh) -> BTreeSet<usize> {
    let on = |f: &&Face| {
        let corners = f.triangles.iter().flatten();
        let mut corners = corners.filter_map(|i| f.vertices.get(*i));
        !f.triangles.is_empty() && corners.all(|p| touching(master, *p).is_some())
    };
    let looks_in = |id: usize| {
        let own = mesh.tris.iter().filter(|t| t.face == id);
        let turned = own.filter_map(|t| {
            let mid = scale(add(t.a, add(t.b, t.c)), 1.0 / 3.0);
            // The chord of a round face can leave its middle a little farther off than its corners.
            let other = touching(master, mid).or_else(|| touching(master, t.a))?;
            Some(t.area * dot(t.n, other.n))
        });
        turned.sum::<f64>() < 0.0
    };
    let faces = silicone.brep.faces.iter().filter(on).map(|f| f.id);
    faces.filter(|id| looks_in(*id)).collect()
}

fn area(mesh: &Mesh) -> f64 {
    mesh.tris.iter().map(|t| t.area).sum()
}

fn piece(silicone: &Body, master: &Mesh) -> Result<Piece, String> {
    let mesh = mesh_of(silicone)?;
    let cavity = cavity(silicone, &mesh, master);
    let key = |p: V| p.map(|c| (c / WELD_MM).round() as i64);
    let walls = only(&mesh, |f| cavity.contains(&f));
    let others = only(&mesh, |f| !cavity.contains(&f));
    let mut rim: HashMap<[i64; 3], BTreeSet<usize>> = HashMap::new();
    for t in &walls.tris {
        for p in [t.a, t.b, t.c] {
            rim.entry(key(p)).or_default().insert(t.face);
        }
    }
    // The cavity faces at `p`. The cells beside it too: a corner can lie on the line between two.
    let rim = &rim;
    let at_rim = |p: V| {
        let k = key(p);
        let cell =
            move |n: i64| rim.get(&[k[0] + n / 9 - 1, k[1] + n / 3 % 3 - 1, k[2] + n % 3 - 1]);
        (0..27).filter_map(cell).flatten().copied()
    };
    // Each face that meets the cavity, with the cavity face that it meets.
    let mut meets: BTreeSet<(usize, usize)> = BTreeSet::new();
    for t in &others.tris {
        for p in [t.a, t.b, t.c] {
            meets.extend(at_rim(p).map(|wall| (t.face, wall)));
        }
    }
    let openings: BTreeSet<usize> = meets.iter().map(|m| m.0).collect();
    let rest = only(&others, |f| !openings.contains(&f));
    // Through the silicone, not through the air over a step: into both faces from behind.
    let within = |s: &Tri, t: &Tri, way: V| dot(way, s.n) < 0.0 && dot(way, t.n) > 0.0;
    Ok(Piece {
        name: silicone.name.clone(),
        cavity_pct: 100.0 * area(&walls) / area(master),
        thinnest: gap(&walls, &rest, within),
        to_opening: to_opening(&mesh, &cavity, &meets),
        cavity: cavity.into_iter().collect(),
        openings: openings.into_iter().collect(),
    })
}

fn insert(body: &Body, master: (&Body, &Mesh), silicone: &[Body]) -> Result<Insert, String> {
    let mesh = mesh_of(body)?;
    let nearest = gap(&mesh, master.1, |_, _, _| true)
        .ok_or_else(|| tr!("finished.not_closed", file = body.name))?;
    let (own, part) = (tris(&body.brep), tris(&master.0.brep));
    let first = |m: &Mesh| m.tris.first().map(|t| t.a);
    // Asked only of surfaces that are apart: one body is then wholly in the other, or neither is.
    let within = || {
        first(&mesh).is_some_and(|p| inside(&part, p))
            || first(master.1).is_some_and(|p| inside(&own, p))
    };
    let covered = || {
        let mut pieces = silicone.iter().map(|s| tris(&s.brep));
        pieces.any(|s| filled(&nearest, &mesh, &s))
    };
    let cover = if nearest.mm <= TOUCH_MM {
        Cover::Touches
    } else if within() {
        Cover::Within
    } else if silicone.is_empty() {
        Cover::Unknown
    } else if covered() {
        Cover::Silicone
    } else {
        Cover::NoSilicone
    };
    Ok(Insert {
        name: body.name.clone(),
        cover,
        nearest,
    })
}

fn insert_finding(rules: &Rules, i: &Insert) -> Option<Finding> {
    let what = match i.cover {
        Cover::Silicone | Cover::Unknown => return None,
        Cover::Within => t("finished.insert.within").to_string(),
        Cover::Touches => tr!("finished.insert.touches", touch = TOUCH_MM),
        Cover::NoSilicone => t("finished.insert.bare").to_string(),
    };
    let measured = match i.cover {
        Cover::Within => t("finished.insert.none").to_string(),
        _ => tr!("finished.insert.measure", gap = f2(i.nearest.mm)),
    };
    let g = &i.nearest;
    let place = faces_near(&[g.to_face], g.to);
    let mut f = hit(
        rules,
        HitSpec {
            rule: INSERT_RULE,
            severity: None,
            what,
            detail: faces_near(&[g.from_face], g.from),
            measure: Some((measured, t("finished.insert.limit").to_string())),
            extra: tr!("finished.insert.master", place = place),
            first_fix: None,
            faces: vec![g.from_face],
            at: g.from,
        },
    )
    .finding;
    f.location.file = Some(i.name.clone());
    Some(f)
}

/// Measures the bodies of a mold.
pub fn finished(rules: &Rules, m: &Mold) -> Result<Finished, String> {
    if let Some((_, pct)) = &m.part
        && (pct.is_nan() || pct.abs() > MOST_SHRINK_PCT)
    {
        return Err(tr!("cli.finished.shrink", most = MOST_SHRINK_PCT));
    }
    let mesh = mesh_of(&m.master)?;
    let master = (&m.master, &mesh);
    let pieces = m.silicone.iter().map(|s| piece(s, &mesh));
    let silicone = pieces.collect::<Result<Vec<_>, _>>()?;
    if !silicone.is_empty() && silicone.iter().all(|p| p.cavity.is_empty()) {
        return Err(tr!("finished.no_cavity", file = m.master.name));
    }
    let inserts = m.inserts.iter().map(|i| insert(i, master, &m.silicone));
    let inserts = inserts.collect::<Result<Vec<_>, _>>()?;
    let mut out: Vec<Finding> = Vec::new();
    out.extend(inserts.iter().filter_map(|i| insert_finding(rules, i)));
    let mut scale = None;
    if let Some((part, pct)) = &m.part {
        let (s, finding) = scaled(rules, master, part, *pct)?;
        out.extend(finding);
        scale = Some(s);
    }
    Ok(Finished {
        silicone,
        inserts,
        scale,
        report: Report::new(out),
    })
}
