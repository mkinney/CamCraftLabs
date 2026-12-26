//! MOLD-WALL-VAR (CamCraftLabs#1284): tells the measures of a low foot ring under a cup from the walls
//! of the part.
//! Provenance: our own geometry; the shares are our own choices.

use super::rim;
use super::rises::{Past, Side, past_from};
use super::skin::{Skins, Width};
use super::solid::END_SECTION;
use super::taper::Pairs;
use super::{LIKE_MOST, Part, SAME_LENGTH};
use crate::topo::middle;
use machinability::geom::{V, add, cross, dot, len, scale, sub, unit};

/// A foot ring is at most this many times as wide as the wall that stands on it (our own choice: the
/// rings of CamCraftLabs#1284 are up to twice as wide). A wider land under a thin wall is the floor.
const RING_WIDEST: f64 = 3.0;
/// Where across the ring the wall over it is looked for: in its middle, and else two thirds of the
/// way from the recess. The middle of a ring twice as wide as the wall is on the inner face of the wall,
/// and on the flat strips of a mesh it is in the air inside the cup (CamCraftLabs#1380).
const RING_PLACES: [f64; 2] = [0.5, 1.0 - 1.0 / RING_WIDEST];
/// The air beside a foot ring is looked round over this many ways (our own choice: 30 degrees apart).
/// One of them runs along the side of the ring: along a slot or a channel, it leaves by the open end.
const WAYS_ROUND: usize = 12;
/// The ways round are turned by this angle, so that no ray runs along an edge of the mesh.
const OFF_EDGE: f64 = 2.3e-4;
/// The room over the floor is looked round at these shares of the height of the wall, from just over the
/// floor to just under the rim (our own choice): openings in the wall of a cup or a basket leave it closed
/// at some height.
const ROOM_HEIGHTS: [f64; 8] = [0.025, 0.16, 0.3, 0.43, 0.57, 0.7, 0.84, 0.975];

/// True when the wall measure at sample `i` (thickness `t`) is the width of a low foot ring under a
/// cup, at whichever pull the part is read (CamCraftLabs#1284): the ring stands on the plate that is
/// its floor, and past the plate comes a thinner and taller wall of its own, the cup's. Either the
/// measure is across the side of the ring (`ring_side`, what `is_foot_ring` asks of a region at one
/// measure), or it is up through the tip of the ring (`ring_column`), from the tip face or from the
/// floor over the ring down to the tip. The rim of a wheel and the thick end of a plate are no such
/// ring: the rim of a wheel goes on through the plate as the same wall (`Past::Rim`), and past the
/// end of a plate there is no recess and plate for the ray to read. Nor is the base of a channel: a foot
/// ring goes round the part, closed on itself (`goes_round`, CamCraftLabs#1365).
pub(super) fn is_ring_measure(p: &Part, i: usize, t: f64, pairs: &Pairs) -> bool {
    let f = p.field;
    let Some(g) = pairs.far[i] else {
        return false;
    };
    let s = &f.samples[i];
    let a = (pairs.own[i], s.p, s.n);
    let b = (g, sub(s.p, scale(s.n, t)), f.back[i]);
    let wa = pairs.skins.width(p.mesh, a.0, a.1, a.2);
    let wb = pairs.skins.width(p.mesh, b.0, b.1, b.2);
    ring_side(p, t, &pairs.skins, (a, wa), (b, wb))
        || ring_column(p, a, b, wa)
        || ring_column(p, b, a, wb)
}

