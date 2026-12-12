//! An inside corner with a large enough radius is no sharp corner: the triangles of the rounding
//! bend by small steps into the walls beside it, which is the mesh and not the part.

use machinability::brep::Brep;
use machinability::geom::V;
use mold::Settings;
use moldability_web::stl;

/// An angle bracket 40 x 20 mm of 2 mm walls, 60 mm long, its inside corner rounded with radius
/// `r` in `n` steps (0: sharp), as a text STL file.
fn bracket(r: f64, n: usize) -> Brep {
    let mut p = vec![[0.0, 0.0], [40.0, 0.0], [40.0, 2.0]];
    if n == 0 {
        p.push([2.0, 2.0]);
    }
    for i in 0..=n {
        if n > 0 {
            let a = std::f64::consts::FRAC_PI_2 * i as f64 / n as f64;
            p.push([2.0 + r - r * a.sin(), 2.0 + r - r * a.cos()]);
        }
    }
    p.extend([[2.0, 20.0], [0.0, 20.0]]);
    let at = |i: usize, y: f64| -> V { [p[i % p.len()][0], y, p[i % p.len()][1]] };
    let mut tris: Vec<[V; 3]> = Vec::new();
    for i in 0..p.len() {
        tris.push([at(i, 0.0), at(i + 1, 0.0), at(i + 1, 60.0)]);
        tris.push([at(i, 0.0), at(i + 1, 60.0), at(i, 60.0)]);
        if i > 0 && i + 1 < p.len() {
            // The outer corner sees the whole profile.
            tris.push([at(0, 0.0), at(i + 1, 0.0), at(i, 0.0)]);
            tris.push([at(0, 60.0), at(i, 60.0), at(i + 1, 60.0)]);
        }
    }
    let mut s = String::from("solid bracket\n");
    for t in tris {
        s.push_str("facet\n");
        for v in t {
            s.push_str(&format!("vertex {:.6} {:.6} {:.6}\n", v[0], v[1], v[2]));
        }
        s.push_str("endfacet\n");
    }
    stl::read(s.as_bytes(), 1.0).expect("bracket")
}

fn corners(b: &Brep) -> Vec<String> {
    let c = mold::check("bracket", b, &Settings::default()).expect("check");
    c.report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MOLD-CORNER")
        .map(|f| f.what.clone())
        .collect()
}

#[test]
fn a_sharp_inside_corner_is_found() {
    let found = corners(&bracket(0.0, 0));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("sharp inside edge"), "{found:?}");
}

#[test]
fn a_small_inside_radius_is_found_by_its_size() {
    let found = corners(&bracket(0.5, 8));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("inside radius R0.50"), "{found:?}");
}

#[test]
fn a_large_enough_inside_radius_is_no_finding() {
    for n in [4, 8, 24] {
        let found = corners(&bracket(3.0, n));
        assert!(found.is_empty(), "{n} steps: {found:?}");
    }
}
