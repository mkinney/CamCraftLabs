//! What the silicone mold check adds to its three measures (CamCraftLabs#961): the trapped air
//! along each of the six axes, to choose the way up; the thinnest wall of the part beside the gap
//! that the casting material fills; where a vent would let each pocket's air out; how much
//! silicone and casting material the mold takes; and the room that a vacuum on the box needs.
//! Provenance: our own code; the air is `air`, the wall the same measure as the part check's
//! (`sample`), the gap `bubbles`.

use crate::air::Air;
use crate::catalog::{f1, f2, t, tr};
use crate::hit::face_list;
use crate::sample::Field;
use crate::silicone_ask::SiliconeAsk;
use crate::silicone_liquid::LiquidFacts;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, cross, dot};
use serde::Serialize;

/// A vacuum on the poured box needs the box this many times as high as the silicone (the maker's
/// leaflet, data/mold/sources/bbdino-leaflet.json).
pub const HEADROOM: f64 = 2.0;
/// Faces whose thinnest wall is within this share of the thinnest are named with it.
const NEAR_THINNEST: f64 = 1.05;
/// The most faces that a line names.
const MOST_FACES: usize = 6;
const MM3_PER_CM3: f64 = 1000.0;

/// The thinnest wall of the part, where the casting material must run through.
#[derive(Debug, Clone, Serialize)]
pub struct ThinWall {
    pub mm: f64,
    pub faces: Vec<usize>,
    pub at: V,
}

/// The thinnest wall as the part check measures a wall: the median of each face's measures
/// (`walls::face_wall`), so that one point at the edge of a hole does not count. None for a part
/// with no wall.
pub fn thinnest_wall(brep: &Brep, spacing: f64) -> Option<ThinWall> {
    let mesh = Mesh::from_brep(brep);
    if mesh.tris.is_empty() || !(spacing.is_finite() && spacing > 0.0) {
        return None;
    }
    let field = Field::compute(&mesh, spacing);
    let walls: Vec<(usize, f64)> = brep
        .faces
        .iter()
        .filter_map(|f| Some((f.id, crate::walls::face_wall(&field, f.id)?)))
        .collect();
    let (thinnest, mm) = walls.iter().copied().min_by(|a, b| a.1.total_cmp(&b.1))?;
    let near = walls.iter().filter(|(_, w)| *w <= mm * NEAR_THINNEST);
    let mut faces: Vec<usize> = near.map(|(id, _)| *id).collect();
    faces.truncate(MOST_FACES);
    let face = brep.faces.iter().find(|f| f.id == thinnest)?;
    Some(ThinWall {
        mm,
        faces,
        at: brep.centre(face),
    })
}

/// The sentence of the thinnest wall beside the gap that the casting material fills by its own
/// weight in its pot life.
pub fn wall_line(wall: &ThinWall, cast: Option<&LiquidFacts>) -> String {
    let (mm, faces) = (f2(wall.mm), face_list(&wall.faces));
    match cast.and_then(|c| c.estimate.as_ref()).map(|e| e.gap_mm) {
        Some(gap) if wall.mm < gap => {
            tr!(
                "silicone.check.wall.thin",
                wall = mm,
                faces = faces,
                gap = f2(gap)
            )
        }
        Some(gap) => tr!(
            "silicone.check.wall.wide",
            wall = mm,
            faces = faces,
            gap = f2(gap)
        ),
        None => tr!("silicone.check.wall", wall = mm, faces = faces),
    }
}

/// Where a vent would let the air of a pocket out: its highest point.
#[derive(Debug, Clone, Serialize)]
pub struct Vent {
    /// `silicone` for the pour round the master, `cast` for the filling of the mold.
    pub pour: &'static str,
    pub at: V,
    pub faces: Vec<usize>,
    pub height_mm: f64,
    pub volume_cm3: f64,
}

/// The highest point of each pocket of both pours, largest pocket first in each.
pub fn vents(a: &Air) -> Vec<Vent> {
    let of = |pour: &'static str, p: &crate::air::Pour| {
        let vent = move |k: &crate::air::Pocket| Vent {
            pour,
            at: k.at,
            faces: k.faces.clone(),
            height_mm: k.height_mm,
            volume_cm3: k.volume_cm3,
        };
        p.pockets.iter().map(vent).collect::<Vec<_>>()
    };
    let mut out = of("silicone", &a.silicone);
    out.extend(of("cast", &a.fill));
    out
}

/// How much the mold takes.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Amounts {
    /// The volume of the part, which is what is cast, cm3, and its weight when the density is known.
    pub part_cm3: f64,
    pub cast_g: Option<f64>,
    /// The silicone round the part in the user's box, cm3, and its weight.
    pub silicone_cm3: Option<f64>,
    pub silicone_g: Option<f64>,
    /// False when the part is longer or wider than the box.
    #[serde(skip)]
    pub fits: bool,
}

