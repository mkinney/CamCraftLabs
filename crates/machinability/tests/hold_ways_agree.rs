//! The ways to hold a setup never contradict the setup itself (CamCraftLabs#1084), on every stored
//! part, from each of the six sides, with and without the stock faces cut:
//! 1. no way presses on a surface that the setup cuts, or on one that a cut surface hides;
//! 2. the line of the plan names no way that the advice rules out;
//! 3. the advice is the same however the part is turned in the file.

mod common;

use common::{data, transform};
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, dot};
use machinability::plan::{Hold, Setup, setup_text};
use machinability::settings::six_axes;
use machinability::sizes::{extent, square_to};
use machinability::{Settings, access, holdways, plan, reader};

const VISES: [f64; 3] = [25.0, 60.0, 101.6];

fn part(name: &str) -> Brep {
    reader::load(&data(&format!("parts/{name}.brep.json"))).expect("load")
}

fn stored() -> Vec<(String, Brep)> {
    let mut names: Vec<String> = std::fs::read_dir(data("parts"))
        .expect("the parts")
        .filter_map(|e| e.expect("entry").file_name().into_string().ok())
        .filter_map(|n| n.strip_suffix(".brep.json").map(str::to_string))
        .collect();
    names.sort();
    assert!(names.len() > 20, "{names:?}");
    names.into_iter().map(|n| (n.clone(), part(&n))).collect()
}

/// One setup with its place in the plan and the ways offered for it.
struct Case<'a> {
    name: String,
    brep: &'a Brep,
    mesh: &'a Mesh,
    setup: &'a Setup,
    vise: f64,
    ways: &'a [holdways::Way],
}

impl Case<'_> {
    fn has(&self, id: &str) -> bool {
        self.ways.iter().any(|w| w.id == id)
    }
}

/// Each setup of each stored part: every side alone and all six as one plan.
fn each_setup(check: impl Fn(&Case)) {
    let mut sets: Vec<Vec<usize>> = (0..6).map(|k| vec![k]).collect();
    sets.push((0..6).collect());
    for (name, brep) in &stored() {
        let mesh = Mesh::from_brep(brep);
        let six = Settings {
            directions: six_axes(),
            ..Settings::default()
        };
        let acc = access::compute(brep, &mesh, &six);
        for set in &sets {
            for machine_stock_faces in [false, true] {
                for vise_width in VISES {
                    let s = Settings {
                        machine_stock_faces,
                        vise_width,
                        ..six.clone()
                    };
                    let setups = plan::plan(brep, &mesh, &acc, set, &s);
                    let all = holdways::advices(brep, &mesh, &setups, &s).expect("advices");
                    for (setup, ways) in setups.iter().zip(&all) {
                        check(&Case {
                            name: format!(
                                "{name} {} of {} stock={machine_stock_faces} vise={vise_width}",
                                setup.side,
                                set.len()
                            ),
                            brep,
                            mesh: &mesh,
                            setup,
                            vise: vise_width,
                            ways,
                        });
                    }
                }
            }
        }
    }
}

/// The number before `after` in a reason: `the part is 64.6 mm across them`.
fn number(text: &str, after: &str) -> f64 {
    let head = text.split(after).next().expect("a number");
    let word = head.split_whitespace().last().expect("a number");
    let word = word.trim_start_matches('D');
    word.parse().unwrap_or_else(|_| panic!("{text}"))
}

/// Two jaws `open` apart both touch a side that the setup leaves: at the outermost points of the
/// part, not at a boss behind them.
fn jaws_touch(c: &Case, open: f64) -> bool {
    let d = c.setup.direction;
    let (u, v) = square_to(d);
    let touches = |a: V| {
        let far = |p: V| dot(p, a);
        let all = c.brep.faces.iter().flat_map(|f| f.vertices.iter());
        let out = all.map(|p| far(*p)).fold(f64::MIN, f64::max);
        c.mesh.tris.iter().any(|t| {
            !c.setup.faces.contains(&t.face)
                && dot(t.n, a) > 0.7
                && [t.a, t.b, t.c].iter().any(|p| far(*p) > out - 0.05)
        })
    };
    (0..720).any(|k| {
        let (sin, cos) = (f64::from(k) * 0.25).to_radians().sin_cos();
        let a = [0, 1, 2].map(|i| u[i] * cos + v[i] * sin);
        (extent(c.brep, a) - open).abs() < 0.2 && touches(a) && touches(a.map(|x| -x))
    })
}

