//! A piece is made apart only where a joint has room (CamCraftLabs#1293): no screw in a thin wall or
//! a hollow box, no hole for a pin that breaks the edge or the bottom of the plate.
//! Provenance: our own tests and our own test parts.

mod common;
#[path = "common/pieces.rs"]
mod pieces;
#[path = "common/posts.rs"]
mod posts;
#[path = "common/shapes.rs"]
mod shapes;

use common::transform;
use machinability::brep::Brep;
use machinability::{Settings, analyze};
use pieces::{On, Piece, row};

const PLATE: (f64, f64, f64) = (60.0, 60.0, 5.0);
const WIDE: (f64, f64, f64) = (80.0, 60.0, 5.0);

/// What the finding that the part is mostly chips advises.
#[derive(Debug, PartialEq, Clone, Copy)]
enum Says {
    Nothing,
    Pin,
    Block,
}
use Says::{Block, Nothing, Pin};

fn advice(b: &Brep) -> Says {
    let a = analyze("part", b, &Settings::default()).expect("analyze");
    let mut all = a.report.findings.iter();
    let waste = all.find(|f| f.rule_id == "MACH-WASTE");
    let waste = waste.expect("the part is mostly chips");
    let has = |words: &str| waste.suggestions.iter().any(|g| g.fix.contains(words));
    let pin = has("press in a ground pin");
    match (pin, has("Make the tall block as its own piece")) {
        (true, _) => Pin,
        (_, true) => Block,
        _ => Nothing,
    }
}

fn on(plate: (f64, f64, f64), all: &[On]) -> Says {
    advice(&row(plate, all))
}

#[test]
fn a_thin_wall_on_a_plate_is_not_screwed_on() {
    for wide in [0.5, 1.0, 2.0, 3.0, 5.0] {
        for (long, tall) in [(40.0, 60.0), (30.0, 40.0)] {
            let wall = [(Piece::Block(wide, long), tall, 0.0)];
            assert_eq!(on(PLATE, &wall), Nothing, "{wide} x {long}");
        }
    }
}

#[test]
fn the_room_is_the_narrowest_width() {
    // Two smallest drills of 3 mm.
    let part = |wide: f64| row(PLATE, &[(Piece::Block(wide, 30.0), 60.0, 0.0)]);
    let (sin, cos) = 0.6_f64.sin_cos();
    let turn = |p: [f64; 3]| [cos * p[0] - sin * p[1], sin * p[0] + cos * p[1], p[2]];
    for (wide, want) in [(5.9, Nothing), (6.0, Block), (7.0, Block)] {
        assert_eq!(advice(&part(wide)), want, "{wide}");
        let turned = transform(&part(wide), turn, false);
        assert_eq!(advice(&turned), want, "{wide}, turned");
    }
}

#[test]
fn a_thin_open_box_is_not_screwed_on() {
    for (wide, tall) in [(30.0, 60.0), (20.0, 40.0)] {
        for wall in [1.0, 2.0, 3.0] {
            let part = [(Piece::Hollow(wide, wall), tall, 0.0)];
            assert_eq!(on((60.0, 60.0, 4.0), &part), Nothing, "{wide}, {wall}");
        }
    }
    // Walls of 7 mm have room for a screw.
    let thick = [(Piece::Hollow(30.0, 7.0), 60.0, 0.0)];
    assert_eq!(on((100.0, 100.0, 5.0), &thick), Block);
    // One of these sizes, solid.
    let solid = [(Piece::Block(20.0, 20.0), 60.0, 0.0)];
    assert_eq!(on((80.0, 80.0, 4.0), &solid), Block);
}

#[test]
fn the_hole_for_the_pin_keeps_a_wall_to_the_side() {
    for (web, want) in [(0.1, Nothing), (0.5, Nothing), (0.9, Nothing), (1.0, Pin)] {
        let post = [(Piece::Post(4.0), 40.0, 28.0 - web)];
        assert_eq!(on(PLATE, &post), want, "{web}");
    }
}

#[test]
fn the_hole_for_the_pin_keeps_a_wall_to_the_next_one() {
    for (web, want) in [(0.5, Nothing), (1.0, Pin), (20.0, Pin)] {
        let at = 2.0 + web / 2.0;
        let posts = [-at, at].map(|x| (Piece::Post(4.0), 40.0, x));
        assert_eq!(on(PLATE, &posts), want, "{web}");
    }
}

#[test]
fn a_pin_needs_material_under_it() {
    for (thick, want) in [(0.5, Nothing), (1.0, Pin), (5.0, Pin)] {
        let post = [(Piece::Post(4.0), 40.0, 0.0)];
        assert_eq!(on((60.0, 60.0, thick), &post), want, "{thick}");
    }
}

#[test]
fn a_low_boss_beside_the_post_stays_on_the_plate() {
    let post = (Piece::Post(4.0), 40.0, -20.0);
    for tall in [1.0, 5.0, 10.0, 20.0] {
        let boss = (Piece::Post(20.0), tall, 20.0);
        assert_eq!(on(WIDE, &[post, boss]), Pin, "{tall}");
    }
    // A wall that is higher than the post and has no room: the pin alone does not help.
    let wall = (Piece::Block(2.0, 30.0), 45.0, 20.0);
    assert_eq!(on(WIDE, &[post, wall]), Nothing);
}