/// The volume of the part in cm3: the file's own, or the mesh's.
fn part_cm3(brep: &Brep) -> f64 {
    if brep.volume > 0.0 {
        return brep.volume / MM3_PER_CM3;
    }
    let tris = brep.faces.iter().flat_map(|f| {
        let corner = move |i: usize| f.vertices.get(i).copied().unwrap_or([0.0; 3]);
        f.triangles.iter().map(move |t| t.map(corner))
    });
    let six: f64 = tris.map(|t| dot(t[0], cross(t[1], t[2]))).sum();
    (six / 6.0).abs() / MM3_PER_CM3
}

/// True when the part, seen along `up`, is no longer and no wider than a box of `l` x `w` mm, turned
/// either way. Only judged for a part that stands along an axis: its sides then lie along the box.
fn fits(brep: &Brep, up: V, l: f64, w: f64) -> bool {
    let Some(axis) = up.iter().position(|x| x.abs() > 1.0 - 1e-6) else {
        return true;
    };
    let across = |k: usize| {
        let mut e = [0.0; 3];
        e[(axis + k) % 3] = 1.0;
        crate::silicone_ways::span(brep, e).1
    };
    let (a, b) = (across(1), across(2));
    (a <= l && b <= w) || (a <= w && b <= l)
}

/// The amounts for a block mold in a box of the user's length and width, filled to the level of
/// `pour`: the way up, the level in mm, and the space that the board closes, cm3, which takes no
/// silicone.
pub fn amounts(
    brep: &Brep,
    ask: &SiliconeAsk,
    (up, level_mm, closed_cm3): (V, f64, f64),
    densities: (Option<f64>, Option<f64>),
) -> Amounts {
    let part_cm3 = part_cm3(brep);
    let sides = ask.box_length_mm.zip(ask.box_width_mm);
    let silicone_cm3 =
        sides.map(|(l, w)| l * w * level_mm / MM3_PER_CM3 - part_cm3 - closed_cm3.max(0.0));
    // With filler in the silicone the weight is not that of the fresh silicone's density, and a
    // mold of two layers has two densities in a split that is not known.
    let density = densities
        .0
        .filter(|_| !ask.silicone_filled && !ask.layered());
    Amounts {
        part_cm3,
        cast_g: densities.1.map(|d| d * part_cm3),
        silicone_cm3,
        silicone_g: silicone_cm3.zip(density).map(|(v, d)| v * d),
        fits: sides.is_none_or(|(l, w)| fits(brep, up, l, w)),
    }
}

/// The sentences of the amounts: what is cast, then the silicone when the box is given.
pub fn amount_lines(a: &Amounts, ask: &SiliconeAsk, level_mm: f64, cast: &str) -> Vec<String> {
    let volume = f1(a.part_cm3);
    let mut out = vec![match a.cast_g {
        Some(g) => tr!(
            "silicone.check.amount.cast",
            volume = volume,
            grams = f1(g),
            material = cast
        ),
        None => tr!("silicone.check.amount.cast.volume", volume = volume),
    }];
    let (Some(l), Some(w), Some(v)) = (ask.box_length_mm, ask.box_width_mm, a.silicone_cm3) else {
        return out;
    };
    let (length, width, level) = (f1(l), f1(w), f1(level_mm));
    out.push(if v <= 0.0 || !a.fits {
        tr!(
            "silicone.check.amount.small",
            length = length,
            width = width
        )
    } else if ask.silicone_filled {
        tr!(
            "silicone.check.amount.silicone.filled",
            length = length,
            width = width,
            level = level,
            volume = f1(v)
        )
    } else if ask.layered() {
        tr!(
            "silicone.check.amount.silicone.layers",
            length = length,
            width = width,
            level = level,
            volume = f1(v)
        )
    } else if let Some(g) = a.silicone_g {
        tr!(
            "silicone.check.amount.silicone",
            length = length,
            width = width,
            level = level,
            volume = f1(v),
            grams = f1(g)
        )
    } else {
        tr!(
            "silicone.check.amount.silicone.volume",
            length = length,
            width = width,
            level = level,
            volume = f1(v)
        )
    });
    if !ask.board && v > 0.0 && a.fits {
        out.push(t("silicone.check.amount.under").to_string());
    }
    out
}

/// The findings of the built mold among those of the part, most serious first. Each gets a mark
/// without faces, so that a finding and its mark keep one place in their lists.
pub fn with_built(
    found: Vec<findings::Finding>,
    marks: Vec<crate::check::Mark>,
    ask: &SiliconeAsk,
) -> (Vec<findings::Finding>, Vec<crate::check::Mark>) {
    let mut all: Vec<_> = found.into_iter().zip(marks).collect();
    all.extend(ask.built.iter().map(|f| {
        let mark = crate::check::Mark {
            rule_id: f.rule_id.clone(),
            faces: Vec::new(),
            at: [0.0; 3],
        };
        (f.clone(), mark)
    }));
    all.sort_by_key(|(f, _)| f.severity);
    all.into_iter().unzip()
}

