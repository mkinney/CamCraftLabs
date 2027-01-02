//! A silicone mold that stands built beside its part (CamCraftLabs#961): which body is what, by
//! the names of a mold builder, and what the panel says of the mold's check.
//! Provenance: our own tests.

use moldability_plugin::built::{built, lines};
use serde_json::json;

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|n| n.to_string()).collect()
}

#[test]
fn a_design_without_silicone_has_no_built_mold() {
    assert_eq!(built(&names(&["Body1"])), None);
    assert_eq!(built(&names(&["Body1", "Lid", "Insert 1"])), None);
}

#[test]
fn the_pieces_are_found_by_their_names_and_the_rest_is_the_part() {
    let all = names(&[
        "Ball",
        "Silicone",
        "Silicone 2",
        "Silicone clip",
        "Insert 1",
        "Mold top",
        "Mold bottom",
        "support shell A",
        "Door 2",
    ]);
    let b = built(&all).expect("a mold");
    assert_eq!(b.silicone, names(&["Silicone", "Silicone 2"]));
    assert_eq!(b.inserts, names(&["Insert 1"]));
    let shell = [
        "Silicone clip",
        "Mold top",
        "Mold bottom",
        "support shell A",
        "Door 2",
    ];
    assert_eq!(b.shell, names(&shell));
    assert_eq!(b.part(), Ok(&"Ball".to_string()));
    let p = b.params("Ball");
    assert_eq!(p["master"], "Ball");
    assert_eq!(p["silicone"], json!(["Silicone", "Silicone 2"]));
    assert!(
        b.line("Ball")
            .contains("Checked as the part: Ball. Silicone: Silicone, Silicone 2.")
    );
}

#[test]
fn a_mold_with_no_part_or_two_is_refused_with_their_names() {
    let none = built(&names(&["Silicone"])).expect("a mold");
    assert!(none.part().expect_err("no part").contains("0 bodies"));
    let two = built(&names(&["Silicone", "Cup", "Stand"])).expect("a mold");
    let why = two.part().expect_err("two");
    assert!(
        why.contains("2 bodies") && why.contains("Cup, Stand"),
        "{why}"
    );
    assert!(
        built(&names(&["Silicone", "Cup"]))
            .expect("a mold")
            .line("Cup")
            .contains("Rigid inserts: none.")
    );
}

#[test]
fn the_lines_say_the_thinnest_silicone_and_each_finding() {
    let clean = json!({"checked": true, "findings": [],
        "silicone": [{"name": "Silicone", "thinnest": {"mm": 4.0}}]});
    let said = lines(&clean);
    assert_eq!(said.len(), 2);
    assert!(said[0].contains("Thinnest silicone of Silicone") && said[0].contains("4 mm"));
    assert_eq!(said[1], "Nothing wrong was found with the built mold.");
    let found = json!({"checked": true, "silicone": [],
        "findings": [{"what": "Shell half does not come off freely", "measured": "0.3 mm in the way",
                      "fix": "Pull the half another way."}]});
    assert_eq!(
        lines(&found),
        [
            "Built mold: Shell half does not come off freely. Measured: 0.3 mm in the way. Pull the half another way."
        ]
    );
    // A piece that does not lie on the part was not measured, and a line says so.
    let apart = json!({"checked": true, "findings": [], "silicone": [
        {"name": "Silicone", "cavity": [3, 4], "thinnest": {"mm": 4.0}},
        {"name": "Silicone spare", "cavity": [], "thinnest": null}]});
    let said = lines(&apart);
    assert_eq!(said.len(), 3);
    assert_eq!(
        said[1],
        "Silicone spare does not lie on the part, so its silicone is not measured."
    );
    let refused = json!({"checked": false, "error": "No body Lid.", "what_to_do": "Name it."});
    assert_eq!(
        lines(&refused),
        ["The built mold was not checked: No body Lid. Name it."]
    );
}

/// A body is a piece of the mold when its name begins with the word, not with its letters
/// (CamCraftLabs#1693): a part named "Moldy gear", "Doorstop" or "Insertion tool" stays the part.
#[test]
fn a_part_whose_name_only_begins_like_a_piece_is_the_part() {
    for part in [
        "Moldy gear",
        "Doorstop",
        "Insertion tool",
        "Lidar mount",
        "Siliconed",
    ] {
        let b = built(&names(&[part, "Silicone", "Mold top"])).expect("a mold");
        assert_eq!(b.rest, names(&[part]), "{part}");
        assert_eq!(b.part().expect("one part"), part);
    }
    // A number, a sign or a plural after the word still names the piece.
    let b = built(&names(&[
        "Ball",
        "Silicone2",
        "Silicone_3",
        "Mold-top",
        "Insert1",
        "Inserts",
    ]))
    .expect("a mold");
    assert_eq!(b.silicone, names(&["Silicone2", "Silicone_3"]));
    assert_eq!(b.inserts, names(&["Insert1", "Inserts"]));
    assert_eq!(b.shell, names(&["Mold-top"]));
    assert_eq!(b.rest, names(&["Ball"]));
}

/// A name that was typed with the next word joined on is still a piece: the capital begins a word.
#[test]
fn a_capital_after_the_word_begins_a_new_word() {
    let b = built(&names(&[
        "Ball",
        "SiliconeA",
        "MoldTop",
        "ShellA",
        "InsertB",
    ]))
    .expect("a mold");
    assert_eq!(b.silicone, names(&["SiliconeA"]));
    assert_eq!(b.inserts, names(&["InsertB"]));
    assert_eq!(b.shell, names(&["MoldTop", "ShellA"]));
    assert_eq!(b.part().expect("one part"), "Ball");
    // A clip of the silicone mold stays rigid when its name is joined.
    let b = built(&names(&["Ball", "Silicone", "SiliconeClip"])).expect("a mold");
    assert_eq!(b.shell, names(&["SiliconeClip"]));
    // Capitals all through are one word.
    let b = built(&names(&["MOLDY GEAR", "Silicone"])).expect("a mold");
    assert_eq!(b.rest, names(&["MOLDY GEAR"]));
}
