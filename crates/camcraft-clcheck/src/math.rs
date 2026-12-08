//! The rotation and vector maths of the check: rotation matrices and the
//! unit-axis helpers the kinematics and the readers share. Source: our own
//! design; the rotation is the standard rotation-matrix form (Rodrigues)
//! from any linear-algebra text.

/// A 3x3 matrix, row-major.
pub type Mat = [[f64; 3]; 3];

/// The +Z axis.
pub const Z: [f64; 3] = [0.0, 0.0, 1.0];

/// `v` scaled to length 1; `None` for a zero or non-finite vector.
pub fn unit(v: [f64; 3]) -> Option<[f64; 3]> {
    let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if !n.is_finite() || n < 1e-9 {
        return None;
    }
    Some([v[0] / n, v[1] / n, v[2] / n])
}

/// Rotation by `rad` about the unit `axis` (right-handed).
pub fn about(k: [f64; 3], rad: f64) -> Mat {
    let (s, c) = rad.sin_cos();
    let t = 1.0 - c;
    [
        [
            t * k[0] * k[0] + c,
            t * k[0] * k[1] - s * k[2],
            t * k[0] * k[2] + s * k[1],
        ],
        [
            t * k[0] * k[1] + s * k[2],
            t * k[1] * k[1] + c,
            t * k[1] * k[2] - s * k[0],
        ],
        [
            t * k[0] * k[2] - s * k[1],
            t * k[1] * k[2] + s * k[0],
            t * k[2] * k[2] + c,
        ],
    ]
}

/// The matrix `m` applied to the point `p`.
pub fn apply(m: &Mat, p: [f64; 3]) -> [f64; 3] {
    let row = |r: &[f64; 3]| r[0] * p[0] + r[1] * p[1] + r[2] * p[2];
    [row(&m[0]), row(&m[1]), row(&m[2])]
}

/// The rotation that takes the unit tool `axis` to +Z (the minimal one). A
/// round cutter does not care how it spins about its own axis, so the axis
/// is all that the drop-cutter check needs.
pub fn frame(axis: [f64; 3]) -> Mat {
    let (vx, vy) = (axis[1], -axis[0]); // axis x Z
    let c = axis[2];
    if vx.abs() < 1e-12 && vy.abs() < 1e-12 {
        return if c > 0.0 {
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
        } else {
            [[1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]]
        };
    }
    // I + [v]x + [v]x^2 / (1 + c) with v = (vx, vy, 0).
    let f = 1.0 / (1.0 + c);
    [
        [1.0 + f * -vy * vy, f * vx * vy, vy],
        [f * vx * vy, 1.0 + f * -vx * vx, -vx],
        [-vy, vx, 1.0 - f * (vx * vx + vy * vy)],
    ]
}

/// A key of the axis that is equal for axes within a rounding of each other
/// (the sign of a tiny component does not split the group).
pub fn key(axis: [f64; 3]) -> [i64; 3] {
    axis.map(|v| (v * 1e6).round() as i64)
}

/// The angle in degrees between two unit axes.
pub fn angle_between(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]).clamp(-1.0, 1.0);
    d.acos().to_degrees()
}

#[cfg(test)]
#[path = "math_tests.rs"]
mod tests;