/// The lines of the layer over the part and of the box: that the layer is the default when none
/// was given, and what a vacuum on the poured box needs.
pub fn headroom(ask: &SiliconeAsk, level_mm: f64) -> Vec<String> {
    let mut out = Vec::new();
    if ask.over_mm.is_none() {
        let mm = f1(crate::silicone_check::OVER_MM);
        out.push(tr!("silicone.check.over.default", mm = mm));
    }
    out.extend(box_headroom(ask, level_mm));
    out
}

/// What a vacuum on the poured box needs: the box twice as high as the silicone.
fn box_headroom(ask: &SiliconeAsk, level_mm: f64) -> Option<String> {
    if !ask.vacuum_in_box {
        return None;
    }
    let need = HEADROOM * level_mm;
    Some(match ask.box_mm {
        Some(high) if high >= need => {
            tr!(
                "silicone.check.headroom.ok",
                high = f1(high),
                need = f1(need)
            )
        }
        Some(high) => tr!(
            "silicone.check.headroom.low",
            high = f1(high),
            need = f1(need)
        ),
        None => tr!("silicone.check.headroom.ask", need = f1(need)),
    })
}

/// What stands for the bubble sizes of a silicone that carries filler.
pub fn filled_line() -> String {
    t("silicone.check.silicone.filled").to_string()
}

/// Says in each stretch finding that the elongation at break is the fresh silicone's, when the
/// silicone carries filler and a layer has no elongation that the user typed for their own mix:
/// the face coat, or a backing of the table. The severity stays:
/// no source gives the elongation of a filled silicone.
pub fn filled_stretch(found: &mut [findings::Finding], ask: &SiliconeAsk) {
    let backing = ask.backing.is_some() && ask.backing_elongation_pct.is_none();
    let id = match ask.elongation_pct {
        None => "silicone.check.stretch.filled",
        Some(_) if backing => "silicone.check.stretch.filled.backing",
        Some(_) => return,
    };
    if !ask.silicone_filled {
        return;
    }
    let stretch = found
        .iter_mut()
        .filter(|f| f.rule_id == crate::stretch::RULE);
    for f in stretch {
        if let Some(limit) = f.why.limit.take() {
            f.why.limit = Some(tr!(id, limit = limit));
        }
    }
}

/// Why the stretch of an undercut was compared with nothing that holds: "unknown" when a layer has
/// no elongation at break, "fresh" when the silicone carries filler and only the fresh silicone's
/// value is known for a layer, the backing too. None without an undercut, and when every layer has a value that holds.
pub fn stretch_open(
    ask: &SiliconeAsk,
    st: &crate::stretch::Stretch,
    s: &crate::stretch::StretchSettings,
) -> Option<&'static str> {
    if st.necks.is_empty() {
        return None;
    }
    let known =
        |k: &crate::stretch::Silicone| k.elongation_pct.is_some_and(|e| e.is_finite() && e > 0.0);
    if !s.silicone.iter().chain(&s.backing).all(known) {
        return Some("unknown");
    }
    let fresh =
        ask.elongation_pct.is_none() || s.backing.is_some() && ask.backing_elongation_pct.is_none();
    (ask.silicone_filled && fresh).then_some("fresh")
}

/// The line of the stretch. None when no undercut lies round the outside and a face inside holds
/// the silicone: its stretch is not measured, and "no stretch" would say the opposite.
pub fn stretch_line(st: &crate::stretch::Stretch, most_pct: f64) -> Option<String> {
    if !st.measured {
        return Some(t("silicone.check.stretch.unmeasured").to_string());
    }
    if !st.necks.is_empty() {
        return Some(tr!("silicone.check.stretch", pct = f1(most_pct)));
    }
    let free = st.not_measured.is_empty();
    free.then(|| t("silicone.check.stretch.none").to_string())
}

/// The line of a master that is held off the board: the silicone under it closes the mold, which
/// the stretch does not count.
pub fn off_board_line(ask: &SiliconeAsk) -> Option<String> {
    (!ask.board).then(|| t("silicone.check.off_board").to_string())
}

/// The backing's own pour under its heading. Its values come from the table alone, so a missing
/// one is said without the fields that the face coat has.
pub fn backing_lines(b: &LiquidFacts, over_mm: f64, ask: &SiliconeAsk) -> Vec<String> {
    let mut out = vec![t("silicone.check.pour.backing").to_string()];
    if b.missing.is_empty() {
        out.extend(crate::silicone_liquid::sentences(b, over_mm, ask));
    } else {
        let names: Vec<&str> = b
            .missing
            .iter()
            .map(|m| crate::silicone_liquid::value_name(m))
            .collect();
        out.push(tr!(
            "silicone.check.missing.backing",
            liquid = b.name,
            values = names.join(", ")
        ));
    }
    out
}

/// The lines of what the trapped air does not cover: what the board closes, and the high points
/// that are not measured.
pub fn missed_lines(facts: &crate::silicone_check::Facts) -> Vec<String> {
    let mut out = Vec::new();
    if facts.board_cm3 > 0.0 {
        out.push(tr!("silicone.check.board", volume = f2(facts.board_cm3)));
    }
    if facts.small_pockets > 0 {
        out.push(tr!("silicone.check.small", n = facts.small_pockets));
    }
    out
}
