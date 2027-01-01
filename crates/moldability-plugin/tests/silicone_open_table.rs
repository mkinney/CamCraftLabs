//! Each part of the check for a silicone mold against "could not run" and "could not judge", with
//! the answer that has to come (CamCraftLabs#961): neither "Ready to make" nor "Can be made, but
//! costly" stands over a part of the check that is open, and a plain part gets no false "Not
//! ready". silicone_open.rs and silicone_open_shape.rs say more of the single cases.
//! Provenance: our own tests on our own parts (data/mold/examples, the mold crate's cut box).

use machinability::brep::Brep;
use moldability_plugin::options::settings;
use moldability_plugin::page::html;
use moldability_plugin::{Checked, check_read, read_step, whole};
use serde_json::{Value, json};

#[path = "../../mold/tests/support/cut_box.rs"]
mod cut_box;
use cut_box::cut_box;

const READY: &str = "Ready to make";
const COSTLY: &str = "Can be made, but costly";
const OPEN: &str = "Not ready: check incomplete";

const FLAT: &str = "the part has no flat face at the opening to stand on";
const HELD: &str = "is not measured in a hole, a pocket or a hollow";
const UNKNOWN: &str = "no elongation at break is known for the silicone";
const FRESH: &str = "only the elongation at break of the fresh silicone is known";
const BOARD: &str = "The board closes";
const CLOSED: &str = "of closed space inside";
const UNFILLED: &str = "is not joined to the opening of the mold";
const SMALL: &str = "too low or too narrow to measure";
const TEXTURE: &str = "The texture is not checked";
const BUILT: &str = "The built mold is not checked";
const WHOLE: &str = "as one surface";

