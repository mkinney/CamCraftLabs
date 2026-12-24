//! The ways to hold each setup of the plan (CamCraftLabs#1084): the machinist's answer for each
//! stored part is written down here before the code that computes it, and the table of holding
//! methods checks its own sources like the rules do.
//!
//! The machinist's answers (3 mm of grip and a 101.6 mm / 4 in vise, unless said otherwise):
//!
//! - `plain_block` (60 x 40 x 20): a vise across the 40 mm (faces 2 and 3), with the 60 mm along
//!   the jaws. It is 20 mm tall, so parallels do; step jaws add nothing.
//! - `low_plate` (80 x 50 x 12): a vise across the 50 mm, and step jaws for the low part. A 40 mm
//!   vise does not open to 50 mm: clamps on a plate, over the flat bottom.
//! - A long bar (300 x 40 x 20): a vise across the 40 mm, never across the 300 mm; the ends stick
//!   out of the jaws and want support.
//! - A large plate (300 x 250 x 20): no 4 in vise takes it: clamps on a plate, no soft jaws.
//! - A bar whose long sides lean in towards the top (150 x 80 x 20, 4 mm each): the top setup cuts
//!   those sides and leaves the ends, 150 mm apart: clamps on a plate. Turned over, with the sides
//!   done: soft jaws across the 80 mm.
//! - A block (95 x 95 x 20) that lies turned in the file is still 95 mm wide: no plate for it.
//! - `machinability_demo` (120 x 80 x 40 with an R6 boss) and `thin_tube` (a block with an R8
//!   tube on it): blocks, held in a vise. The boss is cut, and it is not the part's outline.
//! - `round_bar` (R15 x 60): standing, a chuck or collet first, V jaws next, soft jaws bored to
//!   the round last. Lying across the tool, V jaws first, then a chuck on an indexer, then the
//!   vise on the two end discs; with setups from the sides only, they cut the round face, and the
//!   end discs are all that is left. When the setup turns the round face itself, none of them: leave
//!   stock to grip.
//! - `thin_plate` (80 x 50 x 2): too thin for the jaws: tape, glue or a vacuum table (no clamping
//!   pressure), toe clamps at the edges, or a frame of stock left round it.
//! - `no_clamp` (no two parallel faces): from the top the setup cuts the two sloped sides, so
//!   what is left are two sides at a corner: grip stock left on. Turned over, with the sides done
//!   and staying: soft jaws cut to the outline.
//! - `through_holes` (60 x 40 x 10, four D6): a vise, and step jaws for the low part. In a second
//!   setup that leaves the face round the holes, they can take screws to a plate; when that setup
//!   faces it, the tool would meet the screw heads, so no screws. In the first setup there are no
//!   holes yet.

mod common;

use common::data;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V};
use machinability::plan::{Hold, Setup};
use machinability::settings::six_axes;
use machinability::{Settings, analyze, holdways, reader};

fn part(name: &str) -> Brep {
    reader::load(&data(&format!("parts/{name}.brep.json"))).expect("load")
}

fn analyse(name: &str, s: &Settings) -> machinability::Analysis {
    analyze(name, &part(name), s).expect("analyze")
}

/// Every face of the part is cut, the stock faces too: a top and a bottom setup.
fn both_sides() -> Settings {
    Settings {
        directions: six_axes(),
        machine_stock_faces: true,
        ..Settings::default()
    }
}

/// `plain_block` with its box stretched to `size` (its faces are square to the axes).
fn block(size: V) -> Brep {
    let mut b = part("plain_block");
    let k = [size[0] / 60.0, size[1] / 40.0, size[2] / 20.0];
    let to = |p: &mut V| (0..3).for_each(|i| p[i] *= k[i]);
    for f in &mut b.faces {
        f.vertices.iter_mut().for_each(to);
        f.origin.iter_mut().for_each(to);
        let n = (0..3).find(|&i| f.normal[i].abs() > 0.5).expect("a side");
        f.area *= k[(n + 1) % 3] * k[(n + 2) % 3];
    }
    for e in &mut b.edges {
        [&mut e.a, &mut e.b, &mut e.mid].into_iter().for_each(to);
    }
    b.volume *= k[0] * k[1] * k[2];
    b
}

/// The ids of the ways offered for setup `i`, best first.
fn ids(a: &machinability::Analysis, i: usize) -> Vec<&str> {
    a.hold_ways[i].iter().map(|w| w.id.as_str()).collect()
}

fn reason(a: &machinability::Analysis, i: usize, j: usize) -> &str {
    &a.hold_ways[i][j].reason
}

