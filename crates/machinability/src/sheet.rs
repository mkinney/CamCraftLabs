//! Bent sheet-metal parts (CamCraftLabs#314): a body of one thin thickness with bends, which is
//! better cut from flat stock and bent than milled from a block (MACH-SHEET-PART), and a closed
//! fold, the inside of a hem, that no tool can enter (MACH-CLOSED-FOLD).
//! Provenance: our own geometry on the reader's faces and on ray casts through the part; the
//! limits are our own (rules.json).

use crate::access::Access;
use crate::brep::{Brep, Face};
use crate::geom::{Mesh, V, add, cross, dot, len, scale, sub, unit};
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::settings::Settings;
use crate::sheet_bend::{self, SharpBend};
use crate::text::{f0, f1, f2, one_or, tr};
use crate::walls::samples_of;

/// Least share of the surface area whose thickness is the sheet thickness: the rest are the
/// narrow edge faces of the sheet, where a ray runs along the sheet.
pub const SHEET_SHARE: f64 = 0.8;
/// The sheet is thin against the part: at most this share of the middle size of the part's box.
pub const SHEET_THIN: f64 = 0.1;

/// A part of one thickness with bends.
#[derive(Debug, Clone, PartialEq)]
pub struct Sheet {
    /// The sheet thickness in mm (the area-weighted median of the thickness behind each face).
    pub thickness: f64,
    /// Share of the surface area at that thickness (0 to 1).
    pub share: f64,
    /// The bends: the inside (concave) and the outside (convex) cylinder face of each.
    pub bends: Vec<(usize, usize)>,
    /// The bends with no inside radius (sheet_bend.rs).
    pub sharp: Vec<SharpBend>,
    /// The faces with the thickness of the sheet behind them.
    pub skins: Vec<usize>,
}

/// Thickness behind a face point: the distance into the part to the next face.
pub(crate) fn depth_behind(mesh: &Mesh, p: V, n: V) -> Option<f64> {
    let o = add(p, scale(n, -1e-3));
    mesh.hit(o, scale(n, -1.0)).map(|(t, _)| t + 1e-3)
}

/// The thickness tolerance of one sheet: 5 % of it, at least 0.02 mm.
pub(crate) fn tol(t: f64) -> f64 {
    (0.05 * t).max(0.02)
}

/// The part as a bent sheet, when it is one: the thickness behind most of its surface is one
/// value, small against the part, and it has bends (a concave cylinder face with a convex one
/// on the same axis, its radius larger by the thickness, that do not go all the way round; or a
/// sharp inside edge with an outside round of the thickness about it).
/// `thin` is the limit, [`SHEET_THIN`] for the rules.
pub fn detect(brep: &Brep, mesh: &Mesh, acc: &Access, thin: f64) -> Option<Sheet> {
    // (thickness, area it stands for)
    let mut probes: Vec<(f64, f64)> = Vec::new();
    for f in &brep.faces {
        let idx = samples_of(acc, f.id);
        let found: Vec<f64> = idx
            .iter()
            .filter_map(|&i| depth_behind(mesh, acc.samples[i].p, acc.samples[i].n))
            .collect();
        if found.is_empty() {
            continue;
        }
        let w = f.area / idx.len() as f64;
        probes.extend(found.into_iter().map(|t| (t, w)));
    }
    let total: f64 = probes.iter().map(|p| p.1).sum();
    if total <= 0.0 {
        return None;
    }
    probes.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut acc_w = 0.0;
    let t = probes.iter().find_map(|&(t, w)| {
        acc_w += w;
        (acc_w >= total / 2.0).then_some(t)
    })?;
    let share = probes
        .iter()
        .filter(|p| (p.0 - t).abs() <= tol(t))
        .map(|p| p.1)
        .sum::<f64>()
        / total;
    if share < SHEET_SHARE || !is_thin(brep, t, thin) {
        return None;
    }
    let bends = bends(brep, t);
    let sharp = sheet_bend::sharp(brep, t);
    (!bends.is_empty() || sharp.iter().any(|b| b.round)).then_some(Sheet {
        thickness: t,
        share,
        bends,
        sharp,
        skins: crate::sheet_skins::skins(brep, mesh, acc, t),
    })
}

/// Whether the thickness `t` is at most the share `thin` of the middle size of the part's box.
pub fn is_thin(brep: &Brep, t: f64, thin: f64) -> bool {
    let (lo, hi) = brep.bbox();
    let mut size = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
    size.sort_by(f64::total_cmp);
    t <= thin * size[1]
}

/// Distance of point `p` from the line through `o` along unit `a`.
pub(crate) fn off_axis(p: V, o: V, a: V) -> f64 {
    let d = sub(p, o);
    len(sub(d, scale(a, dot(d, a))))
}

pub(crate) fn cylinder(f: &Face) -> Option<(V, V, f64, bool)> {
    match (f.kind.as_str(), f.origin, f.axis, f.radius, f.concave) {
        ("cylinder", Some(o), Some(a), Some(r), Some(c)) if r > 0.0 => Some((o, unit(a), r, c)),
        _ => None,
    }
}

