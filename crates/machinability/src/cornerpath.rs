//! Where the middle of a round tool can be that touches a wall, in the plane across an upright edge,
//! and where it touches two (cornerrun.rs).
//! Provenance: our own plane geometry: lines and circles that cross.

/// Lengths below this are nothing, in mm.
pub const TINY: f64 = 1e-6;

pub type P = [f64; 2];

pub fn dot2(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

/// `a + k b`.
pub fn plus(a: P, k: f64, b: P) -> P {
    [a[0] + k * b[0], a[1] + k * b[1]]
}

/// Where the middle of a tool that touches a wall can be, in the plane across the edge.
#[derive(Debug, Clone, Copy)]
pub enum Path {
    /// A flat wall, or the direction of a round one at its end: the middle lies on this line.
    Line { normal: P, at: f64, along: P },
    /// A round wall or a point: the middle lies on this circle.
    Circle { centre: P, radius: f64, way: f64 },
}

/// Where the middle of a tool that touches both walls can be.
pub fn both(a: &Path, b: &Path) -> [Option<P>; 2] {
    match (a, b) {
        (
            Path::Line { normal, at, .. },
            Path::Line {
                normal: n, at: far, ..
            },
        ) => {
            let d = normal[0] * n[1] - normal[1] * n[0];
            let c = [
                (at * n[1] - far * normal[1]) / d,
                (far * normal[0] - at * n[0]) / d,
            ];
            [(d.abs() > 1e-9).then_some(c), None]
        }
        (Path::Line { normal, at, .. }, Path::Circle { centre, radius, .. })
        | (Path::Circle { centre, radius, .. }, Path::Line { normal, at, .. }) => {
            crossing(*normal, *at, *centre, *radius)
        }
        (
            Path::Circle { centre, radius, .. },
            Path::Circle {
                centre: o,
                radius: s,
                ..
            },
        ) => {
            // The points on both circles lie on a line across the way between the middles.
            let to = plus(*o, -1.0, *centre);
            let l = dot2(to, to).sqrt();
            if l < TINY {
                return [None; 2];
            }
            let normal = [to[0] / l, to[1] / l];
            let at = dot2(normal, *centre) + (l * l + radius * radius - s * s) / (2.0 * l);
            crossing(normal, at, *centre, *radius)
        }
    }
}

/// The two points of a circle on the line of the points `p` with `normal . p = at`.
fn crossing(normal: P, at: f64, centre: P, radius: f64) -> [Option<P>; 2] {
    let off = at - dot2(normal, centre);
    let half = radius * radius - off * off;
    if half < 0.0 {
        return [None; 2];
    }
    let foot = plus(centre, off, normal);
    let along = [-normal[1], normal[0]];
    [1.0, -1.0].map(|s| Some(plus(foot, s * half.sqrt(), along)))
}