#[test]
fn a_plain_block_is_held_across_its_narrow_side() {
    let a = analyse("plain_block", &Settings::default());
    assert_eq!(a.setup_plan.len(), 1);
    assert_eq!(ids(&a, 0), ["vise"]);
    let why = reason(&a, 0, 0);
    assert!(
        why.contains("two parallel faces (2 and 3) 40.0 mm apart"),
        "{why}"
    );
    assert!(why.contains("60.0 mm long in 101.6 mm jaws"), "{why}");
}

#[test]
fn a_low_plate_gets_step_jaws_and_a_plate_with_clamps_when_the_vise_is_small() {
    let a = analyse("low_plate", &Settings::default());
    assert_eq!(ids(&a, 0), ["vise", "step_jaws"]);
    let why = reason(&a, 0, 1);
    assert!(why.contains("only 12.0 mm tall"), "{why}");
    let s = Settings {
        vise_width: 40.0,
        ..Settings::default()
    };
    let a = analyse("low_plate", &s);
    assert_eq!(ids(&a, 0), ["plate_clamps"]);
    let why = reason(&a, 0, 0);
    assert!(
        why.contains("50.0 mm across at its narrowest, more than a 40.0 mm vise"),
        "{why}"
    );
}

#[test]
fn a_long_bar_is_held_across_and_a_large_plate_is_clamped_down() {
    let s = Settings::default();
    let a = analyze("bar", &block([300.0, 40.0, 20.0]), &s).expect("analyze");
    assert_eq!(ids(&a, 0), ["vise"]);
    let why = reason(&a, 0, 0);
    assert!(
        why.contains("(2 and 3) 40.0 mm apart") && why.contains("ends stick out"),
        "{why}"
    );
    let a = analyze("plate", &block([300.0, 250.0, 20.0]), &s).expect("analyze");
    assert_eq!(ids(&a, 0), ["plate_clamps"]);
}

/// Every point of the part moved by `to`; the normals stay.
fn moved(b: &mut Brep, to: impl Fn(&mut V)) {
    for f in &mut b.faces {
        f.vertices.iter_mut().for_each(&to);
        f.origin.iter_mut().for_each(&to);
    }
    for e in &mut b.edges {
        [&mut e.a, &mut e.b, &mut e.mid].into_iter().for_each(&to);
    }
}

/// `block(size)` with its two long sides leaning in by `lean` at the top.
fn leaning(size: V, lean: f64) -> Brep {
    let mut b = block(size);
    moved(&mut b, |p| {
        if p[2] > size[2] / 2.0 {
            p[1] -= lean * p[1].signum();
        }
    });
    let l = size[2].hypot(lean);
    for f in b.faces.iter_mut().filter(|f| f.normal[1].abs() > 0.5) {
        f.normal = [0.0, f.normal[1] * size[2] / l, lean / l];
        f.area *= l / size[2];
    }
    b
}

/// The part turned about the vertical axis.
fn turned(mut b: Brep, degrees: f64) -> Brep {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let to = |p: &mut V| *p = [p[0] * cos - p[1] * sin, p[0] * sin + p[1] * cos, p[2]];
    moved(&mut b, to);
    b.faces.iter_mut().for_each(|f| to(&mut f.normal));
    b
}

#[test]
fn soft_jaws_close_on_the_sides_that_stay_not_on_the_narrow_ones_being_cut() {
    let s = Settings::default();
    let bars = [
        ([150.0, 80.0, 20.0], 4.0),
        ([300.0, 60.0, 20.0], 5.0),
        ([300.0, 60.0, 20.0], 1.0),
    ];
    for (size, lean) in bars {
        let a = analyze("bar", &leaning(size, lean), &s).expect("analyze");
        assert_eq!(a.setup_plan[0].faces, [2, 3]);
        assert_eq!(ids(&a, 0), ["plate_clamps"], "{size:?}");
        let (why, apart) = (reason(&a, 0, 0), format!("{:.1} mm apart", size[0]));
        assert!(why.contains(&apart), "{why}");
    }
    // The first bar from the top, then turned over with the sides done; also turned in the file.
    let setup = |side: &str, z: f64, faces: &[usize], face: usize| Setup {
        side: side.into(),
        direction: [0.0, 0.0, z],
        faces: faces.to_vec(),
        hold: Hold::Seat { face },
    };
    let plan = [
        setup("top", 1.0, &[2, 3, 5], 4),
        setup("bottom", -1.0, &[4], 5),
    ];
    for angle in [0.0, 7.0, 45.0] {
        let b = turned(leaning(bars[0].0, bars[0].1), angle);
        let ways = holdways::advices(&b, &Mesh::from_brep(&b), &plan, &s).expect("advices");
        let ids: Vec<Vec<&str>> = ways
            .iter()
            .map(|w| w.iter().map(|w| w.id.as_str()).collect())
            .collect();
        assert_eq!(ids, [["plate_clamps"], ["soft_jaws"]], "at {angle}");
        assert!(ways[0][0].reason.contains("150.0 mm apart"), "{ways:?}");
        assert!(ways[1][0].reason.contains("80.0 mm across"), "{ways:?}");
    }
}