#[test]
fn no_way_presses_on_what_the_setup_cuts() {
    each_setup(|c| {
        let cut = &c.setup.faces;
        if c.has("v_jaw") || c.has("chuck_collet") {
            // The round face the reason names by its diameter stays.
            let named = c.ways.iter().find(|w| w.reason.contains("round stock, D"));
            let d = number(&named.expect("a reason").reason, " mm over");
            let is_it = |r: f64| format!("{:.1}", 2.0 * r) == format!("{d:.1}");
            let mut round = c.brep.faces.iter().filter(|f| f.concave == Some(false));
            assert!(
                round.all(|f| !f.radius.is_some_and(is_it) || !cut.contains(&f.id)),
                "{}",
                c.name
            );
            assert!(!c.has("stock_left"), "{}: {:?}", c.name, c.ways);
        }
        for w in c.ways {
            let open = match w.id.as_str() {
                "soft_jaws" => number(&w.reason, " mm across them"),
                "plate_clamps" if w.reason.contains("mm apart") => number(&w.reason, " mm apart"),
                _ => continue,
            };
            assert!(jaws_touch(c, open), "{}: {}", c.name, w.reason);
        }
        // Clamps on a plate press on the top or on two edges: something of them must stay.
        if c.has("plate_clamps") {
            let d = c.setup.direction;
            let stays = c
                .mesh
                .tris
                .iter()
                .any(|t| !cut.contains(&t.face) && dot(t.n, d) > -0.5);
            assert!(stays, "{}: {:?}", c.name, c.ways);
        }
        assert!(!(c.has("toe_clamps") && c.has("stock_left")), "{}", c.name);
    });
}

/// The boss of these parts stays while the sides of the block round it are cut: the jaws meet
/// the block, not the boss.
#[test]
fn soft_jaws_do_not_close_on_a_boss_inside_the_block_that_is_cut() {
    for name in ["thin_tube", "loft_boss", "loft_overhang", "spline_logo"] {
        let s = Settings {
            directions: vec![[0.0, 0.0, -1.0]],
            machine_stock_faces: true,
            ..Settings::default()
        };
        let a = machinability::analyze(name, &part(name), &s).expect("analyze");
        let ids: Vec<&str> = a.hold_ways[0].iter().map(|w| w.id.as_str()).collect();
        assert_eq!(ids, ["stock_left"], "{name}");
    }
}

fn setup(side: &str, z: f64, faces: &[usize]) -> Setup {
    Setup {
        side: side.into(),
        direction: [0.0, 0.0, z],
        faces: faces.to_vec(),
        hold: Hold::None,
    }
}

fn ids(b: &Brep, plan: &[Setup], s: &Settings) -> Vec<Vec<String>> {
    holdways::advices(b, &Mesh::from_brep(b), plan, s)
        .expect("advices")
        .iter()
        .map(|w| w.iter().map(|w| w.id.clone()).collect())
        .collect()
}

/// Screws through plain holes have their heads on the face round the holes.
#[test]
fn screws_through_the_holes_need_the_face_under_their_heads_to_stay() {
    let (b, s) = (part("through_holes"), Settings::default());
    let holes = [6, 7, 8, 9];
    let free = ids(
        &b,
        &[setup("top", 1.0, &holes), setup("bottom", -1.0, &[1])],
        &s,
    );
    assert!(free[1].contains(&"own_holes".to_string()), "{free:?}");
    let faced = ids(
        &b,
        &[setup("top", 1.0, &holes), setup("bottom", -1.0, &[0])],
        &s,
    );
    assert!(!faced[1].contains(&"own_holes".to_string()), "{faced:?}");
}

