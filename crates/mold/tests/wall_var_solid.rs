//! Provenance: our own regression for CamCraftLabs#1034; bottle fixture and build script
//! from CamCraftLabs#970 (PR #1009, cf224a008ee425eab03b81a8bd31decf42c91622).
use machinability::brep::Brep;
use machinability::geom::{Mesh, add, dot, scale};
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
