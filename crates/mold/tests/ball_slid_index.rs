//! Provenance: our own test for the speed work of CamCraftLabs#1063. The ball slid along the
//! skin (`sample::ball_fits_slid`) finds the nearest triangle from the mesh's tree of boxes
//! (`Mesh::nearest`) and gives exactly the answer of looking at every triangle at each step, as
//! it did before: the same centre, bit for bit, or none. On stored parts, from samples of their
//! skins, with balls smaller and larger than the wall.

use machinability::brep::Brep;
use machinability::geom::{Mesh, V, add, dot, scale, sub};
use mold::sample::{Field, ball_fits_slid, dist};
use mold::topo::closest_on_triangle;

fn mesh(path: &str) -> Mesh {
    let path = format!("{}/../../{path}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).expect("brep json");
    Mesh::from_brep(&serde_json::from_str::<Brep>(&text).expect("brep"))
}

/// `ball_fits_slid` as it was at 9d7e5cba: every triangle at each step.
fn every(mesh: &Mesh, p: V, n: V, d: f64, reach: f64) -> Option<V> {
    let r = d / 2.0;
    let start = sub(p, scale(n, r));
    let under = add(p, scale(n, -1e-3));
    if mesh
        .hit(under, scale(n, -1.0))
        .is_some_and(|(t, _)| t + 1e-3 < r)
    {
        return None;
    }
    let mut c = start;
    for _ in 0..16 {
        let mut nearest: Option<(V, f64)> = None;
        for t in &mesh.tris {
            let q = closest_on_triangle(c, t.a, t.b, t.c);
            let d = dist(c, q);
            if nearest.is_none_or(|(_, g)| d < g) {
                nearest = Some((q, d));
            }
        }
        let Some((q, gap)) = nearest else {
            return Some(c);
        };
        if gap >= 0.99 * r {
            let (way, far) = (sub(c, start), dist(c, start));
            return if far <= 1e-9
                || mesh
                    .hit(start, scale(way, 1.0 / far))
                    .is_none_or(|(t, _)| t > far)
            {
                Some(c)
            } else {
                None
            };
        }
        let away = sub(c, q);
        let side = sub(away, scale(n, dot(away, n)));
        let share = dot(side, side);
        if share <= 1e-6 * r * r {
            return None;
        }
        c = add(c, scale(side, (r - gap) * gap / share));
        if dist(c, start) > reach {
            return None;
        }
    }
    None
}

#[test]
fn the_slid_ball_gives_the_answer_of_every_triangle() {
    let (mut checked, mut fits) = (0, 0);
    for path in [
        "data/mold/examples/bottle-shape.brep.json",
        "data/mold/examples/fluted-cup.brep.json",
        "data/mold/parts/rib.brep.json",
        "data/mold/test-parts/hinge_ok.brep.json",
    ] {
        let m = mesh(path);
        let field = Field::compute(&m, 2.0);
        let step = (field.samples.len() / 60).max(1);
        for (k, s) in field.samples.iter().enumerate().step_by(step) {
            // Balls of about the wall at the sample, and smaller and larger ones.
            let t = field.ray[k].map_or(2.0, |(t, _)| t);
            for share in [0.5, 0.9, 1.3] {
                let d = share * 0.9 * t;
                let got = ball_fits_slid(&m, s.p, s.n, d, t / 2.0);
                assert_eq!(
                    got,
                    every(&m, s.p, s.n, d, t / 2.0),
                    "{path}: sample {k}, {d}"
                );
                fits += usize::from(got.is_some());
                checked += 1;
            }
        }
    }
    assert!(checked > 500 && fits > 50, "{checked} balls, {fits} fit");
}