/// True when the measure is across the side of a low foot ring: the ring stands on the plate that
/// is its floor, and past the plate comes a thinner and taller wall of its own (`Past::Wall`, as
/// `is_foot_ring` asks of a region), the ring lower than it is thick. The way to the plate is the
/// least chord of the skin the measure stands on, both ways: it is square to the side of the ring
/// and does not turn with the pull (CamCraftLabs#1284).
fn ring_side(
    p: &Part,
    t: f64,
    skins: &Skins,
    a: (Side, Option<Width>),
    b: (Side, Option<Width>),
) -> bool {
    let low = |land: Side, across: Side, on: V| {
        // Down to the tip: one ray, asked before the way up past the plate, as it says no for nearly
        // each measure of a tall wall (CamCraftLabs#1380).
        let down = p.mesh.hit(middle(&[land.1, across.1]), scale(on, -1.0));
        let Some((d, tip)) = down.filter(|h| h.0 < t - SAME_LENGTH) else {
            return false;
        };
        let Some(Past::Wall { near, top }) = past_from(p, land, across, on, &RING_PLACES) else {
            return false;
        };
        // The whole height of the ring, from the plate down to the tip.
        if near + d >= t - SAME_LENGTH {
            return false;
        }
        // Half way out into the recess beside the ring, as `past` looks for the plate, and in the
        // room over the plate there.
        let beside = |side: Side| {
            let off = add(side.1, scale(side.2, SAME_LENGTH));
            let free = p.mesh.hit(off, side.2).map_or(t, |h| h.0.min(t));
            add(side.1, scale(side.2, free / 2.0))
        };
        let recess = beside(land);
        // The way up is that along the side of the ring, of the plate or of the tip: a sloped side, a
        // sloped floor or a triangle of a rounded tip can lean.
        let plate = p.mesh.hit(recess, on).map(|(_, k)| k);
        let square = |k: usize| Some(scale(p.mesh.tris.get(k)?.n, -1.0));
        let ups = [Some(on), plate.and_then(square), square(tip)];
        ups.into_iter().flatten().any(|up| {
            over_plate(p, recess, up).is_some_and(|floor| {
                let tall = dot(sub(top, floor), up);
                [recess, beside(across)]
                    .into_iter()
                    .any(|air| closes_in(p, air, floor, up, land.2, tall))
            })
        })
    };
    // The way from the side of the ring to the skins beside it: the floor above and the tip below
    // are flat skins square to the side, so the way to them is their normal. The least chord of a
    // round side can slant off that way near an edge of the side, where it leaves the flat strip
    // of the mesh it stands on (CamCraftLabs#1284). The land must be lower than the measure is
    // thick -- the ring is lower than it is wide -- and the way must end within the measure: a
    // wall that stands tall is no ring's side.
    let beside_ways = |land: Side, across: Side| {
        skins.beside(land.0).any(|h| {
            let sum = skins
                .tris(p.mesh, h)
                .fold([0.0; 3], |acc, tri| add(acc, tri.n));
            len(sum) >= SAME_LENGTH && {
                let n = unit(sum);
                [n, scale(n, -1.0)].into_iter().any(|on| {
                    dot(on, land.2).abs() <= 0.5
                        && skins
                            .chord(p.mesh, land.0, land.1, on)
                            .is_some_and(|(lo, hi)| hi - lo < t - SAME_LENGTH)
                        && low(land, across, on)
                })
            }
        })
    };
    let asked = |(land, across): (&Side, &Side), w: &Option<Width>| {
        let Some((wide, d, _)) = w else {
            return false;
        };
        low(*land, *across, *d)
            || low(*land, *across, scale(*d, -1.0))
            || (*wide < t - SAME_LENGTH && beside_ways(*land, *across))
    };
    asked((&a.0, &b.0), &a.1) || asked((&b.0, &a.0), &b.1)
}

/// True when the measure is up through the tip of the ring: the ray goes through the ring and the
/// plate that it stands on, from the tip face (`a` is the ring's tip) or from the floor over the
/// ring down to the tip (`b` is), to the wall of the cup above. At each end of the least chord of
/// the tip face the part ends into the recess air beside the ring; up from the recess the ray meets
/// the plate, the ring is lower than it is wide, and beyond the plate -- read above any fillet at
/// the floor -- stands a wall at most as wide as the ring and at least END_SECTION times as high as
/// it is thick (CamCraftLabs#1284). The wheel's rim is no such column: above its tip face there is
/// nothing for the way to meet. Nor is the thick end of a plate: past its end the part does not end
/// into a recess with a plate beyond it. Nor is a pad under the floor, or the floor beside a groove:
/// the wall does not begin over it, or the land is more than RING_WIDEST times as wide as the wall. Nor
/// is the base of a narrow channel with side flanges: a second wall stands over the same land. Nor is
/// the raised face of a flange that is thicker than its tube: such a part is not even.
fn ring_column(p: &Part, a: Side, b: Side, wa: Option<Width>) -> bool {
    let Some((w, d, (lo, hi))) = wa else {
        return false;
    };
    // Up from the tip face into the part, as the ray goes.
    let up = scale(a.2, -1.0);
    let past_end = 0.05 * w + SAME_LENGTH;
    let end = |x: f64| {
        // Out of the ring past the end of the chord, the way back across it, and how far it goes there.
        let (off, way, over) = if x <= 0.0 {
            (-1.0, d, hi)
        } else {
            (1.0, scale(d, -1.0), -lo)
        };
        // The point just past the end of the tip face, in its plane: the recess air beside the ring.
        let q = add(a.1, scale(d, x + off * past_end));
        if rim::inside(p.mesh, q, way) {
            return false;
        }
        // Up from the recess the ray meets the plate the ring stands on, and the ring is low.
        let Some((h, _)) = p.mesh.hit(q, up) else {
            return false;
        };
        if h < SAME_LENGTH || h >= w - SAME_LENGTH {
            return false;
        }
        // The wall beyond the plate, read above any fillet at the floor: its inner face is met
        // across the way, over the ring and not past it, and it is at most as wide as the ring.
        let c = add(b.1, scale(up, w + SAME_LENGTH));
        let Some((u, k)) = p.mesh.hit(c, way) else {
            return false;
        };
        if u >= over || (p.mesh.tris.get(k)).is_none_or(|tri| dot(tri.n, way) >= 0.0) {
            return false;
        }
        // A foot ring carries one wall. With a second wall over the same land, the other way, the land
        // is the base of a channel.
        let behind = if x <= 0.0 { -lo } else { hi };
        if (p.mesh.hit(c, scale(way, -1.0))).is_some_and(|(o, _)| o < behind) {
            return false;
        }
        let Some((wall_t, m)) = p.mesh.hit(add(c, scale(way, u + SAME_LENGTH)), way) else {
            return false;
        };
        if p.mesh.tris.get(m).is_none_or(|tri| dot(tri.n, way) <= 0.0) {
            return false;
        }
        if wall_t >= w + SAME_LENGTH || w > RING_WIDEST * wall_t + SAME_LENGTH {
            return false;
        }
        // The cup is even: its floor, beside the ring, is no thicker than its wall.
        let out = scale(d, off);
        let Some((plate, plate_up)) = plate_beside(p, q, out, up, w) else {
            return false;
        };
        if plate > (1.0 + LIKE_MOST) * wall_t + SAME_LENGTH {
            return false;
        }
        // The wall stands above the plate at least END_SECTION times as high as it is thick.
        let mid = add(b.1, scale(way, u + wall_t / 2.0));
        let height = p.mesh.hit(mid, up).map_or(0.0, |(dd, _)| dd);
        if height < END_SECTION * wall_t - SAME_LENGTH {
            return false;
        }
        let recess = add(q, scale(up, SAME_LENGTH));
        // From the level of the floor, on the inner side of the wall.
        let floor = add(c, scale(up, -(w + SAME_LENGTH)));
        // The air on the other side of the ring, past the other end of the chord.
        let far = if x <= 0.0 { hi } else { lo };
        let other = add(a.1, scale(d, far - off * past_end));
        let other = add(other, scale(up, SAME_LENGTH));
        [plate_up, up].into_iter().any(|up| {
            (goes_round(p, recess, up, way) && room_goes_round(p, floor, up, way, height))
                || closes_in(p, other, floor, up, way, height)
        })
    };
    end(lo) || end(hi)
}

