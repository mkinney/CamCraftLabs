//! Provenance: Bayer Part and Mold Design pp. 25, 28; our fixture-based resin/face regressions.
use machinability::{brep::Brep, geom::Mesh};
use mold::{Settings, material, rib_limits::Limits, sample::Field};

fn fixture() -> Brep {
    let mut b = Brep::from_json(include_str!(
        "../../../data/mold/test-parts/ribs_wide.brep.json"
    ))
    .unwrap();
    // A 1.2 mm rib on a 2.5 mm floor, preserving the two well-spaced ribs.
    let change = |v: &mut [f64; 3]| {
        v[1] *= 1.2;
        if v[2] >= 2.0 {
            v[2] += 0.5;
        }
    };
    for f in &mut b.faces {
        for v in &mut f.vertices {
            change(v);
        }
        if let Some(o) = &mut f.origin {
            change(o);
        }
    }
    for e in &mut b.edges {
        change(&mut e.a);
        change(&mut e.b);
        change(&mut e.mid);
    }
    b
}

fn ribs(s: &Settings, nominal: f64) -> Vec<mold::hit::Hit> {
    let b = fixture();
    let field = Field::compute(&Mesh::from_brep(&b), 1.0);
    let (_, material) = material::lookup(&s.material).unwrap();
    mold::ribs::check(
        &mold::rules::rules().unwrap(),
        &b,
        &field,
        nominal,
        s.pull,
        &Limits {
            material: &material,
            settings: s,
            field: &field,
        },
    )
    .unwrap()
}

#[test]
fn abs_show_face_is_stricter_and_only_its_texture_relaxes_it() {
    let mut s = Settings {
        material: "abs".into(),
        ..Settings::default()
    };
    assert!(ribs(&s, 2.5).is_empty());
    s.cosmetic_faces = vec![0]; // opposite the rib's supporting floor
    let hits = ribs(&s, 2.5);
    assert_eq!(hits.len(), 2);
    assert!(
        hits.iter()
            .all(|h| h.finding.why.limit.as_ref().unwrap().contains("1.00 mm"))
    );
    assert!(hits[0].finding.why.text.contains("Table 2-1"));
    s.texture_depth = Some(0.1);
    s.texture_faces = vec![3];
    assert_eq!(ribs(&s, 2.5).len(), 2);
    s.texture_faces = vec![0];
    assert!(ribs(&s, 2.5).is_empty());
}

#[test]
fn pc_thin_wall_exemption_does_not_remove_height_checks() {
    let s = Settings {
        material: "pc".into(),
        ..Settings::default()
    };
    let h = ribs(&s, 0.9);
    assert!(h.iter().all(|h| !h.finding.what.contains("mm thick")));
    assert!(h.iter().any(|h| h.finding.what.contains("mm high")));
}

#[test]
fn nylon_hidden_ribs_use_resin_limit_and_pp_falls_back() {
    let s = Settings {
        material: "pa66".into(),
        ..Settings::default()
    };
    assert_eq!(ribs(&s, 2.5).len(), 2);
    assert!(ribs(&Settings::default(), 2.5).is_empty());
    let h = ribs(&Settings::default(), 1.5);
    assert!(h.iter().any(|h| h.finding.why.text.contains("fallback")));
}

#[test]
fn boss_wall_uses_same_cosmetic_limit() {
    let b = fixture();
    let field = Field::compute(&Mesh::from_brep(&b), 1.0);
    let (_, mat) = material::lookup("abs").unwrap();
    let mut s = Settings {
        cosmetic_faces: vec![0],
        ..Settings::default()
    };
    // Synthetic cylinder with the fixture's supporting inside edge (faces 9,5).
    let boss = mold::bosses::Boss {
        faces: vec![9],
        hole_faces: vec![],
        radius: 2.2,
        hole: Some(1.0),
        height: 4.0,
        at: [0.0; 3],
        axis: [0.0, 0.0, 1.0],
        joined: vec![],
    };
    let rules = mold::rules::rules().unwrap();
    let run = |s: &Settings, t| {
        mold::bosses::check(
            &rules,
            std::slice::from_ref(&boss),
            t,
            &b,
            &Limits {
                material: &mat,
                settings: s,
                field: &field,
            },
        )
        .unwrap()
    };
    assert_eq!(run(&s, 2.5).len(), 1);
    s.cosmetic_faces.clear();
    assert!(run(&s, 2.5).is_empty());
    assert!(run(&s, 0.9).is_empty());
}

#[test]
fn table_rejects_incomplete_or_invalid_ratios() {
    for bad in [0.0, -0.1, 1.1] {
        let mut table = mold::data::materials().unwrap();
        table
            .rows
            .get_mut("abs")
            .unwrap()
            .values
            .get_mut("rib_slight")
            .unwrap()
            .min = Some(bad);
        assert!(material::from_row("abs", &table.rows["abs"]).is_err());
    }
    let mut table = mold::data::materials().unwrap();
    table
        .rows
        .get_mut("abs")
        .unwrap()
        .values
        .remove("rib_slight");
    assert!(material::from_row("abs", &table.rows["abs"]).is_err());
}
