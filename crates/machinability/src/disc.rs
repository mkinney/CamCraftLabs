//! What a triangle, seen along a direction, has inside a circle round the origin, and how high it
//! goes there: the way of a drill (CamCraftLabs#1617, drill_room.rs).
//! Provenance: our own code on school geometry (a line and a circle, a plane over a triangle).

/// A point as seen along the direction.
pub type P2 = [f64; 2];

/// A corner of the surface: where it is seen, and its level along the direction.
#[derive(Debug, Clone, Copy)]
pub struct Solid {
    pub at: P2,
    pub level: f64,
}

/// Twice the area of the triangle a, b, p: its sign is the side of the line a-b on which p lies.
pub fn side(a: P2, b: P2, p: P2) -> f64 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

/// The distance from the origin to the piece of line a-b.
pub fn gap(a: P2, b: P2) -> f64 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let long = d[0] * d[0] + d[1] * d[1];
    let t = if long > 0.0 {
        (-(a[0] * d[0] + a[1] * d[1]) / long).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (a[0] + t * d[0]).hypot(a[1] + t * d[1])
}

/// The distance from the point `p` to the piece of line a-b.
pub fn apart(p: P2, a: P2, b: P2) -> f64 {
    let from = |q: P2| [q[0] - p[0], q[1] - p[1]];
    gap(from(a), from(b))
}

/// True when the point `p` is seen in the triangle `c`; never for one that is seen edge-on.
fn holds(c: &[Solid; 3], p: P2) -> bool {
    let s = [0, 1, 2].map(|i| side(c[i].at, c[(i + 1) % 3].at, p));
    s.iter().all(|x| *x > 0.0) || s.iter().all(|x| *x < 0.0)
}

/// True when a part of the triangle lies inside the circle of radius `r`; quick for one that lies
/// wholly to one side of the circle.
pub fn touches(c: &[Solid; 3], r: f64) -> bool {
    let beside = |k: usize| c.iter().all(|p| p.at[k] >= r) || c.iter().all(|p| p.at[k] <= -r);
    if beside(0) || beside(1) {
        return false;
    }
    edges(c).iter().any(|(a, b)| gap(a.at, b.at) < r) || holds(c, [0.0, 0.0])
}

/// The edges of a triangle.
fn edges(c: &[Solid; 3]) -> [(Solid, Solid); 3] {
    [(c[0], c[1]), (c[1], c[2]), (c[2], c[0])]
}

/// The highest level of the part of the edge a-b inside the circle of radius `r`; None when
/// nothing of it is inside.
pub fn level_on(a: Solid, b: Solid, r: f64) -> Option<f64> {
    if gap(a.at, b.at) >= r {
        return None;
    }
    let d = [b.at[0] - a.at[0], b.at[1] - a.at[1]];
    let (qa, qb, qc) = (
        d[0] * d[0] + d[1] * d[1],
        a.at[0] * d[0] + a.at[1] * d[1],
        a.at[0] * a.at[0] + a.at[1] * a.at[1] - r * r,
    );
    // An edge along the direction is seen as one point.
    let (from, to) = if qa <= 1e-18 {
        (0.0, 1.0)
    } else {
        let root = (qb * qb - qa * qc).max(0.0).sqrt();
        (
            ((-qb - root) / qa).clamp(0.0, 1.0),
            ((-qb + root) / qa).clamp(0.0, 1.0),
        )
    };
    let level = |t: f64| a.level + t * (b.level - a.level);
    Some(level(from).max(level(to)))
}

/// The highest level of the part of the triangle inside the circle of radius `r`; None when
/// nothing of it is inside.
pub fn level_in(c: &[Solid; 3], r: f64) -> Option<f64> {
    if r <= 0.0 {
        return None;
    }
    // On a plane the highest point lies on an edge, or on the circle straight up the slope.
    let mut best = edges(c)
        .iter()
        .filter_map(|(a, b)| level_on(*a, *b, r))
        .fold(None, |m: Option<f64>, x| Some(m.map_or(x, |m| m.max(x))));
    let twice = side(c[0].at, c[1].at, c[2].at);
    if twice != 0.0 {
        let to = |i: usize| {
            let (p, o) = (c[i], c[0]);
            [p.at[0] - o.at[0], p.at[1] - o.at[1], p.level - o.level]
        };
        let (p, q) = (to(1), to(2));
        let slope = [
            (p[2] * q[1] - q[2] * p[1]) / twice,
            (q[2] * p[0] - p[2] * q[0]) / twice,
        ];
        let steep = slope[0].hypot(slope[1]);
        let up = if steep > 0.0 {
            [r * slope[0] / steep, r * slope[1] / steep]
        } else {
            [0.0, 0.0]
        };
        if holds(c, up) {
            let o = c[0];
            let level = o.level + slope[0] * (up[0] - o.at[0]) + slope[1] * (up[1] - o.at[1]);
            best = Some(best.map_or(level, |m| m.max(level)));
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tri(p: [[f64; 3]; 3]) -> [Solid; 3] {
        p.map(|q| Solid {
            at: [q[0], q[1]],
            level: q[2],
        })
    }

    /// A slope of 1 in x over the whole circle: its top is at x = r. Turned round, the same.
    #[test]
    fn a_slope_over_the_circle_is_highest_at_its_rim() {
        let mut c = tri([
            [-90.0, -90.0, -90.0],
            [90.0, -90.0, 90.0],
            [0.0, 180.0, 0.0],
        ]);
        for _ in 0..2 {
            let top = level_in(&c, 2.0).unwrap();
            assert!((top - 2.0).abs() < 1e-9, "{top}");
            c.swap(0, 1);
        }
    }

    /// The corner at x = 1 reaches in; the level where its edges leave the circle counts, not the
    /// far end at level 50.
    #[test]
    fn only_the_part_inside_counts() {
        let c = tri([[1.0, 0.0, 0.0], [51.0, 1.0, 50.0], [51.0, -1.0, 50.0]]);
        let top = level_in(&c, 2.0).unwrap();
        assert!((top - 1.0).abs() < 0.01, "{top}");
        assert!(level_in(&c, 0.9).is_none());
    }

    /// A wall along the direction is seen as a line: it is in the way over its whole height.
    #[test]
    fn a_wall_that_is_seen_edge_on_counts() {
        let c = tri([[-5.0, 1.0, 0.0], [5.0, 1.0, 0.0], [0.0, 1.0, 7.0]]);
        assert_eq!(level_in(&c, 2.0), Some(7.0));
        assert_eq!(level_in(&c, 0.5), None);
    }
}
