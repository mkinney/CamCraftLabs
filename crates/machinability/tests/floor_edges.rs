//! A round along the floor of a pocket is a floor edge, measured by the depth of the pocket; an
//! upright corner is measured by its length, as before (CamCraftLabs#1287).
//! Provenance: our own geometry, pockets built here.

#[path = "common/pocket.rs"]
mod pocket;

use machinability::Analysis;
use machinability::settings::six_axes;
use pocket::{Pocket, WIDE, about_x, about_z, part, radii, rate, turned};

#[test]
fn a_floor_edge_with_a_common_radius_is_a_tool_line_and_no_finding() {
    let a = rate(&part(WIDE), None);
    assert_eq!(radii(&a), Vec::<String>::new());
    assert_eq!(a.tools.len(), 1, "{:?}", a.tools);
    assert!(
        a.tools[0]
            .text
            .starts_with("bull-nose or ball end mill with an R3.00 corner: rounded floor edge"),
        "{:?}",
        a.tools
    );
    assert_eq!(a.tools[0].faces.len(), 2, "both edges: {:?}", a.tools);
    // Seen from a side too, the pocket stays a pocket.
    let six = rate(&part(WIDE), Some(&six_axes()));
    assert_eq!(radii(&six), Vec::<String>::new());
}

#[test]
fn a_small_floor_edge_is_measured_by_the_depth_of_the_pocket() {
    let p = Pocket { r: 1.0, ..WIDE };
    let shallow = rate(&part(Pocket { deep: 6.0, ..p }), None);
    let small = "rounded floor edge, R1.00";
    assert_eq!(radii(&shallow), [small, small]);
    assert!(shallow.tools.is_empty(), "the findings name the tool");
    let deep = rate(&part(Pocket { deep: 20.0, ..p }), None);
    let found = "rounded floor edge, R1.00, 20.0 mm deep";
    assert_eq!(radii(&deep), [small, small, found, found]);
    for f in &deep.report.findings {
        let why = &f.why.text;
        if f.rule_id.ends_with("-RADIUS") {
            assert!(why.contains("ball end mill with an R1.00 corner"), "{why}");
        }
        if f.rule_id == "MACH-DEEP-RADIUS" {
            assert_eq!(
                f.why.measured.as_deref(),
                Some("depth 10.0 x tool diameter")
            );
        }
    }
}

/// A bull-nose end mill is as thick as the pocket has room for: a deep pocket with R3 along the
/// floor is a finding only when it is narrow.
#[test]
fn the_room_of_the_pocket_sets_the_tool_of_a_common_radius() {
    let deep = Pocket { deep: 30.0, ..WIDE };
    assert_eq!(radii(&rate(&part(deep), None)), Vec::<String>::new());
    let groove = Pocket { a: 3.01, ..deep };
    let found = radii(&rate(&part(groove), None));
    assert_eq!(found, ["rounded floor edge, R3.00, 30.0 mm deep"]);
}

#[test]
fn a_part_at_an_angle_has_the_same_findings() {
    let b = part(Pocket {
        r: 1.0,
        deep: 20.0,
        ..WIDE
    });
    let straight = radii(&rate(&b, None));
    for deg in [17.0, 45.0, 90.0] {
        let t = rate(&turned(b.clone(), about_z(deg)), None);
        assert_eq!(radii(&t), straight, "turned {deg}");
    }
}

/// On a sloped floor, or in a part that leans, the round is between the two: it is a floor edge up
/// to 45 degrees, and its depth is that of its deepest place, never its length.
#[test]
fn a_round_on_a_sloped_floor_is_measured_by_its_wall() {
    let depth = |a: &Analysis| -> f64 {
        let r = radii(a);
        let deep = r.iter().find_map(|w| {
            w.strip_prefix("rounded floor edge, R1.00, ")?
                .strip_suffix(" mm deep")
        });
        deep.unwrap_or_else(|| panic!("{r:?}")).parse().expect("mm")
    };
    let p = Pocket {
        r: 1.0,
        deep: 15.0,
        ..WIDE
    };
    // The wall is 15 + 0.2 x 24 = 19.8 high at the last place that is measured.
    let sloped = depth(&rate(&part(Pocket { slope: 0.2, ..p }), None));
    assert!((sloped - 19.8).abs() < 0.2, "{sloped}");
    // The wall of a leaning pocket is measured along the tool: 15 / cos 20.
    let leaning = depth(&rate(&turned(part(p), about_x(20.0)), None));
    assert!((leaning - 15.96).abs() < 0.3, "{leaning}");
}

/// Where a floor edge and an upright corner of one radius meet, each is told as what it is.
#[test]
fn a_floor_edge_and_an_upright_corner_that_meet_stay_two_findings() {
    let b = part(Pocket {
        b: 6.0,
        r: 2.0,
        rc: 2.0,
        deep: 20.0,
        ..WIDE
    });
    let one = [
        "inside radius R2.00",
        "inside radius R2.00 is 20.0 mm deep",
        "rounded floor edge, R2.00",
        "rounded floor edge, R2.00, 20.0 mm deep",
    ];
    let want: Vec<&str> = one.into_iter().flat_map(|w| [w, w]).collect();
    assert_eq!(radii(&rate(&b, None)), want);
}
