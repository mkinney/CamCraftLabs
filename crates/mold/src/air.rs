//! Air that a silicone mold traps (CamCraftLabs#961), from the shape alone: the pockets that air
//! cannot rise out of while the silicone is poured round the master, and while the resin (or
//! metal) is poured into the finished mold. Each pocket has its height and volume. Not a flow
//! simulation: viscosity, small bubbles and gaps that fill slowly are not judged.
//! Provenance: our own geometry (`air_columns`). The size of the trapped air under pressure and
//! after a vacuum is Boyle's law, with the standard atmosphere of 101325 Pa (ISO 2533).

use crate::air_columns::{ASIDE_MM, Columns, Side, open_share};
use crate::air_crowns::{Crown, Near, crowns, join_corners};
use crate::air_fine::finer;
use crate::air_level::{level_roof, on_board};
use crate::air_mesh::{WELD_MM, join};
use crate::air_text::findings;
use crate::air_width::{NARROW_STEPS, typical_width};
use crate::catalog::t;
use crate::mesh::frame;
use crate::rules::Rules;
use crate::silicone_vents::facing_plateaus;
use findings::Report;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, add, dot, scale};
use serde::Serialize;
use std::collections::BTreeSet;

pub const RULE: &str = "RESIN-AIR";
/// A pocket lower than this is within the reader's mesh (0.1 mm deflection), mm.
const LEAST_HEIGHT_MM: f64 = 0.1;
/// Air lower than this is round-off, mm.
const ROUND_MM: f64 = 1e-6;
/// High points this close to the highest one are at the mold's opening, mm: two crests of one
/// height differ by as much in the reader's mesh (0.1 mm deflection).
const OPEN_MM: f64 = 0.1;
/// A mesh with more than this share of its edge length open is not closed.
const OPEN_SHARE: f64 = 0.001;
/// Standard atmosphere, bar.
pub(crate) const ATMOSPHERE_BAR: f64 = 1.01325;
const MM3_PER_CM3: f64 = 1000.0;
pub(crate) const MBAR_PER_BAR: f64 = 1000.0;

#[derive(Debug, Clone)]
pub struct AirSettings {
    /// Up while the silicone is poured over the master.
    pub silicone_up: V,
    /// Up while the mold is filled. None: the mold is turned over after the silicone pour.
    pub fill_up: Option<V>,
    /// Pressure above the atmosphere while the material sets, bar.
    pub pressure_bar: Option<f64>,
    /// The pressure that is left under a vacuum after the pour, mbar: above 0, and no more than
    /// the atmosphere.
    pub vacuum_mbar: Option<f64>,
    /// True when that vacuum is drawn on the poured silicone only, and not on what is cast.
    pub vacuum_silicone_only: bool,
    /// True when the master stands on a board at its lowest point along `silicone_up`: no silicone
    /// comes from under that plane.
    pub board: bool,
}

impl Default for AirSettings {
    fn default() -> Self {
        AirSettings {
            silicone_up: [0.0, 0.0, 1.0],
            fill_up: None,
            pressure_bar: None,
            vacuum_mbar: None,
            vacuum_silicone_only: false,
            board: false,
        }
    }
}

/// A room whose air cannot rise out.
#[derive(Debug, Clone, Serialize)]
pub struct Pocket {
    /// Its highest point, in the part's own coordinates.
    pub at: V,
    /// The faces that are its roof.
    pub faces: Vec<usize>,
    /// From the level at which the liquid closes the way out up to the highest point.
    pub height_mm: f64,
    pub volume_cm3: f64,
    /// The step of the lines that the volume was measured on, mm: the grid's, or a closer one for
    /// a small pocket (`air_fine`).
    pub volume_step_mm: f64,
    /// True for a pocket of the silicone pour whose air gets out no higher than the master's lowest
    /// point: with the master on a board there, no silicone gets in at all (`AirSettings::board`).
    pub at_bottom: bool,
    /// How wide the pocket is, mm, when at least half of its air stands where the part is narrower
    /// than two steps of the grid. None for a wider pocket (CamCraftLabs#1218).
    pub width_mm: Option<f64>,
    /// True when `width_mm` is given: the grid cannot measure so narrow a pocket, so its volume is
    /// not reliable.
    pub grid_limited: bool,
}

