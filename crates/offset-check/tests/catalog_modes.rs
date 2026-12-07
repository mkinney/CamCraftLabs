//! The catalog comparison modes (`on`, `rings`, `inside`, `circle`, open
//! sides, direction, not-an-offset) on small projects that are written here:
//! a correct path agrees, a path that is off is a difference. The real
//! catalog needs a CamCraft checkout; these tests need nothing.

use std::fs;

use offset_check::cases::CaseFile;
use offset_check::run::{Status, run};

/// A square floor, 10 x 10 mm at Z 5.
const FLOOR: &str = "v 0 0 5\nv 10 0 5\nv 10 10 5\nv 0 10 5\nf 1 2 3 4\n";

fn feed(a: [f64; 2], b: [f64; 2]) -> String {
    format!(
        "{{\"kind\":\"feed\",\"from\":[{},{},5],\"to\":[{},{},5]}}",
        a[0], a[1], b[0], b[1]
    )
}

fn arc(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> String {
    format!(
        "{{\"kind\":\"feed\",\"from\":[{},{},5],\"to\":[{},{},5],\"arc\":{{\"center\":[{},{}],\"ccw\":true}}}}",
        a[0], a[1], b[0], b[1], c[0], c[1]
    )
}

fn rapid() -> String {
    "{\"kind\":\"rapid\",\"from\":[0,0,9],\"to\":[0,0,5]}".into()
}

/// A closed rectangle as four feed moves, counterclockwise or clockwise.
fn rect(lo: f64, hi: f64, ccw: bool) -> Vec<String> {
    let c = [[lo, lo], [hi, lo], [hi, hi], [lo, hi], [lo, lo]];
    let mut pts: Vec<[f64; 2]> = c.to_vec();
    if !ccw {
        pts.reverse();
    }
    pts.windows(2).map(|w| feed(w[0], w[1])).collect()
}

/// Runs one catalog case on a project with one 4 mm tool and the given
/// operation parameters (the JSON inside `"params":{...}`) and moves.
fn status(tag: &str, obj: Option<&str>, params: &str, moves: &[String], extra: &str) -> Status {
    status_in(tag, obj, "", params, moves, extra)
}

/// The same, with extra entities (for example a sketch, ending in a comma)
/// in front of the tool.
fn status_in(
    tag: &str,
    obj: Option<&str>,
    entities: &str,
    params: &str,
    moves: &[String],
    extra: &str,
) -> Status {
    let dir = std::env::temp_dir().join(format!("offset-check-modes-{}-{tag}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    if let Some(o) = obj {
        fs::write(dir.join("m.obj"), o).unwrap();
    }
    fs::write(
        dir.join("p.camproj"),
        format!(
            "{{\"entities\":[{entities}{{\"kind\":\"tool\",\"name\":\"T\",\"tool\":{{\"diameter\":4.0}}}},\
             {{\"kind\":\"operation\",\"name\":\"P\",\"operation\":{{\"tool\":\"T\",\"order\":0,\
             \"params\":{{{params}}},\"cache\":{{\"moves\":[{}]}}}}}}]}}",
            moves.join(",")
        ),
    )
    .unwrap();
    let text = format!(
        "[tolerance]\nhausdorff=0.01\nsag=0.002\ndensity=0.02\n\
         [[catalog]]\nname=\"c\"\ncamproj=\"p.camproj\"\nop=\"P\"\n{extra}"
    );
    let rows = run(&CaseFile::parse(&text).unwrap(), Some(&dir));
    fs::remove_dir_all(&dir).unwrap();
    rows.into_iter().next().unwrap().status
}

const POCKET: &str = "\"pocket\":{\"stock_to_leave\":0.0,\"stepover\":2.0}";
const FLOOR_CASE: &str = "boundary=\"obj_floor\"\nobj=\"m.obj\"\nfloor_z=5.0\n";

#[test]
fn on_mode_accepts_a_tab_gap_and_refuses_a_path_that_is_off() {
    // An outside contour with a 4 mm tool: its centre path is 2 mm out. Two
    // straight runs with a gap between them (a tab) lie on it.
    let extra = format!("{FLOOR_CASE}side=\"outside\"\nmode=\"on\"\n");
    let good = [
        rapid(),
        feed([0.0, -2.0], [4.0, -2.0]),
        rapid(),
        feed([6.0, -2.0], [10.0, -2.0]),
    ];
    assert_eq!(
        status("on-ok", Some(FLOOR), POCKET, &good, &extra),
        Status::Agree
    );
    let bad = [rapid(), feed([0.0, -1.5], [10.0, -1.5])];
    assert_eq!(
        status("on-bad", Some(FLOOR), POCKET, &bad, &extra),
        Status::Differ
    );
}

#[test]
fn on_mode_cuts_the_lead_in_and_the_lead_out_and_nothing_else() {
    let extra = format!("{FLOOR_CASE}side=\"outside\"\nmode=\"on\"\n");
    // A lead-in from far out and a lead-out that leaves the contour.
    let led = [
        rapid(),
        feed([-3.0, -5.0], [0.0, -2.0]),
        feed([0.0, -2.0], [10.0, -2.0]),
        feed([10.0, -2.0], [13.0, -5.0]),
    ];
    assert_eq!(
        status("lead-ok", Some(FLOOR), POCKET, &led, &extra),
        Status::Agree
    );
    // A third off-contour move is not a lead.
    let long = [
        rapid(),
        feed([-9.0, -9.0], [-6.0, -6.0]),
        feed([-6.0, -6.0], [-3.0, -5.0]),
        feed([-3.0, -5.0], [0.0, -2.0]),
        feed([0.0, -2.0], [10.0, -2.0]),
    ];
    let one_lead = format!("{extra}max_lead_moves=1\n");
    assert_eq!(
        status("lead-long", Some(FLOOR), POCKET, &long, &one_lead),
        Status::Differ
    );
}

#[test]
fn a_contour_that_covers_too_little_fails_the_coverage_rule() {
    let extra = format!("{FLOOR_CASE}side=\"outside\"\nmode=\"on\"\nmin_coverage=0.99\n");
    let one_side = [rapid(), feed([0.0, -2.0], [10.0, -2.0])];
    assert_eq!(
        status("cov", Some(FLOOR), POCKET, &one_side, &extra),
        Status::Differ
    );
}

#[test]
fn inside_mode_refuses_a_move_that_cuts_into_the_wall() {
    // 4 mm tool, 10 mm pocket: the tool centre stays 2 mm from each wall.
    let extra = format!("{FLOOR_CASE}mode=\"inside\"\n");
    let good = [
        rapid(),
        feed([2.0, 5.0], [8.0, 5.0]),
        feed([8.0, 5.0], [8.0, 2.0]),
    ];
    assert_eq!(
        status("in-ok", Some(FLOOR), POCKET, &good, &extra),
        Status::Agree
    );
    let bad = [
        rapid(),
        feed([2.0, 5.0], [8.0, 5.0]),
        feed([8.0, 5.0], [8.0, 1.5]),
    ];
    assert_eq!(
        status("in-bad", Some(FLOOR), POCKET, &bad, &extra),
        Status::Differ
    );
}

#[test]
fn inside_mode_with_a_reach_limit_refuses_passes_that_stay_away_from_the_walls() {
    let near = [rapid(), feed([4.0, 4.0], [6.0, 4.0])];
    let extra = format!("{FLOOR_CASE}mode=\"inside\"\nreach=1.0\n");
    assert_eq!(
        status("reach", Some(FLOOR), POCKET, &near, &extra),
        Status::Differ
    );
    let all = rect(2.0, 8.0, true);
    assert_eq!(
        status("reach-ok", Some(FLOOR), POCKET, &all, &extra),
        Status::Agree
    );
}

#[test]
fn rings_mode_wants_each_chain_on_a_ring_and_refuses_one_between_rings() {
    // Rings at 2 mm from the walls, then every 2 mm: squares at inset 2 and 4.
    let extra = format!("{FLOOR_CASE}mode=\"rings\"\n");
    let mut good = vec![rapid()];
    good.extend(rect(2.0, 8.0, true));
    good.push(rapid());
    good.extend(rect(4.0, 6.0, true));
    assert_eq!(
        status("ring-ok", Some(FLOOR), POCKET, &good, &extra),
        Status::Agree
    );
    let mut bad = vec![rapid()];
    bad.extend(rect(2.0, 8.0, true));
    bad.push(rapid());
    bad.extend(rect(3.0, 7.0, true));
    assert_eq!(
        status("ring-bad", Some(FLOOR), POCKET, &bad, &extra),
        Status::Differ
    );
}

#[test]
fn rings_mode_takes_a_move_from_one_ring_to_the_next_as_a_link() {
    let extra = format!("{FLOOR_CASE}mode=\"rings\"\n");
    let mut moves = vec![rapid()];
    moves.extend(rect(2.0, 8.0, true));
    moves.push(feed([2.0, 2.0], [4.0, 4.0])); // the link, 2.83 mm
    moves.extend(rect(4.0, 6.0, true));
    assert_eq!(
        status("ring-link", Some(FLOOR), POCKET, &moves, &extra),
        Status::Agree
    );
}

#[test]
fn circle_boundary_from_a_hole_agrees_and_a_wrong_radius_differs() {
    // A bore of radius 5 at (10, 10), 4 mm tool: a path of radius 3.
    let params = "\"bore\":{\"stock_to_leave\":0.0,\"holes\":[{\"xy\":[10,10],\"radius\":5.0}]}";
    let extra = "boundary=\"circle\"\nhole=0\n";
    let ring = |r: f64| {
        vec![
            rapid(),
            arc([10.0 + r, 10.0], [10.0 - r, 10.0], [10.0, 10.0]),
            arc([10.0 - r, 10.0], [10.0 + r, 10.0], [10.0, 10.0]),
        ]
    };
    assert_eq!(
        status("c-ok", None, params, &ring(3.0), extra),
        Status::Agree
    );
    assert_eq!(
        status("c-bad", None, params, &ring(3.5), extra),
        Status::Differ
    );
}

#[test]
fn an_open_side_is_not_a_wall_and_its_air_is_not_compared() {
    // The pocket is open at +x. With a wall there, the offset would turn at
    // x 8; the open side moves it 20 mm out.
    let extra = format!("{FLOOR_CASE}open_side=\"+x\"\nopen_extend=20.0\nmode=\"on\"\n");
    // A run along the lower wall that leaves the model (x 10) is on the
    // reference; the part that is in the air is not compared.
    let good = [
        rapid(),
        feed([2.0, 2.0], [9.0, 2.0]),
        feed([9.0, 2.0], [14.0, 2.0]),
    ];
    assert_eq!(
        status("open-ok", Some(FLOOR), POCKET, &good, &extra),
        Status::Agree
    );
    let bad = [rapid(), feed([2.0, 1.5], [9.0, 1.5])];
    assert_eq!(
        status("open-bad", Some(FLOOR), POCKET, &bad, &extra),
        Status::Differ
    );
}

#[test]
fn edge_work_follows_the_boundary_and_direction_can_be_left_free() {
    let extra = format!("{FLOOR_CASE}side=\"edge\"\n");
    let cw = rect(0.0, 10.0, false);
    assert_eq!(
        status("dir-cw", Some(FLOOR), POCKET, &cw, &extra),
        Status::Differ
    );
    let free = format!("{extra}direction_free=true\n");
    assert_eq!(
        status("dir-free", Some(FLOOR), POCKET, &cw, &free),
        Status::Agree
    );
    let ccw = rect(0.0, 10.0, true);
    assert_eq!(
        status("dir-ccw", Some(FLOOR), POCKET, &ccw, &extra),
        Status::Agree
    );
    // Free direction does not hide a path that is off.
    let off = rect(0.5, 9.5, false);
    assert_eq!(
        status("dir-off", Some(FLOOR), POCKET, &off, &free),
        Status::Differ
    );
}

#[test]
fn an_operation_without_an_offset_path_says_so() {
    let s = status(
        "none",
        None,
        POCKET,
        &[rapid()],
        "boundary=\"none\"\ntriage=\"A drill.\"\n",
    );
    assert_eq!(s, Status::NotOffset("A drill.".into()));
    assert!(!s.is_failure());
}

#[test]
fn the_case_file_refuses_what_it_cannot_run() {
    let head = "[tolerance]\nhausdorff=0.01\nsag=0.002\ndensity=0.02\n\
                [[catalog]]\nname=\"c\"\ncamproj=\"p\"\nop=\"P\"\n";
    let bad = |extra: &str| CaseFile::parse(&format!("{head}{extra}")).unwrap_err();
    assert!(bad("boundary=\"none\"\n").contains("needs a triage"));
    assert!(bad("boundary=\"slot\"\nmode=\"zigzag\"\n").contains("unknown mode"));
    assert!(bad("boundary=\"slot\"\nside=\"left\"\n").contains("unknown side"));
    assert!(bad("boundary=\"blob\"\n").contains("unknown boundary"));
    assert!(bad("boundary=\"sketch\"\n").contains("sketch name"));
    assert!(bad("boundary=\"obj_floor\"\n").contains("needs obj and floor_z"));
    let open = "boundary=\"obj_floor\"\nobj=\"m\"\nfloor_z=1.0\nopen_side=\"+x\"\n";
    assert!(bad(open).contains("open_extend"));
    let skew =
        "boundary=\"obj_floor\"\nobj=\"m\"\nfloor_z=1.0\nopen_side=\"up\"\nopen_extend=1.0\n";
    assert!(bad(skew).contains("unknown open_side"));
}

/// A sketch of two overlapping squares, each its own chain.
const SKETCH: &str = "{\"kind\":\"sketch\",\"name\":\"rim\",\"sketch\":{\"join_tolerance\":0.01,\"primitives\":[\
    {\"line\":{\"layer\":0,\"a\":[0,0],\"b\":[10,0]}},{\"line\":{\"layer\":0,\"a\":[10,0],\"b\":[10,10]}},\
    {\"line\":{\"layer\":0,\"a\":[10,10],\"b\":[0,10]}},{\"line\":{\"layer\":0,\"a\":[0,10],\"b\":[0,0]}},\
    {\"line\":{\"layer\":1,\"a\":[5,5],\"b\":[15,5]}},{\"line\":{\"layer\":1,\"a\":[15,5],\"b\":[15,15]}},\
    {\"line\":{\"layer\":1,\"a\":[15,15],\"b\":[5,15]}},{\"line\":{\"layer\":1,\"a\":[5,15],\"b\":[5,5]}}]}},";

#[test]
fn a_sketch_boundary_is_one_region_for_each_chain_and_overlap_is_not_merged() {
    let extra = "boundary=\"sketch\"\nsketch=\"rim\"\nside=\"edge\"\n";
    let mut both = rect(0.0, 10.0, true);
    both.push(rapid());
    both.extend(rect(5.0, 15.0, true));
    assert_eq!(
        status_in("sk-ok", None, SKETCH, POCKET, &both, extra),
        Status::Agree
    );
    // One chain is missing from the path: a loop with no partner.
    let one = rect(0.0, 10.0, true);
    assert_eq!(
        status_in("sk-one", None, SKETCH, POCKET, &one, extra),
        Status::Differ
    );
    // The union of the two squares would have no loop at (5, 5): a path that
    // merged them is a difference too.
    let merged = [
        feed([0.0, 0.0], [10.0, 0.0]),
        feed([10.0, 0.0], [10.0, 5.0]),
        feed([10.0, 5.0], [15.0, 5.0]),
        feed([15.0, 5.0], [15.0, 15.0]),
        feed([15.0, 15.0], [5.0, 15.0]),
        feed([5.0, 15.0], [5.0, 10.0]),
        feed([5.0, 10.0], [0.0, 10.0]),
        feed([0.0, 10.0], [0.0, 0.0]),
    ];
    assert_eq!(
        status_in("sk-merged", None, SKETCH, POCKET, &merged, extra),
        Status::Differ
    );
    let bad = "boundary=\"sketch\"\nsketch=\"nope\"\nside=\"edge\"\n";
    assert!(status_in("sk-name", None, SKETCH, POCKET, &both, bad).is_failure());
}

#[test]
fn a_project_with_no_cutting_move_is_an_error_not_a_pass() {
    let extra = format!("{FLOOR_CASE}mode=\"inside\"\n");
    let s = status("empty", Some(FLOOR), POCKET, &[rapid()], &extra);
    assert!(s.is_failure(), "{s:?}");
}
