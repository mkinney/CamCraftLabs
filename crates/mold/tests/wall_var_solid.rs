//! Provenance: our own regression for CamCraftLabs#1034; bottle fixture and build script
//! from CamCraftLabs#970 (PR #1009, cf224a008ee425eab03b81a8bd31decf42c91622).
use machinability::brep::{Brep, Face};
use machinability::geom::{Mesh, V, add, dot, scale};
use mold::sample::{Field, ball_radius, samples};
use mold::wall_var::Part;
use mold::{Settings, draft::Needs, material::lookup, rules};

// Sample with the 24000 cap proposed in CamCraftLabs#967, independently of the
// production cap, so this regression remains meaningful before that PR merges.
fn fine_field(mesh: &Mesh) -> Field {
    let area: f64 = mesh.tris.iter().map(|t| t.area).sum();
    let spacing = 1.0f64.max((area / 24000.0).sqrt());
    let samples = samples(mesh, spacing);
    let hits: Vec<_> = samples
        .iter()
        .map(|sm| {
            mesh.hit(add(sm.p, scale(sm.n, -1e-3)), scale(sm.n, -1.0))
                .map(|(t, k)| (t + 1e-3, mesh.tris[k].face, mesh.tris[k].n))
        })
        .collect();
    let ray: Vec<_> = hits.iter().map(|h| h.map(|(t, f, _)| (t, f))).collect();
    let back: Vec<_> = hits
        .iter()
        .map(|h| h.map_or([0.0; 3], |(_, _, n)| n))
        .collect();
    let facing = samples
        .iter()
        .zip(&back)
        .map(|(s, n)| dot(s.n, *n))
        .collect();
    let ball = samples
        .iter()
        .zip(&ray)
        .map(|(s, r)| (2.0 * ball_radius(s.p, s.n, &samples)).min(r.map_or(0.0, |(t, _)| t)))
        .collect();
    Field {
        samples,
        ray,
        back,
        facing,
        ball,
        spacing,
    }
}

/// A prism along Z on the convex outlines (points in order, z of its lower end), one after the
/// other, each up to the next and the last up to `top`. The rings between two of them are left
/// open: no wall ray meets them.
fn prisms(outlines: &[(Vec<[f64; 2]>, f64)], top: f64) -> Brep {
    let mut faces = Vec::new();
    let mut face = |vertices: Vec<V>, triangles: Vec<[usize; 3]>, normal: V| {
        faces.push(Face {
            id: faces.len(),
            kind: "plane".into(),
            area: 0.0,
            normal,
            origin: None,
            axis: None,
            radius: None,
            concave: None,
            tolerance: 0.0,
            vertices,
            triangles,
        });
    };
    let last = outlines.len() - 1;
    for (k, (o, lo)) in outlines.iter().enumerate() {
        let hi = outlines.get(k + 1).map_or(top, |n| n.1);
        let at = |z: f64| o.iter().map(|p| [p[0], p[1], z]).collect::<Vec<V>>();
        let n = o.len();
        let fan =
            |up: bool| (1..n - 1).map(move |i| if up { [0, i, i + 1] } else { [0, i + 1, i] });
        if k == 0 {
            face(at(*lo), fan(false).collect(), [0.0, 0.0, -1.0]);
        }
        if k == last {
            face(at(hi), fan(true).collect(), [0.0, 0.0, 1.0]);
        }
        let side = |i: usize| {
            let j = (i + 1) % n;
            [[i, j, n + j], [i, n + j, n + i]]
        };
        let ring = [at(*lo), at(hi)].concat();
        if n > 4 {
            face(ring, (0..n).flat_map(side).collect(), [1.0, 0.0, 0.0]);
        } else {
            for i in 0..n {
                face(ring.clone(), side(i).to_vec(), [1.0, 0.0, 0.0]);
            }
        }
    }
    Brep {
        volume: 1.0,
        faces,
        edges: Vec::new(),
    }
}

fn findings(b: &Brep, spacing: Option<f64>) -> Vec<String> {
    let mut s = Settings {
        material: "pp".into(),
        ..Settings::default()
    };
    if let Some(mm) = spacing {
        s.spacing = mm;
    }
    let c = mold::check("part", b, &s).expect("check");
    let found = c.report.findings.iter();
    found
        .filter(|f| f.rule_id == "MOLD-WALL-VAR")
        .map(|f| f.why.measured.clone().unwrap_or_default())
        .collect()
}

#[test]
fn a_small_solid_block_has_one_wall_at_any_spacing() {
    // 2.4 mm thick and 2.88 high: on wide samples the ball of the samples misses the sides,
    // and 2.88 mm looked like a second wall (review of CamCraftLabs#1035).
    for (x, z) in [
        (1.0, 1.3),
        (1.0, 1.8),
        (2.4, 2.88),
        (2.4, 3.2),
        (3.0, 3.6),
        (4.0, 4.8),
        (10.0, 13.0),
    ] {
        let h = x / 2.0;
        let o = vec![[-h, -20.0], [h, -20.0], [h, 20.0], [-h, 20.0]];
        let b = prisms(&[(o, 0.0)], z);
        for spacing in [None, Some(0.5), Some(1.5), Some(2.0)] {
            let found = findings(&b, spacing);
            assert!(found.is_empty(), "{x} x {z} at {spacing:?}: {found:?}");
        }
    }
}

#[test]
fn a_solid_rod_of_two_diameters_still_varies_however_its_mesh_is_cut() {
    for n in [12usize, 16, 24, 36, 72, 144] {
        let ring = |d: f64| {
            (0..n)
                .map(|i| std::f64::consts::TAU * i as f64 / n as f64)
                .map(|a| [d / 2.0 * a.cos(), d / 2.0 * a.sin()])
                .collect::<Vec<_>>()
        };
        let b = prisms(&[(ring(10.0), 0.0), (ring(12.0), 30.0)], 60.0);
        assert_eq!(findings(&b, None).len(), 1, "{n} facets");
    }
}

#[test]
fn bottle_length_is_not_a_main_wall_with_finer_sampling() {
    let b = Brep::from_json(include_str!(
        "../../../data/mold/examples/bottle-shape.brep.json"
    ))
    .expect("bottle fixture");
    let mesh = Mesh::from_brep(&b);
    let field = fine_field(&mesh);
    let rules = rules::rules().expect("rules");
    let mat = lookup("pp").expect("pp");
    for pull in [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]] {
        let settings = Settings {
            material: "pp".into(),
            pull,
            ..Settings::default()
        };
        let p = Part {
            brep: &b,
            mesh: &mesh,
            field: &field,
            nominal: field.nominal().expect("nominal"),
            bosses: &[],
            settings: &settings,
            needs: Needs::of(&rules, &settings, &mat.1).expect("draft needs"),
        };
        let regions = mold::wall_var::regions(&rules, &p, &[]).expect("regions");
        assert!(
            regions.iter().all(|r| r.hi < 60.0),
            "unexpected length region for pull {pull:?}"
        );
        let hits = mold::wall_var::check(&rules, &p, ("pp", &mat.1), &[], &[]).expect("check");
        assert!(hits.is_empty(), "{hits:?}");
    }
}