/// One of the two pours.
#[derive(Debug, Clone, Serialize)]
pub struct Pour {
    pub up: V,
    /// Largest first.
    pub pockets: Vec<Pocket>,
    /// High points with a pocket too low, or too narrow for the grid, to measure.
    pub small: Vec<V>,
    /// Space that the liquid cannot reach at all: a closed void, or a second body, in cm3.
    pub closed_cm3: f64,
    /// Space under the master that the board closes, so that no silicone reaches it, in cm3.
    pub board_cm3: f64,
    /// Level roof below the opening that is the roof of no pocket above, in cm2, and its faces. Air
    /// does not run along a level roof, so bubbles can stay there.
    pub level_roof_cm2: f64,
    pub level_roof_faces: Vec<usize>,
    /// The step of the grid that the volumes are measured on, mm.
    pub step_mm: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Air {
    pub silicone: Pour,
    pub fill: Pour,
    pub report: Report,
}

/// The part turned so that `up` is +Z, its shared vertices joined, and the axes that turn a point
/// back.
fn turned(brep: &Brep, up: V) -> Result<(Brep, [V; 3]), String> {
    let (u, v, w) = frame(up)?;
    let mut b = brep.clone();
    for p in b.faces.iter_mut().flat_map(|f| f.vertices.iter_mut()) {
        *p = [dot(*p, u), dot(*p, v), dot(*p, w)];
    }
    join(&mut b);
    Ok((b, [u, v, w]))
}

/// The pockets of one pour that rises along `up`, with the master on a board when `board` is set.
fn pour(brep: &Brep, up: V, side: Side, board: bool) -> Result<Pour, String> {
    let (b, axes) = turned(brep, up)?;
    let back = |p: V| (0..3).fold([0.0; 3], |s, k| add(s, scale(axes[k], p[k])));
    let mesh = Mesh::from_brep(&b);
    if mesh.tris.is_empty() {
        return Err(t("air.no_mesh").into());
    }
    let mut c = Columns::new(&mesh, side).ok_or_else(|| t("air.not_closed"))?;
    // On a board there is no silicone under the master's lowest point.
    let (floor, board) = (mesh.lo[2], board && side == Side::Outside);
    for s in c.spans.iter_mut().filter(|_| board) {
        s.lo = s.lo.max(floor);
    }
    let near = Near::new(&mesh, c.step);
    join_corners(&mut c, &near);
    let tops = facing_plateaus(&b, side == Side::Inside);
    let is_open = |p: &V| side == Side::Inside && p[2] >= mesh.hi[2] - OPEN_MM;
    let mut open: Vec<(usize, f64)> = match side {
        Side::Outside => (0..c.spans.len())
            .filter(|s| c.spans[*s].hi == f64::INFINITY)
            .map(|s| (s, f64::INFINITY))
            .collect(),
        Side::Inside => (0..c.spans.len())
            .filter(|s| c.spans[*s].hi >= mesh.hi[2] - OPEN_MM)
            .map(|s| (s, c.spans[s].hi))
            .collect(),
    };
    // A crown, a tip or a thin rib at the very top can lie between the columns.
    let crowns = crowns(&c, (&mesh, &near), side, &tops);
    for (top, crowns) in tops.iter().zip(&crowns) {
        if top.iter().any(is_open) {
            open.extend(crowns.iter().flat_map(|k| k.joins.iter().copied()));
        }
    }
    c.open_from(&open);

    // The rooms: spans with air left, joined where their air meets.
    let cell = c.step * c.step / MM3_PER_CM3;
    let shut = |s: usize| c.spans[s].out == f64::NEG_INFINITY;
    let holds = |s: usize| !shut(s) && c.spans[s].hi > c.spans[s].out + ROUND_MM;
    let mut room = vec![usize::MAX; c.spans.len()];
    let mut rooms: Vec<Vec<usize>> = Vec::new();
    for start in 0..room.len() {
        if room[start] != usize::MAX || !holds(start) {
            continue;
        }
        room[start] = rooms.len();
        let mut members = vec![start];
        let mut k = 0;
        while let Some(&s) = members.get(k) {
            for (o, level) in c.next(s) {
                let out = c.spans[s].out.max(c.spans[o].out);
                if room[o] == usize::MAX && holds(o) && level > out + ROUND_MM {
                    room[o] = rooms.len();
                    members.push(o);
                }
            }
            k += 1;
        }
        rooms.push(members);
    }

    // A room counts when the mesh has a high point in it, or when it is a block of columns: a
    // slanting ridge that rises to the open leaves small steps between the columns, but neither.
    // The mesh alone is not enough: where two bodies touch along an edge, it hides a high point.
    let mut peaks: Vec<Option<V>> = vec![None; rooms.len()];
    let mut small = Vec::new();
    for (top, crowns) in tops.iter().zip(&crowns) {
        let mid = middle(top);
        // A face that lies on the board has no silicone under it.
        if top.iter().any(is_open) || (board && mid[2] <= floor + WELD_MM) {
            continue;
        }
        // The room whose air reaches up to this high point: the one that it joins highest up. A
        // rib's top also joins the slanting plate at its foot, and a small step of that plate is
        // no room of the rib.
        let joins = crowns
            .iter()
            .flat_map(|k| k.joins.iter().map(move |j| (k.top, j)));
        let deep = joins.filter(|(top, (s, level))| {
            let out = c.spans[*s].out;
            room[*s] != usize::MAX && *level > out + ROUND_MM && top - out >= LEAST_HEIGHT_MM
        });
        if let Some((_, (s, _))) = deep.max_by(|a, b| a.1.1.total_cmp(&b.1.1)) {
            let peak = &mut peaks[room[*s]];
            if peak.is_none_or(|p| mid[2] > p[2]) {
                *peak = Some(mid);
            }
            continue;
        }
        // Down to where its own air gets out. At the rim of an overhang the air slips past.
        let out = |k: &Crown| {
            let ways = k.joins.iter().map(|(s, level)| level.min(c.spans[*s].out));
            ways.fold(f64::NEG_INFINITY, f64::max)
        };
        let closed = |k: &Crown| !k.joins.is_empty() && out(k) == f64::NEG_INFINITY;
        if !crowns
            .iter()
            .any(|k| closed(k) || k.top - out(k) <= ROUND_MM)
        {
            small.push(back(mid));
        }
    }
    let mut pockets = Vec::new();
    let mut reported = vec![false; rooms.len()];
    for (id, (members, peak)) in rooms.iter().zip(&peaks).enumerate() {
        let deep = |s: &&usize| c.spans[**s].hi - c.spans[**s].out >= LEAST_HEIGHT_MM;
        let block = || {
            let mut middles = members.iter().filter(deep);
            middles.any(|s| c.amid(*s, |o| room[o] == id))
        };
        let highest = || {
            let tops = members.iter().map(|s| c.top(*s));
            tops.max_by(|a, b| a[2].total_cmp(&b[2]))
        };
        let peak = peak.or_else(|| block().then(highest).flatten());
        let Some(peak) = peak else { continue };
        reported[id] = true;
        let out = members.iter().map(|s| c.spans[*s].out);
        let out = out.fold(f64::MAX, f64::min);
        let air = |s: &usize| c.spans[*s].hi - c.spans[*s].out.max(c.spans[*s].lo);
        let faces: BTreeSet<usize> = members.iter().filter_map(|s| c.spans[*s].roof).collect();
        // Half way up the air of each column, moved off a wall that the column runs along.
        let places = members.iter().map(|s| {
            let ([x, y, top], air) = (c.top(*s), air(s));
            ([x + ASIDE_MM[0], y + ASIDE_MM[1], top - air / 2.0], air)
        });
        let width = typical_width(&near, c.step, places);
        let width = width.filter(|w| *w < NARROW_STEPS * c.step);
        // A small pocket is measured again on closer lines.
        let on_grid = (
            members.iter().map(air).sum::<f64>() * c.step * c.step,
            c.step,
        );
        let (volume, fine) = finer(&c, &near, side, members, |s| room[s] == id).unwrap_or(on_grid);
        pockets.push(Pocket {
            at: back(peak),
            faces: faces.into_iter().collect(),
            height_mm: peak[2] - out,
            volume_cm3: volume / MM3_PER_CM3,
            volume_step_mm: fine,
            at_bottom: side == Side::Outside && out <= floor + ROUND_MM,
            width_mm: width,
            grid_limited: width.is_some(),
        });
    }
    pockets.sort_by(|a, b| b.volume_cm3.total_cmp(&a.volume_cm3));
    let open = mesh.hi[2] - OPEN_MM;
    let (level_roof_cm2, level_roof_faces) = level_roof(&c, &near, |s| {
        let in_pocket = room[s] != usize::MAX && reported[room[s]];
        in_pocket || (side == Side::Inside && c.spans[s].hi >= open)
    });
    let sealed = if board {
        on_board(&c, floor)
    } else {
        vec![false; c.spans.len()]
    };
    let closed = |on_board: bool| {
        let spans = (0..c.spans.len()).filter(|s| shut(*s) && sealed[*s] == on_board);
        // A face on the board is a few round-offs above it.
        let high = spans.map(|s| c.spans[s].hi - c.spans[s].lo);
        high.filter(|h| *h > ROUND_MM).fold(0.0, |sum, h| sum + h) * cell
    };
    Ok(Pour {
        up,
        pockets,
        small,
        closed_cm3: closed(false),
        board_cm3: closed(true),
        level_roof_cm2,
        level_roof_faces,
        step_mm: c.step,
    })
}

/// The point of a plateau nearest to its middle; of the points of a round one, the first.
fn middle(points: &[V]) -> V {
    let sum = points.iter().fold([0.0; 3], |s, p| add(s, *p));
    let mid = scale(sum, 1.0 / points.len().max(1) as f64);
    let off = |p: &V| (p[0] - mid[0]).hypot(p[1] - mid[1]);
    let least = points.iter().map(off).fold(f64::MAX, f64::min);
    let near = points.iter().find(|p| off(p) <= least + ROUND_MM);
    near.copied().unwrap_or(mid)
}

/// The volume of trapped air at `bar` above the atmosphere: pressure times volume stays.
pub fn pressed(volume: f64, bar: f64) -> f64 {
    volume * ATMOSPHERE_BAR / (ATMOSPHERE_BAR + bar)
}

/// The volume of trapped air that stays when a vacuum of `mbar` (the pressure that is left) was
/// drawn over the poured liquid and the air is let back in. Under the vacuum the air swells by
/// the atmosphere over `mbar`, and what does not fit under the pocket's roof spills past its rim
/// and rises out; back at the atmosphere, what stayed shrinks by as much. Boyle's law alone.
pub fn after_vacuum(volume: f64, mbar: f64) -> f64 {
    volume * mbar / (ATMOSPHERE_BAR * MBAR_PER_BAR)
}

/// The air that both pours trap.
pub fn air(rules: &Rules, brep: &Brep, s: &AirSettings) -> Result<Air, String> {
    if open_share(brep) > OPEN_SHARE {
        return Err(t("air.not_closed").into());
    }
    // Turned over; a zero stays 0.0, and not -0.0.
    let turned = scale(s.silicone_up, -1.0).map(|x| x + 0.0);
    let silicone = pour(brep, s.silicone_up, Side::Outside, s.board)?;
    let fill = pour(brep, s.fill_up.unwrap_or(turned), Side::Inside, false)?;
    let report = Report::new(findings(rules, s, &silicone, &fill));
    Ok(Air {
        silicone,
        fill,
        report,
    })
}