/// True when the part closes in the air at `q` on all sides, square to `up`: each ray meets a face from
/// outside. A foot ring goes round, closed on itself, and so does the wall of the cup over it
/// (`closes_in`). A channel is open at its ends, and the air beside its flanges is open too, so its base
/// is no foot ring (CamCraftLabs#1365).
fn goes_round(p: &Part, q: V, up: V, way: V) -> bool {
    let side = cross(up, way);
    if len(side) < SAME_LENGTH {
        return false;
    }
    let side = unit(side);
    let way = cross(side, up);
    (0..WAYS_ROUND).all(|k| {
        let a = k as f64 * std::f64::consts::TAU / WAYS_ROUND as f64 + OFF_EDGE;
        let to = add(scale(way, a.cos()), scale(side, a.sin()));
        let met = (p.mesh.hit(q, to)).and_then(|(_, m)| p.mesh.tris.get(m));
        met.is_some_and(|tri| dot(tri.n, to) < 0.0)
    })
}

/// True when the part closes in the air `q` beside a ring, and over it in the room from the level of
/// `floor` up. The ring of a cup closes in the recess and the room; the raised face of a tube flange has
/// open air beside it, but goes round the bore of the tube on its other side. A channel is open on both
/// sides (CamCraftLabs#1365).
fn closes_in(p: &Part, q: V, floor: V, up: V, way: V, tall: f64) -> bool {
    let level = add(q, scale(up, dot(sub(floor, q), up)));
    goes_round(p, q, up, way) && room_goes_round(p, level, up, way, tall)
}

/// True when the part closes in the room over a floor at one height or more of its wall, which stands
/// `tall` over `floor`: a cup or a basket with openings in its wall is closed above or below them, a
/// channel is open at its ends at every height (CamCraftLabs#1365).
fn room_goes_round(p: &Part, floor: V, up: V, way: V, tall: f64) -> bool {
    ROOM_HEIGHTS
        .iter()
        .any(|share| goes_round(p, add(floor, scale(up, share * tall)), up, way))
}

/// The point where the way `up` from `q`, in the recess beside a ring, leaves the plate over it.
fn over_plate(p: &Part, q: V, up: V) -> Option<V> {
    let (near, _) = p.mesh.hit(q, up)?;
    let into = add(q, scale(up, near + SAME_LENGTH));
    let (plate, far) = p.mesh.hit(into, up)?;
    (dot(p.mesh.tris.get(far)?.n, up) > 0.0).then(|| add(into, scale(up, plate)))
}

/// The thickness, along `up`, of the plate beside a ring `w` wide, and the way up square to the plate:
/// the least of four places from `q`, in the recess beside the tip, on the way `out` from the ring, so
/// that a slope of the ring or a fillet over it is not read as the plate.
fn plate_beside(p: &Part, q: V, out: V, up: V, w: f64) -> Option<(f64, V)> {
    (1..=4)
        .filter_map(|k| {
            let from = add(q, scale(out, f64::from(k) * w / 4.0));
            let (h, near) = p.mesh.hit(from, up)?;
            let (plate, far) = p.mesh.hit(add(from, scale(up, h + SAME_LENGTH)), up)?;
            let faces = |tri: usize| p.mesh.tris.get(tri).map(|tri| dot(tri.n, up));
            let square = scale(p.mesh.tris.get(near)?.n, -1.0);
            (faces(near)? < 0.0 && faces(far)? > 0.0).then_some((plate + SAME_LENGTH, square))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
}
