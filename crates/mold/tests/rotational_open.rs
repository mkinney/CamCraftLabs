//! Rotational molding (CamCraftLabs#618) of a part whose two skins are joined: a closed box with
//! an edge from its outside skin to its inside skin, and a bin open at the top, joined at its
//! rim. The inside skin is still the powder side: it gets no corner, undercut or draft finding,
//! and the outside skin is checked as on the closed box.

mod roto_shapes;

use machinability::brep::Brep;
use machinability::geom::Mesh;
use mold::check::Check;
use mold::rotational;
use mold::rotational_skin::outside_faces;
use mold::sample::Field;
use mold::settings::Settings;
use roto_shapes::hollow_box;
use roto_shapes::open::{joined_box, open_bin, outer_count};
use std::collections::BTreeSet;

fn settings() -> Settings {
    Settings {
        process: rotational::PROCESS.into(),
        material: "hdpe".into(),
        parting: Some(100.0),
        ..Settings::default()
    }
}

fn outside(b: &Brep) -> BTreeSet<usize> {
    let mesh = Mesh::from_brep(b);
    let field = Field::compute(&mesh, Settings::default().spacing);
    outside_faces(b, &mesh, &field)
}

fn found(c: &Check) -> Vec<String> {
    c.report
        .findings
        .iter()
        .map(|f| format!("{} {}", f.rule_id, f.what))
        .collect()
}

fn rules(c: &Check) -> BTreeSet<String> {
    c.report
        .findings
        .iter()
        .map(|f| f.rule_id.clone())
        .collect()
}

#[test]
fn an_edge_that_joins_the_two_skins_leaves_the_inside_skin_out() {
    for (r, rib, dome) in [(8.0, 20.0, 10.0), (2.0, 10.0, 0.0)] {
        let closed = hollow_box(r, rib, dome);
        let joined = joined_box(r, rib, dome);
        let k = outer_count(&closed);
        let want: BTreeSet<usize> = (0..k).collect();
        assert_eq!(outside(&closed), want);
        assert_eq!(outside(&joined), want, "R{r}, rib {rib}");
        let a = mold::check("closed", &closed, &settings()).expect("closed");
        let b = mold::check("joined", &joined, &settings()).expect("joined");
        assert_eq!(found(&a), found(&b), "R{r}, rib {rib}");
    }
}

#[test]
fn a_bin_open_at_the_top_is_checked_on_its_outside_skin() {
    let (bin, outer) = open_bin(8.0, 20.0, 10.0);
    let out = outside(&bin);
    let want: BTreeSet<usize> = outer.into_iter().collect();
    assert_eq!(out, want);
    let c = mold::check("bin", &bin, &settings()).expect("check");
    let got = rules(&c);
    for not in ["MOLD-UNDERCUT", "ROTO-CORNER", "ROTO-ANGLE", "ROTO-PASSAGE"] {
        assert!(!got.contains(not), "{not}: {:?}", found(&c));
    }
    // The same bin with R2 corners and a 10 mm rib fails on its outside skin, as the closed box.
    let (tight, _) = open_bin(2.0, 10.0, 10.0);
    let c = mold::check("tight bin", &tight, &settings()).expect("check");
    let got = rules(&c);
    for want in ["ROTO-CORNER", "ROTO-PASSAGE"] {
        assert!(got.contains(want), "{want} missing: {:?}", found(&c));
    }
    assert!(!got.contains("MOLD-UNDERCUT"), "{:?}", found(&c));
}

#[test]
fn a_part_of_one_solid_skin_is_all_outside_skin() {
    let b = machinability::reader::load(&format!(
        "{}/../../data/mold/parts/boss.brep.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("boss part");
    let all: BTreeSet<usize> = b.faces.iter().map(|f| f.id).collect();
    assert_eq!(outside(&b), all);
}
