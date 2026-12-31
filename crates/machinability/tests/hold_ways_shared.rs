//! A face that no single setup can finish is cut by each setup that must cut a part of it
//! (CamCraftLabs#1084): each of them lists the face, and none of them grips it. The plan and the
//! score count the round face of a bar the same way.

mod common;

use common::data;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V};
use machinability::settings::six_axes;
use machinability::{Analysis, Settings, access, analyze, holdways, plan, reader};

const RIGHT: V = [1.0, 0.0, 0.0];
const LEFT: V = [-1.0, 0.0, 0.0];
const BACK: V = [0.0, 1.0, 0.0];
const FRONT: V = [0.0, -1.0, 0.0];

fn bar() -> Brep {
    reader::load(&data("parts/round_bar.brep.json")).expect("load")
}

fn from(directions: &[V], machine_stock_faces: bool) -> Analysis {
    let s = Settings {
        directions: directions.to_vec(),
        machine_stock_faces,
        ..Settings::default()
    };
    analyze("round_bar", &bar(), &s).expect("analyze")
}

/// Face 0 is the round face. From the sides each setup reaches only its own part of it.
#[test]
fn setups_that_share_the_round_face_all_cut_it_and_none_grips_it() {
    for sides in [&[RIGHT, LEFT][..], &[RIGHT, LEFT, BACK, FRONT][..]] {
        for stock in [false, true] {
            let a = from(sides, stock);
            assert!(a.setup_plan.len() > 1, "{:?}", a.setup_directions);
            for (p, ways) in a.setup_plan.iter().zip(&a.hold_ways) {
                assert!(p.faces.contains(&0), "stock={stock} {p:?}");
                assert!(
                    ways.iter()
                        .all(|w| !["v_jaw", "chuck_collet", "soft_jaws"].contains(&w.id.as_str())),
                    "stock={stock} {}: {ways:?}",
                    p.side
                );
            }
        }
    }
}

/// The score takes points off for the round face, so the plan does not say that nothing is cut.
#[test]
fn the_plan_cuts_the_round_face_when_the_score_counts_it() {
    for side in [RIGHT, LEFT, BACK, FRONT] {
        let a = from(&[side], false);
        let rated = a.marks.iter().any(|m| m.faces.contains(&0));
        assert!(rated, "{:?}", a.report.findings);
        assert!(a.setup_plan[0].faces.contains(&0), "{:?}", a.setup_plan);
        assert!(!a.setup_plan_text.contains("cuts no faces"));
    }
    // Along the axis nothing is rated, and the bar is held by its round face.
    let a = from(&[[0.0, 0.0, 1.0]], false);
    assert!(a.report.findings.is_empty(), "{:?}", a.report.findings);
    assert!(a.setup_plan[0].faces.is_empty());
    assert_eq!(a.hold_ways[0][0].id, "chuck_collet");
}

/// With a setup along the axis in the plan, a second one from the side may hold the bar by its
/// round face: the V jaws first.
#[test]
fn a_lying_bar_goes_in_v_jaws_when_no_side_setup_cuts_its_round_face() {
    let (b, s) = (
        bar(),
        Settings {
            directions: six_axes(),
            ..Settings::default()
        },
    );
    let mesh = Mesh::from_brep(&b);
    let acc = access::compute(&b, &mesh, &s);
    // The top (along the axis) and the right side.
    let setups = plan::plan(&b, &mesh, &acc, &[0, 2], &s);
    let ways = holdways::advices(&b, &mesh, &setups, &s).expect("advices");
    let ids: Vec<&str> = ways[1].iter().map(|w| w.id.as_str()).collect();
    assert_eq!(ids, ["v_jaw", "chuck_collet", "vise"]);
}
