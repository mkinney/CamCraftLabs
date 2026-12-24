//! The height of a boss (CamCraftLabs#1112) does not depend on how the file writes the part: the
//! direction of the cylinder axis, the order of the edges, the origin of a sloped floor. On the
//! stored parts and on turned bosses (tests/turned_boss) with each kind of top.

mod common;
mod turned_boss;

use common::data;
use machinability::brep::Brep;
use machinability::geom::scale;
use mold::bosses::{Boss, find};
use turned_boss::cut::{Cut, Shape, cut};
use turned_boss::{PLAIN, Part, Post, Top, beside_wall, part, wall, with_flat, with_rib};

fn load(name: &str) -> Brep {
    machinability::reader::load(&data(name)).expect("part")
}

/// The same solid with the axis of each outside cylinder written the other way round.
fn reversed(mut b: Brep) -> Brep {
    for f in b.faces.iter_mut().filter(|f| f.concave == Some(false)) {
        f.axis = f.axis.map(|a| scale(a, -1.0));
    }
    b
}

/// The boss of a turned part (the edge of its plate and of a flange are no bosses).
fn boss(b: &Brep, p: &Part) -> Boss {
    let found = find(b);
    found
        .iter()
        .find(|x| (x.radius - p.radius).abs() < 1e-6)
        .unwrap_or_else(|| panic!("{p:?}: no boss in {found:?}"))
        .clone()
}

fn gaps(b: &Brep) -> Vec<String> {
    let rules = mold::rules::rules().expect("rules");
    let hits = mold::boss_gaps::check(&rules, b, &find(b), 2.0).expect("check");
    hits.into_iter().map(|h| h.finding.what).collect()
}

#[test]
fn a_reversed_axis_keeps_the_height_and_the_place_of_each_stored_boss() {
    for (name, height) in [
        ("examples/medallion", 1.6),
        ("parts/boss", 10.0),
        ("examples/flanged-pipe", 44.0),
        ("make/boss-pim.halves", 12.066),
        ("make/resin-boss.halves", 12.112),
    ] {
        let b = load(&format!("{name}.brep.json"));
        let (one, two) = (find(&b), find(&reversed(b)));
        assert!(
            one.iter().any(|x| (x.height - height).abs() < 1e-3),
            "{name}: no boss {height} mm high in {one:?}"
        );
        assert_eq!(one.len(), two.len(), "{name}");
        for (x, y) in one.iter().zip(&two) {
            assert!((x.height - y.height).abs() < 1e-6, "{name}: {x:?} {y:?}");
            for k in 0..3 {
                assert!((x.at[k] - y.at[k]).abs() < 1e-6, "{name}: {x:?} {y:?}");
            }
        }
    }
}

#[test]
fn each_top_gives_the_height_from_the_floor_to_the_top() {
    for top in [
        Top::Sharp,
        Top::Round(1.0),
        Top::Chamfer(1.5),
        Top::Dome,
        Top::Flange(4.0),
    ] {
        for hole in [None, Some(2.0)] {
            if hole.is_some() && top == Top::Dome {
                continue;
            }
            for (reversed, edges_back) in
                [(false, false), (true, false), (false, true), (true, true)]
            {
                let p = Part {
                    top,
                    hole,
                    reversed,
                    edges_back,
                    ..PLAIN
                };
                let b = boss(&part(&p), &p);
                assert!((b.height - 10.0).abs() < 1e-6, "{p:?}: {}", b.height);
                assert!((b.at[2] - 7.0).abs() < 1e-6, "{p:?}: {:?}", b.at);
            }
        }
    }
}

/// On a sloped floor the height is that of the longer side, as before CamCraftLabs#1112; the
/// origin of the floor, 30 mm away up or down the slope, does not change it.
#[test]
fn a_sloped_floor_counts_at_the_foot_of_the_longer_side() {
    let down = 5.0 * 5.0_f64.to_radians().tan();
    for (top, lean) in [
        (Top::Sharp, -5.0),
        (Top::Sharp, 5.0),
        (Top::Round(1.0), -5.0),
        (Top::Round(1.0), 5.0),
    ] {
        for reversed in [false, true] {
            let p = Part {
                top,
                lean,
                reversed,
                ..PLAIN
            };
            let b = boss(&part(&p), &p);
            let want = 10.0 + down;
            assert!((b.height - want).abs() < 1e-6, "{p:?}: {}", b.height);
            assert!((b.at[2] - (12.0 - want / 2.0)).abs() < 1e-6, "{p:?}");
        }
    }
}