/// A plate wider than the vise, whose top and four sides are all cut: no place for a clamp.
#[test]
fn clamps_on_a_plate_need_a_surface_that_stays() {
    let b = part("low_plate");
    let s = Settings {
        vise_width: 40.0,
        ..Settings::default()
    };
    // Faces 0 to 3 are the sides, 4 the bottom, 5 the top.
    for (cut, way) in [
        (vec![5], "plate_clamps"),
        (vec![0, 1, 2, 3], "plate_clamps"),
        (vec![0, 1, 2, 3, 5], "stock_left"),
    ] {
        assert_eq!(
            ids(&b, &[setup("top", 1.0, &cut)], &s)[0][0],
            way,
            "{cut:?}"
        );
    }
}

#[test]
fn the_line_of_the_plan_names_no_way_that_the_advice_rules_out() {
    each_setup(|c| {
        let line = setup_text(c.setup);
        assert_eq!(
            line.contains("held in a vise"),
            c.has("vise"),
            "{}: {line} {:?}",
            c.name,
            c.ways
        );
        // It does not know which holes an earlier setup made.
        assert!(!line.contains("own holes"), "{}: {line}", c.name);
        // Tape, glue and vacuum are for a thin part only.
        if line.contains("tape") && !c.has("tape_glue_vacuum") {
            assert!(line.contains("for a thin part"), "{}: {line}", c.name);
        }
        // The vise that is too small is too small for the parallel faces, not for the V jaws.
        if let Hold::WideVise { gap, .. } = c.setup.hold {
            assert!(gap > c.vise, "{}", c.name);
            assert!(line.contains("by its parallel faces"), "{}: {line}", c.name);
        }
    });
}

/// The part and its plan turned together: about the tool, and about an axis along none of the
/// file's axes.
#[test]
fn the_advice_does_not_depend_on_how_a_part_lies_in_the_file() {
    // A turn about `a` (Rodrigues' formula).
    let turn = |a: V, degrees: f64| {
        let (sin, cos) = degrees.to_radians().sin_cos();
        move |p: V| {
            let (k, x) = (dot(a, p) * (1.0 - cos), machinability::geom::cross(a, p));
            [0, 1, 2].map(|i| p[i] * cos + x[i] * sin + a[i] * k)
        }
    };
    let oblique = machinability::geom::unit([1.0, 2.0, 3.0]);
    let six = Settings {
        directions: six_axes(),
        ..Settings::default()
    };
    // The reasons hold sizes only; one rounded digit may differ.
    let same = |a: &str, b: &str| {
        let (a, b): (Vec<&str>, Vec<&str>) = (a.split(' ').collect(), b.split(' ').collect());
        let digits = |w: &str| w.trim_start_matches('D').parse::<f64>();
        a.len() == b.len()
            && a.iter().zip(&b).all(|(x, y)| match (digits(x), digits(y)) {
                (Ok(x), Ok(y)) => (x - y).abs() < 0.11,
                _ => x == y,
            })
    };
    for (name, b) in &stored() {
        let mesh = Mesh::from_brep(b);
        let acc = access::compute(b, &mesh, &six);
        for machine_stock_faces in [false, true] {
            for vise_width in [60.0, 101.6] {
                let s = Settings {
                    machine_stock_faces,
                    vise_width,
                    ..six.clone()
                };
                for k in 0..6 {
                    let plan = plan::plan(b, &mesh, &acc, &[k], &s);
                    let as_is = holdways::advices(b, &mesh, &plan, &s).expect("advices");
                    let tool = plan[0].direction;
                    for (axis, degrees) in [(tool, 7.0), (tool, 40.0), (oblique, 33.0)] {
                        let to = turn(axis, degrees);
                        let turned = transform(b, to, false);
                        let mut p = plan.clone();
                        p[0].direction = to(tool);
                        let m = Mesh::from_brep(&turned);
                        let ways = holdways::advices(&turned, &m, &p, &s).expect("advices");
                        let equal = ways[0].len() == as_is[0].len()
                            && ways[0]
                                .iter()
                                .zip(&as_is[0])
                                .all(|(x, y)| x.id == y.id && same(&x.reason, &y.reason));
                        assert!(
                            equal,
                            "{name} {} stock={machine_stock_faces} vise={vise_width} by {degrees}: \
                             {:?} is not {:?}",
                            plan[0].side, ways[0], as_is[0]
                        );
                    }
                }
            }
        }
    }
}
