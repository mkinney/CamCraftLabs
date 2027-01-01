//! More places where the check for a silicone mold could not judge, so that "Ready to make" does not
//! stand (CamCraftLabs#961, beside silicone_open.rs): a filled backing of which only the fresh value
//! is known, a shape that one of the two liquids does not get to, a pocket that is too small to
//! measure, and a texture.
//! Provenance: our own tests on our own parts (data/mold/examples, the mold crate's cut box).

use machinability::brep::Brep;
use moldability_plugin::options::settings;
use moldability_plugin::page::html;
use moldability_plugin::{Checked, check_read, read_step};
use serde_json::{Value, json};

#[path = "../../mold/tests/support/cut_box.rs"]
mod cut_box;
use cut_box::cut_box;

const OPEN: &str = "Not ready: check incomplete";

fn example(part: &str) -> Brep {
    let p = format!(
        "{}/../../data/mold/examples/{part}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    read_step(&std::fs::read_to_string(p).expect("a part")).expect("a brep")
}

fn checked(part: Brep, more: Value) -> Checked {
    let mut values = json!({"process": "resin-silicone", "silicone": "smooth-sil-940"});
    for (key, value) in more.as_object().expect("fields") {
        values[key] = value.clone();
    }
    let s = settings(&values).expect("settings");
    check_read(part, &s, &[], (&["Part".to_string()], &[]), &[], None).expect("check")
}

/// `why` is the one open sentence; the answer and the saved report say it.
fn not_ready(c: &Checked, why: &str) {
    let open = &c.panel.steps.open;
    assert!(open.len() == 1 && open[0].contains(why), "{open:?}");
    assert_eq!(c.panel.steps.top()[0], OPEN);
    let page = html(c);
    assert!(page.contains(OPEN) && !page.contains("Ready to make"));
    assert!(page.contains(why), "no {why:?} in the report");
}

fn ready(c: &Checked) {
    assert_eq!(c.panel.steps.top()[0], "Ready to make");
}

#[test]
fn a_filled_backing_with_only_the_fresh_elongation_is_not_ready() {
    let mut values =
        json!({"backing": "dragon-skin-10-slow", "silicone_filled": true, "elongation": 120});
    not_ready(
        &checked(example("grooved-ring"), values.clone()),
        "only the elongation at break of the fresh silicone is known",
    );
    values["backing_elongation"] = json!(400);
    ready(&checked(example("grooved-ring"), values));
}

#[test]
fn a_closed_space_inside_the_part_is_not_ready() {
    let size = [40.0, 40.0, 30.0];
    let void = ([10.0, 10.0, 10.0], [20.0, 20.0, 20.0]);
    not_ready(
        &checked(cut_box(size, &[void]), json!({})),
        "cm3 of closed space inside",
    );
    ready(&checked(cut_box(size, &[]), json!({})));
}

#[test]
fn a_body_that_the_casting_does_not_get_to_is_not_ready() {
    // A second body that ends below the opening of a mold that is filled the same way up.
    let two = || {
        let mut all = cut_box([20.0, 20.0, 30.0], &[]);
        let count = all.faces.len();
        for mut f in cut_box([10.0, 10.0, 10.0], &[]).faces {
            f.id += count;
            f.vertices.iter_mut().for_each(|p| p[0] += 40.0);
            all.faces.push(f);
        }
        all
    };
    not_ready(
        &checked(two(), json!({"fill_up": "same"})),
        "is not joined to the opening of the mold",
    );
    // Turned over, both bodies are open at the board.
    ready(&checked(two(), json!({})));
}

#[test]
fn a_pocket_too_small_to_measure_is_not_ready() {
    // A slot 0.1 mm wide, open downward, between two columns of the grid.
    let slot = ([20.05, 10.0, 0.0], [20.15, 40.0, 20.0]);
    not_ready(
        &checked(
            cut_box([100.0, 50.0, 30.0], &[slot]),
            json!({"off_board": true}),
        ),
        "too low or too narrow to measure",
    );
}

/// The dialog keeps the texture of another process, and this one has no check for it.
#[test]
fn a_texture_is_not_ready() {
    not_ready(
        &checked(
            cut_box([40.0, 40.0, 30.0], &[]),
            json!({"texture_depth": 0.05}),
        ),
        "The texture is not checked",
    );
}
