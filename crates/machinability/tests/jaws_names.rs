//! The names of the fixture bodies (CamCraftLabs#1085): the same in every language, because three
//! plugins know the bodies by them, and the plugin takes away only what it drew.
//! Provenance: our own tests.

use machinability::jaws::{fixed_jaw, is_drawn, movable_jaw, parts, prefix, v_jaw};
use machinability::text::{CATALOGS, with_language};

#[test]
fn the_names_are_the_same_in_every_language() {
    let names = || [prefix(), fixed_jaw(), movable_jaw(), v_jaw()];
    let english = [
        "Fixture: ",
        "Fixture: fixed jaw",
        "Fixture: movable jaw",
        "Fixture: V jaw",
    ];
    assert_eq!(names(), english);
    for (tag, _) in CATALOGS.others {
        assert_eq!(with_language(tag, names), english, "{tag}");
    }
}

#[test]
fn only_the_drawn_jaws_are_taken_away() {
    for ours in [
        "Fixture: fixed jaw",
        "Fixture: V jaw",
        "Fixture: movable jaw (2)",
        "Fixture: fixed jaw_1",
    ] {
        assert!(is_drawn(ours), "{ours}");
    }
    for theirs in [
        "Body1",
        "Fixture: base plate",
        "Fixture: fixed jaw insert",
        "fixed jaw",
    ] {
        assert!(!is_drawn(theirs), "{theirs}");
    }
}

#[test]
fn the_part_is_every_body_but_the_fixtures() {
    let all = ["Body1", "Fixture: V jaw", "Fixture: base plate", "Lid"].map(String::from);
    assert_eq!(parts(&all), ["Body1", "Lid"]);
}
