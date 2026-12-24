//! MACH-SHEET-HOLE (CamCraftLabs#641): holes, webs, tabs and corners of a bent sheet part that are
//! too small for the punch or too close to an edge or a bend.
//! Provenance: our own geometry; the limits (in sheet thicknesses) are those of the metal stampings
//! chapter named in data/machinability/rules.json, as CamCraftLabs#641 states them; the least hole
//! of a material that names more (alloy and stainless steel: 2 t) is its `pierce_k` (Bralla, Design
//! for Manufacturability Handbook, 2nd ed., Fig. 3.2.16, p. 3.29; CamCraftLabs#589).

use crate::brep::Brep;
use crate::cyl::CylGroup;
use crate::geom::{Mesh, V, add, dot, len, scale, sub, unit};
use crate::machines::short;
use crate::material::Material;
use crate::rules::{self, Hit, HitSpec, Rules, hit_with};
use crate::sheet::{Sheet, cylinder, off_axis};
use crate::sheet_corners::Corners;
use crate::sheet_flat::{Border, Leg, Seg, bend_at, legs};
use crate::text::{f1, f2, tr};
use std::collections::{BTreeMap, BTreeSet};

/// The limits, in sheet thicknesses (the least hole is the material's, `Material::pierce`).
const HOLE_WEB: f64 = 2.0;
const EDGE_WEB: f64 = 1.0;
const BEND: f64 = 1.5;
const TAB: f64 = 1.5;
/// A value this much under its limit still passes (the rounding of a part's own numbers), in mm.
pub(crate) const SLACK: f64 = 0.01;
/// The rays start this far inside the material.
const START: f64 = 1e-3;

/// Every finding of the rule on a part that is a bent sheet of the material `m`.
pub fn check(rules: &Rules, brep: &Brep, mesh: &Mesh, sh: &Sheet, m: &Material) -> Vec<Hit> {
    let mut out = Vec::new();
    let mut corners = Corners::default();
    for leg in &legs(brep, mesh, sh) {
        let c = Leggy {
            rules,
            brep,
            mesh,
            sh,
            leg,
            m,
        };
        for (i, h) in leg.holes.iter().enumerate() {
            out.extend(c.size(h));
            out.extend(c.bend(h, leg.in_bend.contains(&i)));
            if !leg.in_bend.contains(&i) {
                out.extend(c.edge(h));
            }
            out.extend(leg.holes[i + 1..].iter().filter_map(|g| c.pair(h, g)));
        }
        out.extend(c.tabs());
        corners.add(brep, leg);
    }
    out.extend(corners.hit(rules, sh.thickness));
    out
}

/// One leg with what its checks need.
struct Leggy<'a> {
    rules: &'a Rules,
    brep: &'a Brep,
    mesh: &'a Mesh,
    sh: &'a Sheet,
    leg: &'a Leg,
    m: &'a Material,
}