#[test]
fn the_width_of_a_part_does_not_depend_on_how_it_lies_in_the_file() {
    let s = Settings::default();
    for angle in [0.0, 7.0, 30.0, 45.0] {
        let a = analyze("block", &turned(block([95.0, 95.0, 20.0]), angle), &s);
        let a = a.expect("analyze");
        assert!(!ids(&a, 0).contains(&"plate_clamps"), "{:?}", ids(&a, 0));
        let a = analyze("block", &turned(block([110.0, 105.0, 20.0]), angle), &s);
        let a = a.expect("analyze");
        assert_eq!(ids(&a, 0)[0], "plate_clamps", "at {angle}");
        let why = reason(&a, 0, 0);
        assert!(why.contains("105.0 mm across"), "at {angle}: {why}");
    }
}

#[test]
fn a_block_with_a_round_boss_is_no_round_part() {
    for name in ["machinability_demo", "thin_tube"] {
        for vise_width in [101.6, 152.4] {
            let s = Settings {
                vise_width,
                ..Settings::default()
            };
            assert_eq!(ids(&analyse(name, &s), 0), ["vise"], "{name}");
        }
    }
}

#[test]
fn a_round_bar_is_offered_a_chuck_or_v_jaws_first() {
    let standing = ["chuck_collet", "v_jaw", "soft_jaws"];
    let a = analyse("round_bar", &Settings::default());
    assert_eq!(a.setup_plan[0].hold, Hold::Seat { face: 1 });
    assert_eq!(ids(&a, 0), standing);
    let why = reason(&a, 0, 0);
    assert!(why.contains("round stock, D30.0 mm over 60.0 mm"), "{why}");
    let lying = Settings {
        directions: vec![[1.0, 0.0, 0.0]],
        ..Settings::default()
    };
    let a = analyse("round_bar", &lying);
    // From this side alone the setup cuts the round face, so only the end discs are left; the V
    // jaws for a lying bar are in hold_ways_shared.rs.
    assert_eq!(a.setup_plan[0].faces, [0]);
    assert_eq!(ids(&a, 0), ["vise"]);
    // The round face is cut in the first setup, and done and free in the second.
    let a = analyse("round_bar", &both_sides());
    assert_eq!(ids(&a, 0), ["stock_left"]);
    assert_eq!(ids(&a, 1), standing);
    // A CAD program may write the round face as two halves.
    let mut b = part("round_bar");
    let id = b.faces.len();
    let whole = b.faces.iter_mut().find(|f| f.concave == Some(false));
    let whole = whole.expect("the round face");
    whole.area /= 2.0;
    let mut half = whole.clone();
    half.id = id;
    half.triangles = whole.triangles.split_off(whole.triangles.len() / 2);
    b.faces.push(half);
    let a = analyze("halves", &b, &Settings::default()).expect("analyze");
    assert_eq!(ids(&a, 0), standing);
}

#[test]
fn a_thin_sheet_is_held_with_no_pressure_first() {
    let a = analyse("thin_plate", &Settings::default());
    assert_eq!(a.setup_plan[0].hold, Hold::Seat { face: 4 });
    assert_eq!(ids(&a, 0), ["tape_glue_vacuum", "toe_clamps", "tabs_frame"]);
    let why = reason(&a, 0, 0);
    assert!(why.contains("2.0 mm thin"), "{why}");
    // The edges are cut in the first setup: nothing for toe clamps to press on.
    let a = analyse("thin_plate", &both_sides());
    assert!(!ids(&a, 0).contains(&"toe_clamps"), "{:?}", ids(&a, 0));
}