/// The angle that a cylinder face turns through, from its area and its length along the axis.
pub(crate) fn sweep(brep: &Brep, f: &Face, a: V, r: f64) -> f64 {
    let l = brep.extent(f, a);
    if l > 1e-9 { f.area / (r * l) } else { 0.0 }
}

/// The bends of a sheet of thickness `t`: pairs (inside, outside) of cylinder faces.
fn bends(brep: &Brep, t: f64) -> Vec<(usize, usize)> {
    let near = 0.1 * t + 0.01;
    let mut out = Vec::new();
    for inner in &brep.faces {
        let Some((o, a, r, true)) = cylinder(inner) else {
            continue;
        };
        if sweep(brep, inner, a, r) > 1.9 * std::f64::consts::PI {
            continue; // a whole tube, not a bend
        }
        let outside = brep.faces.iter().filter_map(|f| {
            let (o2, a2, r2, concave) = cylinder(f)?;
            let off = off_axis(o2, o, a);
            let fits = !concave && dot(a, a2).abs() > 0.999 && (r2 - r - t).abs() <= near;
            (fits && off <= near).then_some(((off * 1e3).round(), f))
        });
        // the nearest axis: two bends of a rolled eye may lie closer together than `near`
        if let Some((_, x)) = outside.min_by(|a, b| a.0.total_cmp(&b.0)) {
            out.push((inner.id, x.id));
        }
    }
    out
}

/// MACH-SHEET-PART: the part is a bent sheet.
pub fn sheet_hit(rules: &Rules, brep: &Brep, sh: &Sheet) -> Hit {
    let mut faces: Vec<usize> = sh.bends.iter().flat_map(|&(a, b)| [a, b]).collect();
    faces.extend(sh.sharp.iter().flat_map(|b| b.faces));
    faces.sort_unstable();
    faces.dedup();
    let at = sh
        .bends
        .first()
        .and_then(|b| brep.faces.get(b.0))
        .map(|f| brep.centre(f))
        .or(sh.sharp.first().map(|b| b.at))
        .unwrap_or_default();
    let n = sh.bends.len() + sh.sharp.len();
    hit(
        rules,
        HitSpec {
            rule: "MACH-SHEET-PART",
            severity: None,
            what: tr!(
                one_or(n, "sheet.what.one", "sheet.what.other"),
                t = f2(sh.thickness),
                n = n
            ),
            detail: tr!("bend.at", faces = format!("{faces:?}"), at = p3(at)),
            measure: Some((
                tr!(
                    one_or(n, "sheet.measure.one", "sheet.measure.other"),
                    percent = f0(sh.share * 100.0),
                    t = f2(sh.thickness),
                    n = n
                ),
                tr!("sheet.limit", percent = f0(SHEET_THIN * 100.0)),
            )),
            extra: tr!("sheet.why"),
            faces,
            at,
        },
    )
}

/// One gap that a closed fold makes: the two facing walls and the fold.
#[derive(Debug, Clone, PartialEq)]
pub struct Fold {
    pub fold: usize,
    pub walls: [usize; 2],
    pub gap: f64,
    /// From the open side of the gap to the fold, in mm.
    pub depth: f64,
    /// Along the fold, in mm.
    pub length: f64,
    /// Every face of the gap: the pieces of the two walls, then the pieces of the fold.
    pub faces: Vec<usize>,
}

