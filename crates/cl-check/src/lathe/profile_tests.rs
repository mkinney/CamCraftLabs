use super::*;

/// Our own revolve: the meridian turned in `segs` steps (the same layout a
/// generator script would write: one ring of vertices for each point, the
/// first vertex of a ring on the y = 0 half plane).
pub fn revolve_obj(meridian: &[P2], segs: usize) -> String {
    let mut s = String::from("o part\n");
    for p in meridian {
        if p[0] == 0.0 {
            s += &format!("v 0 0 {}\n", p[1]);
        } else {
            for j in 0..segs {
                let a = std::f64::consts::TAU * j as f64 / segs as f64;
                s += &format!("v {:.6} {:.6} {}\n", p[0] * a.cos(), p[0] * a.sin(), p[1]);
            }
        }
    }
    s
}

#[test]
fn the_meridian_of_a_revolved_mesh_is_read_back_in_order() {
    let m = [
        [0.0, 0.0],
        [10.0, 0.0],
        [10.0, 28.0],
        [8.0, 30.0],
        [0.0, 30.0],
    ];
    let p = Profile::from_revolved_obj(&revolve_obj(&m, 12)).unwrap();
    assert_eq!(p.pts, m.to_vec());
}

#[test]
fn a_mesh_that_is_not_a_solid_of_revolution_is_refused() {
    let mut obj = revolve_obj(&[[0.0, 0.0], [10.0, 0.0], [0.0, 5.0]], 8);
    obj += "v 3 3 9\n";
    let e = Profile::from_revolved_obj(&obj).unwrap_err();
    assert!(e.contains("not a solid of revolution"), "{e}");
}

#[test]
fn material_is_inside_the_profile_and_the_axis() {
    // r 5 bar with a bore r 2 from Z4 up.
    let p = Profile::new(vec![
        [0.0, 0.0],
        [5.0, 0.0],
        [5.0, 10.0],
        [2.0, 10.0],
        [2.0, 4.0],
        [0.0, 4.0],
    ])
    .unwrap();
    assert!(p.contains([3.0, 6.0]), "the wall of the bore");
    assert!(p.contains([1.0, 2.0]), "below the bore floor");
    assert!(!p.contains([1.0, 6.0]), "in the bore");
    assert!(!p.contains([6.0, 5.0]), "outside the bar");
    assert!(!p.contains([3.0, 11.0]), "above the part");
}

#[test]
fn bad_input_gives_errors() {
    assert!(Profile::new(vec![[1.0, 0.0]]).is_err());
    assert!(Profile::new(vec![[1.0, 0.0], [-1.0, 2.0]]).is_err());
    assert!(Profile::new(vec![[1.0, 0.0], [f64::NAN, 2.0]]).is_err());
    assert!(Profile::from_revolved_obj("v 1 2\n").is_err());
    assert!(Profile::from_revolved_obj("v 1 x 3\n").is_err());
    assert!(Profile::from_revolved_obj("").is_err());
}

#[test]
fn sampling_keeps_every_vertex_and_the_pitch() {
    let p = Profile::new(vec![[0.0, 0.0], [1.0, 0.0], [1.0, 0.3]]).unwrap();
    let s = p.sample(0.1);
    assert_eq!(s.first(), Some(&[0.0, 0.0]));
    assert_eq!(s.last(), Some(&[1.0, 0.3]));
    assert!(s.contains(&[1.0, 0.0]));
    for w in s.windows(2) {
        assert!((w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]) <= 0.1 + 1e-9);
    }
}