/// Down the slope the boss is 10.44 mm high: a wall of 5.5 mm there is a side wall, as on main.
#[test]
fn a_wall_down_the_slope_keeps_its_finding() {
    for reversed in [false, true] {
        let p = Part {
            lean: -5.0,
            reversed,
            ..PLAIN
        };
        let g = gaps(&beside_wall(&p, 1.5, 5.5));
        assert_eq!(g.len(), 1, "{p:?}: {g:?}");
    }
}

/// A pin through a plate stands on both sides of it: it keeps its whole length.
#[test]
fn a_pin_through_a_plate_is_not_cut_off_at_the_plate() {
    let p = PLAIN;
    let mut b = part(&p);
    // The lower half: the part again, turned over about the X axis at the middle of the plate.
    let n = b.faces.len();
    let over = |v: [f64; 3]| [v[0], -v[1], turned_boss::FLOOR - v[2]];
    let turn = |v: [f64; 3]| [v[0], -v[1], -v[2]];
    let low = part(&p);
    b.faces.extend(low.faces.into_iter().map(|mut f| {
        f.id += n;
        f.vertices = f.vertices.into_iter().map(over).collect();
        f.normal = turn(f.normal);
        f.origin = f.origin.map(over);
        f
    }));
    b.edges.extend(low.edges.into_iter().map(|mut e| {
        e.faces = e.faces.iter().map(|f| f + n).collect();
        (e.a, e.b, e.mid) = (over(e.a), over(e.b), over(e.mid));
        e
    }));
    for b in [b.clone(), reversed(b)] {
        let pin = boss(&b, &p);
        assert!((pin.height - 22.0).abs() < 1e-6, "{pin:?}");
        assert!((pin.at[2] - 1.0).abs() < 1e-6, "{pin:?}");
    }
}

#[test]
fn a_low_lip_is_no_side_wall_and_a_high_wall_is_whatever_the_axis() {
    for top in [Top::Sharp, Top::Round(1.0), Top::Chamfer(1.0)] {
        for reversed in [false, true] {
            let p = Part {
                top,
                reversed,
                ..PLAIN
            };
            for rise in [1.0, 3.0, 4.9] {
                let g = gaps(&beside_wall(&p, 1.5, rise));
                assert!(g.is_empty(), "{p:?}, a lip of {rise} mm: {g:?}");
            }
            for rise in [5.1, 10.0, 15.0] {
                let g = gaps(&beside_wall(&p, 1.5, rise));
                assert_eq!(g.len(), 1, "{p:?}, a wall of {rise} mm: {g:?}");
            }
        }
    }
}

/// The stored part with a wall 1.5 mm from the boss, its wall cut down to a lip of 1 mm.
#[test]
fn a_stored_wall_cut_down_to_a_lip_gives_no_gap_whatever_the_axis() {
    let b = load("test-parts/boss_wall_near.brep.json");
    assert_eq!(gaps(&b).len(), 1);
    assert_eq!(gaps(&reversed(b.clone())).len(), 1);
    let near = find(&b)[0].clone();
    let mut lip = b;
    let own: Vec<usize> = near.faces.clone();
    for f in lip.faces.iter_mut() {
        let beside = f.vertices.iter().all(|v| {
            let d = [v[0] - near.at[0], v[1] - near.at[1]];
            d[0].hypot(d[1]) > near.radius + 1e-6
        });
        if beside && !own.contains(&f.id) {
            for v in f.vertices.iter_mut() {
                v[2] = v[2].min(3.0);
            }
        }
    }
    for b in [lip.clone(), reversed(lip)] {
        let g = gaps(&b);
        assert!(g.is_empty(), "{g:?}");
    }
}