/// The faces next to any of `faces` across an edge, not in `faces`.
pub(crate) fn neighbours(brep: &Brep, faces: &[usize]) -> Vec<usize> {
    let mut ids: Vec<usize> = brep
        .edges
        .iter()
        .filter(|e| e.faces.iter().any(|f| faces.contains(f)))
        .flat_map(|e| e.faces.iter().copied())
        .filter(|f| !faces.contains(f))
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

/// The concave cylinder faces of one fold: every concave piece on the same axis line with the
/// same radius as `c` (a CAD kernel may split a fold into several faces).
fn fold_pieces(brep: &Brep, c: &Face) -> Vec<usize> {
    let Some((o, a, r, true)) = cylinder(c) else {
        return Vec::new();
    };
    brep.faces
        .iter()
        .filter(|f| {
            cylinder(f).is_some_and(|(o2, a2, r2, concave)| {
                // within the precision of a STEP file's text, not only of one kernel
                concave
                    && dot(a, a2).abs() > 0.999
                    && (r2 - r).abs() < 1e-4 * r.max(1.0)
                    && off_axis(o2, o, a) < 1e-4 * r.max(1.0)
            })
        })
        .map(|f| f.id)
        .collect()
}

/// A plane face and the faces of the same plane joined to it across edges (a kernel may split
/// one wall into several faces).
pub(crate) fn wall_pieces(brep: &Brep, w: &Face) -> Vec<usize> {
    let (Some(o), n) = (w.origin, unit(w.normal)) else {
        return vec![w.id];
    };
    let same = |f: &Face| {
        f.kind == "plane"
            && dot(unit(f.normal), n) > 0.9999
            && f.origin.is_some_and(|p| dot(sub(p, o), n).abs() < 1e-6)
    };
    let mut out = vec![w.id];
    loop {
        let more: Vec<usize> = neighbours(brep, &out)
            .into_iter()
            .filter(|&i| brep.faces.get(i).is_some_and(same))
            .collect();
        if more.is_empty() {
            return out;
        }
        out.extend(more);
    }
}

/// Extent of several faces together along a direction.
fn extent_of(brep: &Brep, faces: &[usize], d: V) -> f64 {
    let (mut lo, mut hi) = (f64::MAX, f64::MIN);
    for v in faces
        .iter()
        .filter_map(|&i| brep.faces.get(i))
        .flat_map(|f| f.vertices.iter())
    {
        lo = lo.min(dot(*v, d));
        hi = hi.max(dot(*v, d));
    }
    if lo > hi { 0.0 } else { hi - lo }
}

/// Gaps closed on one side by a concave fold: a concave cylinder (its pieces together) whose
/// neighbours include two planes that face each other across a gap narrower than the smallest
/// tool, deeper and longer than `max_depth_ratio` times the gap (so a tool as narrow as the gap
/// cannot reach either): the inside of a hem.
pub fn folds(brep: &Brep, s: &Settings) -> Vec<Fold> {
    let tool = 2.0 * s.tool_min_radius;
    let mut out: Vec<Fold> = Vec::new();
    for c in &brep.faces {
        let Some((ax, a, r, true)) = cylinder(c) else {
            continue;
        };
        let pieces = fold_pieces(brep, c);
        // each fold once, from its first piece
        if pieces.first() != Some(&c.id) {
            continue;
        }
        let next = neighbours(brep, &pieces);
        // a wall is next to the fold, or tangent to it where it touches it (a kernel may leave a
        // sliver face between them)
        let tangent = |f: &Face| {
            f.origin.is_some_and(|o| {
                (dot(sub(ax, o), unit(f.normal)) - r).abs() < 1e-3
                    && f.vertices.iter().any(|v| off_axis(*v, ax, a) < r + 1e-3)
            })
        };
        let walls: Vec<&Face> = brep
            .faces
            .iter()
            .filter(|f| f.kind == "plane" && f.origin.is_some())
            .filter(|f| next.contains(&f.id) || tangent(f))
            .collect();
        for (i, w1) in walls.iter().enumerate() {
            for w2 in &walls[i + 1..] {
                let (Some(o1), Some(o2)) = (w1.origin, w2.origin) else {
                    continue;
                };
                let (n1, n2) = (unit(w1.normal), unit(w2.normal));
                if dot(n1, n2) > -0.999 || dot(n1, a).abs() > 1e-3 {
                    continue;
                }
                // each wall lies in front of the other: they face each other across the gap
                let gap = dot(sub(o2, o1), n1);
                if gap <= 1e-6 || gap >= tool - 1e-6 || dot(sub(o1, o2), n2) <= 1e-6 {
                    continue;
                }
                let (p1, p2) = (wall_pieces(brep, w1), wall_pieces(brep, w2));
                let across = unit(cross(a, n1));
                let depth = extent_of(brep, &p1, across).min(extent_of(brep, &p2, across));
                let length = extent_of(brep, &pieces, a);
                if depth.min(length) > s.max_depth_ratio * gap {
                    let mut pair = [w1.id, w2.id];
                    pair.sort_unstable();
                    let mut faces = p1;
                    faces.extend(p2);
                    faces.extend(pieces.iter().copied());
                    // one gap is one fold, even when its pieces did not group as one
                    if let Some(f) = out.iter_mut().find(|f| f.walls == pair) {
                        for i in faces {
                            if !f.faces.contains(&i) {
                                f.faces.push(i);
                            }
                        }
                        continue;
                    }
                    out.push(Fold {
                        fold: c.id,
                        walls: pair,
                        gap,
                        depth,
                        length,
                        faces,
                    });
                }
            }
        }
    }
    out
}

/// MACH-CLOSED-FOLD: one finding for each closed fold.
pub fn fold_hits(rules: &Rules, brep: &Brep, folds: &[Fold], s: &Settings) -> Vec<Hit> {
    let tool = 2.0 * s.tool_min_radius;
    folds
        .iter()
        .map(|f| {
            let at = brep
                .faces
                .get(f.fold)
                .map(|c| brep.centre(c))
                .unwrap_or_default();
            hit(
                rules,
                HitSpec {
                    rule: "MACH-CLOSED-FOLD",
                    severity: None,
                    what: tr!(
                        "fold.what",
                        a = f.walls[0],
                        b = f.walls[1],
                        gap = f2(f.gap),
                        depth = f1(f.depth),
                        fold = f.fold
                    ),
                    detail: tr!("fold.at", face = f.fold, at = p3(at)),
                    measure: Some((
                        tr!("fold.measure", gap = f2(f.gap), depth = f1(f.depth)),
                        tr!("fold.limit", tool = tool),
                    )),
                    extra: tr!(
                        "fold.why",
                        tool = tool,
                        gap = f2(f.gap),
                        reach = f1(f.depth.min(f.length)),
                        ratio = s.max_depth_ratio
                    ),
                    faces: f.faces.clone(),
                    at,
                },
            )
        })
        .collect()
}
