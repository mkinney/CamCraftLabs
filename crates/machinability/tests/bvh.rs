//! The ray index (CamCraftLabs#315) gives exactly the answers of testing every triangle, on the
//! stored SolidCraft test parts: the same nearest hit and triangle, and the same "blocked".

use machinability::brep::Brep;
use machinability::geom::{Mesh, V, add, scale, unit};

fn mesh(name: &str) -> Mesh {
    let path = format!(
        "{}/../../data/machinability/solidcraft/{name}.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).expect("brep json");
    Mesh::from_brep(&Brep::from_json(&text).expect("brep"))
}

/// A small fixed sequence of numbers in 0..1, so the test sees the same rays every run.
struct Seq(u64);

impl Seq {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[test]
fn the_index_answers_as_every_triangle_does() {
    let axes: [V; 6] = [
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, -1.0],
    ];
    let mut checked = 0;
    for name in [
        "slot_plate",
        "thin_tube",
        "undercut",
        "three_setups",
        "deep_slot",
    ] {
        let m = mesh(name);
        let mut seq = Seq(name.len() as u64);
        let mut rays: Vec<(V, V)> = Vec::new();
        // From the surface, inward and outward along the normal and along the axes, as the
        // checks cast them.
        for (k, t) in m.tris.iter().enumerate().step_by(3) {
            let c = scale(add(add(t.a, t.b), t.c), 1.0 / 3.0);
            rays.push((add(c, scale(t.n, -1e-3)), scale(t.n, -1.0)));
            rays.push((add(c, scale(t.n, 1e-3)), t.n));
            rays.push((add(c, scale(t.n, 1e-3)), axes[k % 6]));
            // A vertex exactly: rays along edges and through corners.
            rays.push((t.a, axes[(k + 1) % 6]));
        }
        // From anywhere in and around the box, in any direction.
        for _ in 0..400 {
            let p = [0, 1, 2].map(|k| {
                let span = m.hi[k] - m.lo[k] + 2.0;
                m.lo[k] - 1.0 + seq.next() * span
            });
            let d = unit([seq.next() - 0.5, seq.next() - 0.5, seq.next() - 0.5]);
            rays.push((p, d));
            rays.push((p, axes[(seq.next() * 6.0) as usize % 6]));
        }
        for (o, d) in rays {
            let want = m.hit_every(o, d);
            assert_eq!(m.hit(o, d), want, "{name}: ray from {o:?} along {d:?}");
            assert_eq!(m.blocked(o, d), want.is_some(), "{name}: {o:?} {d:?}");
            checked += 1;
        }
    }
    assert!(checked > 3000, "{checked}");
}