/// A post on the boss is no part of its height, whatever its shape: a wall as high as the boss
/// stays a side wall. With the post counted, a 6 mm boss was 14 mm high and lost its finding.
#[test]
fn a_post_on_a_boss_does_not_raise_it_and_keeps_the_finding_of_the_wall() {
    let posts = [
        None,
        Some(Post::Round(2.5)),
        Some(Post::Drafted(2.5)),
        Some(Post::Filleted(2.5, 0.5)),
        // As wide as the shoulder: no flat is left between the boss and the fillet.
        Some(Post::Filleted(4.0, 1.0)),
        Some(Post::Filleted(3.0, 2.0)),
    ];
    for post in posts {
        for (reversed, edges_back) in [(false, false), (true, false), (false, true), (true, true)] {
            let p = Part {
                height: 6.0,
                post,
                reversed,
                edges_back,
                ..PLAIN
            };
            // Without a post: the flat of a D-shaft.
            let b = if post.is_some() {
                part(&p)
            } else {
                with_flat(&p)
            };
            let x = boss(&b, &p);
            assert!((x.height - 6.0).abs() < 1e-6, "{p:?}: {}", x.height);
            assert!((x.at[2] - 5.0).abs() < 1e-6, "{p:?}: {:?}", x.at);
            for rise in [3.1, 6.0] {
                let g = gaps(&wall(b.clone(), &p, 1.5, rise));
                assert!(
                    g.iter().any(|w| w.contains("D10.00 boss stands 1.50 mm")),
                    "{p:?}, a wall of {rise} mm: {g:?}"
                );
            }
        }
    }
}

/// A slot or a flat that is cut through the post and on into the boss: its side is one plane on
/// both, and it meets the cylinder of the boss at an outside edge. With that plane taken for the
/// top, a 6 mm boss was 14 mm high and lost its finding. A side that leans does the same.
#[test]
fn a_cut_through_the_post_into_the_boss_does_not_raise_it() {
    let shapes = [
        (Shape::Slot(1.5), Post::Round(3.0)),
        (Shape::Slot(1.5), Post::Drafted(3.0)),
        (Shape::Flat(2.5), Post::Round(3.5)),
        (Shape::Flat(2.5), Post::Drafted(3.5)),
    ];
    for (shape, post) in shapes {
        for top in [Top::Sharp, Top::Round(0.5), Top::Chamfer(0.5)] {
            for (deep, lean) in [(1.0, 0.0), (1.0, 3.0), (1.0, 10.0), (2.0, 0.0)] {
                for reversed in [false, true] {
                    for edges_back in [false, true] {
                        let c = Cut { shape, deep, lean };
                        let p = Part {
                            height: 6.0,
                            top,
                            post: Some(post),
                            reversed,
                            edges_back,
                            ..PLAIN
                        };
                        let b = cut(&p, &c);
                        let x = boss(&b, &p);
                        assert!((x.height - 6.0).abs() < 1e-6, "{p:?} {c:?}: {}", x.height);
                        assert!((x.at[2] - 5.0).abs() < 1e-6, "{p:?} {c:?}: {:?}", x.at);
                        for rise in [3.1, 6.0] {
                            let g = gaps(&wall(b.clone(), &p, 1.5, rise));
                            assert!(
                                g.iter().any(|w| w.contains("D10.00 boss stands 1.50 mm")),
                                "{p:?} {c:?}, a wall of {rise} mm: {g:?}"
                            );
                        }
                    }
                }
            }
        }
    }
}

/// A boss with a fillet all round its foot stands on no plane at the end of its cylinder: its
/// height goes down to the floor, over the fillet. The wall of its drafted hole, which goes on down through the plate, is no part of its height.
#[test]
fn a_drafted_hole_does_not_lengthen_a_boss_with_a_filleted_foot() {
    for (top, hole) in [
        (Top::Sharp, 2.0),
        (Top::Round(0.5), 2.0),
        (Top::Chamfer(0.5), 2.0),
        (Top::Rim(3.5), 3.5),
    ] {
        for (reversed, edges_back) in [(false, false), (true, false), (false, true), (true, true)] {
            let p = Part {
                height: 6.0,
                foot: 0.5,
                top,
                hole: Some(hole),
                drafted: true,
                reversed,
                edges_back,
                ..PLAIN
            };
            let b = with_rib(&p, 3.0);
            let x = boss(&b, &p);
            assert!((x.height - 6.0).abs() < 1e-6, "{p:?}: {}", x.height);
            assert!((x.at[2] - 5.0).abs() < 1e-6, "{p:?}: {:?}", x.at);
            for rise in [3.1, 6.0] {
                let g = gaps(&wall(b.clone(), &p, 1.5, rise));
                assert_eq!(g.len(), 1, "{p:?}, a wall of {rise} mm: {g:?}");
            }
        }
    }
}