fn example(part: &str) -> Brep {
    let p = format!(
        "{}/../../data/mold/examples/{part}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    read_step(&std::fs::read_to_string(p).expect("a part")).expect("a brep")
}

fn block() -> Brep {
    cut_box([40.0, 40.0, 30.0], &[])
}

/// A second body beside the first that ends below the opening of a mold filled the same way up.
fn two_bodies() -> Brep {
    let mut all = cut_box([20.0, 20.0, 30.0], &[]);
    let count = all.faces.len();
    for mut f in cut_box([10.0, 10.0, 10.0], &[]).faces {
        f.id += count;
        f.vertices.iter_mut().for_each(|p| p[0] += 40.0);
        all.faces.push(f);
    }
    all
}

/// The part as whole.rs reads one whose mesh does not follow its faces: one face.
fn as_one(part: Brep) -> Brep {
    let mut faces = part.faces.into_iter();
    let mut one = faces.next().expect("a face");
    for f in faces {
        let n = one.vertices.len();
        one.vertices.extend(f.vertices);
        one.triangles
            .extend(f.triangles.into_iter().map(|t| t.map(|i| i + n)));
    }
    Brep {
        faces: vec![one],
        ..part
    }
}

fn checked(part: Brep, more: &Value, refused: Option<&str>) -> Result<Checked, String> {
    let mut values = json!({"process": "resin-silicone", "silicone": "smooth-sil-940"});
    for (key, value) in more.as_object().expect("fields") {
        values[key] = value.clone();
    }
    let mut s = settings(&values)?;
    s.silicone.built_refused = refused.map(String::from);
    check_read(part, &s, &[], (&["Part".to_string()], &[]), &[], None)
}

/// What is wrong with the answer of `c`, when it is not `answer` with the sentences `why` only.
fn wrong(name: &str, c: &Checked, answer: &str, why: &[&str]) -> Option<String> {
    let (open, top) = (&c.panel.steps.open, &c.panel.steps.top()[0]);
    let page = html(c);
    let said = why
        .iter()
        .all(|w| open.iter().any(|x| x.contains(w)) && page.contains(w));
    let good = top == answer && open.len() == why.len() && said && page.contains(answer);
    (!good).then(|| format!("{name}: {top:?} for {answer:?}, open: {open:?}"))
}

#[test]
fn each_part_of_the_check_has_its_answer_when_it_could_not_run_or_judge() {
    let void = ([10.0, 10.0, 10.0], [20.0, 20.0, 20.0]);
    let slot = ([20.05, 10.0, 0.0], [20.15, 40.0, 20.0]);
    let with_void = || cut_box([40.0, 40.0, 30.0], &[void]);
    let with_slot = || cut_box([100.0, 50.0, 30.0], &[slot]);
    let mouth = ([20.0, 20.0, 0.0], [40.0, 40.0, 10.0]);
    let behind = ([10.0, 10.0, 10.0], [50.0, 50.0, 25.0]);
    let with_mouth = || cut_box([60.0, 60.0, 40.0], &[mouth, behind]);
    let pocket = || example("blind-pocket");
    let ring = || example("grooved-ring");
    let filled = json!({"silicone_filled": true});
    let rows: Vec<(&str, Brep, Value, &str, &[&str])> = vec![
        // All of it ran: nothing is open.
        ("plain block", block(), json!({}), READY, &[]),
        ("plain ring", ring(), json!({}), READY, &[]),
        (
            "air is found",
            pocket(),
            json!({"pull": "+z", "off_board": true}),
            COSTLY,
            &[],
        ),
        // Stretch round the outside: not measured, then measured and compared with nothing.
        (
            "stretch, no flat face",
            example("flanged-pipe"),
            json!({"pull": "+x", "off_board": true}),
            OPEN,
            &[FLAT, HELD],
        ),
        (
            "stretch, no elongation",
            ring(),
            json!({"silicone": ""}),
            OPEN,
            &[UNKNOWN],
        ),
        ("stretch, filler", ring(), filled, OPEN, &[FRESH]),
        // Grip: a hole, a pocket or a hollow holds the silicone.
        (
            "grip, pocket",
            pocket(),
            json!({"pull": "+x"}),
            OPEN,
            &[HELD],
        ),
        (
            "grip, side hole",
            example("housing-side-hole"),
            json!({"pull": "-z", "off_board": true}),
            OPEN,
            &[HELD],
        ),
        // Held off the board, silicone also comes from below (silicone_open_board.rs has more).
        (
            "grip, narrow mouth below",
            with_mouth(),
            json!({"off_board": true, "vacuum": 5, "vacuum_time": 5, "vacuum_in_box": true}),
            OPEN,
            &[HELD],
        ),
        (
            "grip, closed mouth",
            with_mouth(),
            json!({}),
            OPEN,
            &[BOARD],
        ),
        // Trapped air: a shape that is not formed, and a pocket that is not measured.
        (
            "air, board",
            pocket(),
            json!({"pull": "+z"}),
            OPEN,
            &[BOARD],
        ),
        ("air, closed space", with_void(), json!({}), OPEN, &[CLOSED]),
        (
            "air, second body",
            two_bodies(),
            json!({"fill_up": "same"}),
            OPEN,
            &[UNFILLED],
        ),
        (
            "air, small pocket",
            with_slot(),
            json!({"off_board": true}),
            OPEN,
            &[SMALL],
        ),
        (
            "air, small pocket on the board",
            with_slot(),
            json!({}),
            OPEN,
            &[SMALL],
        ),
        // Wall and material: estimates, which are lines and keep no answer back
        // (docs/decisions/961-silicone-process.md, points 2, 5 and 12).
        (
            "wall and material, no viscosity",
            block(),
            json!({"material": "resin-own"}),
            READY,
            &[],
        ),
        (
            "material, filled mix",
            block(),
            json!({"material": "filled-own"}),
            READY,
            &[],
        ),
        // What this process has no check for.
        (
            "texture",
            block(),
            json!({"texture_depth": 0.05}),
            OPEN,
            &[TEXTURE],
        ),
    ];
    let mut bad: Vec<String> = Vec::new();
    for (name, part, values, answer, why) in rows {
        let c = checked(part, &values, None).unwrap_or_else(|e| panic!("{name}: {e}"));
        bad.extend(wrong(name, &c, answer, why));
    }
    let c = checked(block(), &json!({}), Some("no piece lies on the part")).expect("a check");
    bad.extend(wrong("built mold", &c, OPEN, &[BUILT]));
    // Read as one surface: its own sentence says that the stretch is not measured, and none speaks
    // of a flat face or of faces that hold, because the faces were not read.
    let mut c = checked(as_one(pocket()), &json!({"pull": "+x"}), None).expect("a check");
    whole::tell(&mut c);
    bad.extend(wrong("one surface", &c, OPEN, &[WHOLE]));
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Without a pull, a material that is cast in silicone or a closed mesh nothing can run: the check
/// is refused, and there is no answer at all.
#[test]
fn what_the_whole_check_needs_is_refused_when_it_is_not_there() {
    let mut open = block();
    open.faces.pop();
    for (name, part, values) in [
        ("pull", block(), json!({"pull": "0,0,0"})),
        ("material", block(), json!({"material": "pp"})),
        ("mesh", open, json!({})),
    ] {
        assert!(checked(part, &values, None).is_err(), "{name}");
    }
}