#[test]
fn a_part_with_no_parallel_faces_gets_soft_jaws_only_when_its_sides_stay() {
    let a = analyse("no_clamp", &Settings::default());
    assert_eq!(a.setup_plan[0].faces, [3, 4, 5]);
    assert_eq!(ids(&a, 0), ["stock_left"]);
    let a = analyse("no_clamp", &both_sides());
    assert_eq!(ids(&a, 0), ["stock_left"]);
    assert_eq!(a.setup_plan[1].side, "bottom");
    assert_eq!(ids(&a, 1), ["soft_jaws"]);
}

#[test]
fn the_parts_own_holes_hold_it_only_after_a_setup_made_them() {
    let a = analyse("through_holes", &Settings::default());
    assert_eq!(ids(&a, 0), ["vise", "step_jaws"]);
    let a = analyse("through_holes", &both_sides());
    assert_eq!(ids(&a, 0), ["stock_left"]);
    // The second setup faces the bottom (face 0), where the screw heads would stand.
    assert_eq!(a.setup_plan[1].faces, [0]);
    assert_eq!(ids(&a, 1), ["vise", "step_jaws"]);
    let b = part("through_holes");
    let setup = |side: &str, z: f64, faces: &[usize], face: usize| Setup {
        side: side.into(),
        direction: [0.0, 0.0, z],
        faces: faces.to_vec(),
        hold: Hold::Seat { face },
    };
    let mesh = Mesh::from_brep(&b);
    // A second setup that leaves that face, and cuts a side: the four holes hold the part.
    let plan = [
        setup("top", 1.0, &[6, 7, 8, 9], 0),
        setup("bottom", -1.0, &[1], 5),
    ];
    let ways = holdways::advices(&b, &mesh, &plan, &Settings::default()).expect("advices");
    let held: Vec<&str> = ways[1].iter().map(|w| w.id.as_str()).collect();
    assert_eq!(held, ["vise", "step_jaws", "own_holes"]);
    let why = &ways[1][2].reason;
    assert!(why.contains("4 through holes"), "{why}");
    // The top first, then the bottom with the holes: the first setup has none to use.
    let plan = [
        setup("top", 1.0, &[5], 0),
        setup("bottom", -1.0, &[6, 7, 8, 9], 5),
    ];
    let ways = holdways::advices(&b, &mesh, &plan, &Settings::default()).expect("advices");
    assert!(
        ways.iter().flatten().all(|w| w.id != "own_holes"),
        "{ways:?}"
    );
}

#[test]
fn the_ways_render_in_words() {
    let a = analyse("low_plate", &Settings::default());
    let w = &a.hold_ways[0][0];
    let line = holdways::way_line(w);
    assert!(line.starts_with(&w.name), "{line}");
    assert!(
        line.contains(&w.reason) && line.contains(&w.watch),
        "{line}"
    );
    let all = holdways::lines(&a.hold_ways[0]);
    assert!(all.contains("; or "), "{all}");
    let panel = holdways::panel_line(&a.setup_plan[0], &a.hold_ways[0]);
    assert!(panel.starts_with("hold top: "), "{panel}");
}

#[test]
fn the_table_checks_its_own_sources_like_the_rules() {
    let rows = holdways::rows().expect("rows");
    assert!(
        holdways::check(&rows).is_empty(),
        "{:?}",
        holdways::check(&rows)
    );
    // One row per condition, and every condition of the code is offered by a row.
    let mut when: Vec<&str> = rows.iter().map(|r| r.when.as_str()).collect();
    when.sort_unstable();
    let mut conditions: Vec<&str> = holdways::CONDITIONS.to_vec();
    conditions.sort_unstable();
    assert_eq!(when, conditions);
    for r in &rows {
        assert!(!r.id.is_empty() && !r.name.is_empty(), "{:?}", r.id);
        assert!(!r.suits.is_empty() && !r.watch.is_empty(), "{}", r.id);
        assert!(!r.source.is_empty(), "{}", r.id);
    }
}

#[test]
fn the_vise_width_is_a_setting_the_cli_takes() {
    let file = data("parts/low_plate.brep.json");
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_machinability"))
        .args(["analyze", &file, "--vise-width", "40", "--format", "text"])
        .output()
        .expect("run machinability");
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let text = String::from_utf8(o.stdout).expect("utf-8");
    assert!(text.contains("more than a 40.0 mm vise"), "{text}");
    // The six sides change nothing here: the plate is still one setup from the top.
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_machinability"))
        .args(["analyze", &file, "--directions", "6", "--format", "text"])
        .output()
        .expect("run machinability");
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let text = String::from_utf8(o.stdout).expect("utf-8");
    assert!(text.contains("held in a vise on faces 2 and 3"), "{text}");
}