impl Leggy<'_> {
    /// The centre of a hole on the skin that the outline runs round.
    fn centre(&self, h: &CylGroup) -> V {
        let on = self.leg.segs.first().map_or(h.centre, |s| s.a);
        add(
            h.centre,
            scale(self.leg.n, dot(sub(on, h.centre), self.leg.n)),
        )
    }

    /// The first face in the middle of the sheet from the skin point `p` along `d`, and its distance.
    fn look(&self, p: V, d: V) -> Option<(f64, usize)> {
        let o = add(self.leg.middle(p), scale(d, START));
        let (t, i) = self.mesh.hit(o, d)?;
        Some((t + START, self.mesh.tris.get(i)?.face))
    }

    fn found(
        &self,
        met: &str,
        what: String,
        measure: (String, String),
        extra: String,
        faces: Vec<usize>,
        at: V,
    ) -> Hit {
        hit_with(
            self.rules,
            HitSpec {
                rule: "MACH-SHEET-HOLE",
                severity: None,
                what,
                detail: tr!(
                    "sheet.hole.at",
                    t = f2(self.leg.thickness),
                    at = self.rules.at(at)
                ),
                measure: Some(measure),
                extra,
                faces,
                at,
            },
            &[met],
        )
    }

    fn size(&self, h: &CylGroup) -> Option<Hit> {
        let k = self.m.pierce();
        let (d, limit) = (2.0 * h.radius, k * self.leg.thickness);
        if d >= limit - SLACK {
            return None;
        }
        // One thickness is the rule of every sheet; a material that needs more names it.
        let (what, limit_text, why) = if k > 1.0 {
            let (k, material) = (short(k), &self.m.name);
            (
                tr!("sheet.hole.small.what_k", d = f2(d), k = k),
                tr!(
                    "sheet.hole.small.limit_k",
                    limit = f2(limit),
                    k = k,
                    material = material
                ),
                tr!("sheet.hole.small.why_k", k = k, material = material),
            )
        } else {
            (
                tr!("sheet.hole.small.what", d = f2(d)),
                tr!("sheet.hole.small.limit", limit = f2(limit)),
                tr!("sheet.hole.small.why"),
            )
        };
        // The fixes widen the hole to the limit that this finding names (1 t or the material's 2 t).
        let met = if k > 1.0 {
            rules::SHEET_SMALL_2T
        } else {
            rules::SHEET_SMALL
        };
        Some(self.found(
            met,
            what,
            (tr!("sheet.hole.small.measure", d = f2(d)), limit_text),
            why,
            h.faces.clone(),
            h.centre,
        ))
    }

    /// The web between two holes, when nothing else is cut out of it.
    fn pair(&self, h: &CylGroup, g: &CylGroup) -> Option<Hit> {
        let (a, b) = (self.centre(h), self.centre(g));
        let web = len(sub(b, a)) - h.radius - g.radius;
        let limit = HOLE_WEB * self.leg.thickness;
        if web <= SLACK || web >= limit - SLACK {
            return None;
        }
        let d = unit(sub(b, a));
        let (_, face) = self.look(add(a, scale(d, h.radius)), d)?;
        g.faces.contains(&face).then(|| {
            self.found(
                rules::SHEET_CLOSE,
                tr!(
                    "sheet.hole.pair.what",
                    a = f2(2.0 * h.radius),
                    b = f2(2.0 * g.radius),
                    web = f2(web)
                ),
                (
                    tr!("web.measure", web = f2(web)),
                    tr!("sheet.hole.pair.limit", limit = f2(limit)),
                ),
                tr!("sheet.hole.pair.why"),
                h.faces.iter().chain(&g.faces).copied().collect(),
                scale(add(h.centre, g.centre), 0.5),
            )
        })
    }

    /// The web from a hole to the nearest cut edge of the leg (its outside or a window).
    fn edge(&self, h: &CylGroup) -> Option<Hit> {
        let (c, limit) = (self.centre(h), EDGE_WEB * self.leg.thickness);
        let round: BTreeSet<usize> = self
            .leg
            .holes
            .iter()
            .flat_map(|g| g.faces.clone())
            .collect();
        let mut near: Vec<(f64, V, usize)> = self
            .leg
            .segs
            .iter()
            .filter_map(|s| match s.border {
                Border::Cut(f) | Border::Other(f) if !round.contains(&f) => {
                    let p = self.on_face(nearest(c, s), f);
                    Some((len(sub(p, c)) - h.radius, p, f))
                }
                _ => None,
            })
            .filter(|(web, ..)| *web > SLACK && *web < limit - SLACK)
            .collect();
        near.sort_by(|x, y| x.0.total_cmp(&y.0));
        let (web, face) = near.into_iter().find_map(|(web, p, f)| {
            let d = unit(sub(p, c));
            let (t, hit) = self.look(add(c, scale(d, h.radius)), d)?;
            // The skin of a chamfered or rounded edge ends before the sheet does: the ray in the
            // middle of the sheet measures it. Past it is another edge or hole.
            let web = if self.other(f) { t } else { web };
            let seen = hit == f || t >= web - 2.0 * SLACK;
            (seen && web < limit - SLACK).then_some((web, f))
        })?;
        Some(self.found(
            rules::SHEET_CLOSE,
            tr!(
                "sheet.hole.edge.what",
                d = f2(2.0 * h.radius),
                web = f2(web)
            ),
            (
                tr!("web.measure", web = f2(web)),
                tr!("sheet.hole.edge.limit", limit = f2(limit)),
            ),
            tr!("sheet.hole.edge.why"),
            h.faces.iter().copied().chain([face]).collect(),
            h.centre,
        ))
    }

    fn other(&self, f: usize) -> bool {
        self.leg.segs.iter().any(|s| s.border == Border::Other(f))
    }

    /// A point of the mesh moved onto the round cut edge `f` it stands for.
    fn on_face(&self, p: V, f: usize) -> V {
        let Some((o, a, r, _)) = self.brep.faces.get(f).and_then(cylinder) else {
            return p;
        };
        let d = sub(p, o);
        if dot(a, self.leg.n).abs() < 0.999 || off_axis(p, o, a) < 1e-9 {
            return p;
        }
        let along = add(o, scale(a, dot(d, a)));
        add(along, scale(unit(sub(p, along)), r))
    }

    /// The distance from a hole to the inside of the next leg, over the bend between them.
    fn bend(&self, h: &CylGroup, cuts_it: bool) -> Option<Hit> {
        let c = self.centre(h);
        let mut worst: Option<(f64, f64, usize)> = None; // (distance, limit, bend face)
        for s in &self.leg.segs {
            let Border::Bend(f) = s.border else { continue };
            let Some(b) = self
                .brep
                .faces
                .get(f)
                .and_then(|x| bend_at(self.brep, self.sh, x))
            else {
                continue;
            };
            let out = scale(self.leg.inward(s), -1.0);
            let line = dot(sub(s.a, c), out); // from the centre to the tangent line
            let (d, limit) = (
                line - h.radius + b.setback,
                BEND * self.leg.thickness + b.radius,
            );
            let closer = worst.is_none_or(|w| d - limit < w.0 - w.1);
            if d < limit - SLACK && closer && (cuts_it || self.faces_bend(h, c, s, out, line)) {
                worst = Some((d, limit, f));
            }
        }
        let (d, limit, f) = worst?;
        let (size, gap) = (f2(2.0 * h.radius), f2(d.max(0.0)));
        let what = if cuts_it {
            tr!("sheet.hole.bend.cuts", d = size)
        } else {
            tr!("sheet.hole.bend.what", d = size, gap = gap)
        };
        Some(self.found(
            rules::SHEET_BEND,
            what,
            (
                tr!("sheet.hole.bend.measure", gap = gap),
                tr!("sheet.hole.bend.limit", limit = f2(limit)),
            ),
            tr!("sheet.hole.bend.why"),
            h.faces.iter().copied().chain([f]).collect(),
            h.centre,
        ))
    }

    /// True when some of the hole's width looks at this piece of the tangent line with no cut-out (a
    /// relief window) in between. `line`: from the hole's centre to the tangent line.
    fn faces_bend(&self, h: &CylGroup, c: V, s: &Seg, out: V, line: f64) -> bool {
        let dir = unit(sub(s.b, s.a));
        let length = len(sub(s.b, s.a));
        [-0.9, -0.5, 0.0, 0.5, 0.9].iter().any(|k| {
            let off = k * h.radius;
            let along = dot(sub(c, s.a), dir) + off;
            if !(0.0..=length).contains(&along) {
                return false;
            }
            let rise = (h.radius * h.radius - off * off).sqrt();
            let p = add(c, add(scale(dir, off), scale(out, rise)));
            line - rise <= START
                || self
                    .look(p, out)
                    .is_none_or(|(t, _)| t >= line - rise - SLACK)
        })
    }

    /// Tabs and webs between two parallel cut edges, longer than they are wide.
    fn tabs(&self) -> Vec<Hit> {
        let limit = TAB * self.leg.thickness;
        let flat: Vec<(&Seg, usize)> = self
            .leg
            .segs
            .iter()
            .filter_map(|s| match s.border {
                Border::Cut(f) if self.brep.faces.get(f).is_some_and(|x| x.kind == "plane") => {
                    Some((s, f))
                }
                _ => None,
            })
            .collect();
        // (face, face) -> (width, length together, a point)
        let mut found: BTreeMap<(usize, usize), (f64, f64, V)> = BTreeMap::new();
        for (i, (s, f)) in flat.iter().enumerate() {
            let (dir, inward) = (unit(sub(s.b, s.a)), self.leg.inward(s));
            for (r, g) in &flat[i + 1..] {
                let width = dot(sub(r.a, s.a), inward);
                if width <= SLACK
                    || width >= limit - SLACK
                    || dot(unit(sub(r.b, r.a)), dir) > -0.999
                {
                    continue;
                }
                let at = |p: V| dot(sub(p, s.a), dir);
                let (lo, hi) = (at(r.b).max(0.0), at(r.a).min(len(sub(s.b, s.a))));
                let mid = add(s.a, scale(dir, (lo + hi) / 2.0));
                if hi - lo > SLACK && self.look(mid, inward).is_some_and(|(_, hit)| hit == *g) {
                    let middle = self.leg.middle(add(mid, scale(inward, width / 2.0)));
                    let e = found
                        .entry((*f.min(g), *f.max(g)))
                        .or_insert((width, 0.0, middle));
                    e.1 += hi - lo;
                }
            }
        }
        found
            .into_iter()
            .filter(|(_, (width, length, _))| length >= width)
            .map(|((f, g), (width, length, at))| {
                self.found(
                    rules::SHEET_TAB,
                    tr!("sheet.tab.what", width = f2(width), length = f1(length)),
                    (
                        tr!("sheet.tab.measure", width = f2(width)),
                        tr!("sheet.tab.limit", limit = f2(limit)),
                    ),
                    tr!("sheet.tab.why"),
                    vec![f, g],
                    at,
                )
            })
            .collect()
    }
}

/// The nearest point to `c` on a piece of the outline.
fn nearest(c: V, s: &Seg) -> V {
    let d = sub(s.b, s.a);
    let k = dot(sub(c, s.a), d) / dot(d, d).max(1e-18);
    add(s.a, scale(d, k.clamp(0.0, 1.0)))
}
