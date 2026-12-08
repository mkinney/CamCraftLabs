use super::*;

fn close(a: [f64; 3], b: [f64; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-5)
}

#[test]
fn unit_scales_and_refuses_what_has_no_direction() {
    assert_eq!(unit([0.0, 3.0, 0.0]), Some([0.0, 1.0, 0.0]));
    assert_eq!(unit([0.0; 3]), None);
    assert_eq!(unit([f64::NAN; 3]), None);
}

#[test]
fn the_frame_takes_the_axis_to_z_and_is_a_rotation() {
    for a in [
        [0.0, -1.0, 0.0],
        [0.433013, -0.5, 0.75],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, -1.0],
        Z,
        [-0.3, 0.4, -0.866],
    ] {
        let a = unit(a).expect("unit");
        let m = frame(a);
        assert!(close(apply(&m, a), Z), "{a:?}");
        // Orthonormal rows, determinant +1: lengths and angles are kept.
        for i in 0..3 {
            for j in 0..3 {
                let d: f64 = (0..3).map(|k| m[i][k] * m[j][k]).sum();
                assert!((d - f64::from(u8::from(i == j))).abs() < 1e-9);
            }
        }
        let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
            - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
        assert!((det - 1.0).abs() < 1e-9);
    }
}

#[test]
fn keys_group_equal_axes_and_angles_are_measured() {
    assert_eq!(key([0.0, -1.0, 0.0]), key([1e-9, -1.0, -1e-9]));
    assert_ne!(key([0.0, -1.0, 0.0]), key([0.0, 1.0, 0.0]));
    assert!((angle_between([0.0, 0.0, 1.0], [0.0, -1.0, 0.0]) - 90.0).abs() < 1e-9);
}
