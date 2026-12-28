//! The lines before the first check name the settings the user chose (CamCraftLabs#1515), from the
//! table of names that build.rs makes. Provenance: our own tests.

use machinability::text::with_language;
use moldability_plugin::choices::{material_name, materials, process_title, row_name};
use moldability_plugin::steps::first;
use moldability_plugin::text::{LANGUAGES, t};
use serde_json::{Value, json};

fn text(values: Option<Value>) -> String {
    let (_, lines) = first(values.as_ref());
    let lines: Vec<String> = lines.into_iter().map(|(_, t)| t).collect();
    lines.join(" | ")
}

/// Settings on aluminium and gravity casting must not say Plastic: PP.
#[test]
fn the_first_panel_names_the_chosen_settings() {
    let plain = text(None);
    assert!(plain.contains("Plastic: PP"), "{plain}");
    assert!(
        plain.contains("Way of making: injection molding"),
        "{plain}"
    );
    assert!(plain.contains("The mold opens: upwards (+Z)"), "{plain}");
    let casting =
        json!({"material": "aluminium-a356", "process": "gravity-permanent", "pull": "-z"});
    let given = text(Some(casting));
    assert!(!given.contains("Plastic: PP"), "{given}");
    assert!(!given.contains("injection molding"), "{given}");
    let name = material_name("aluminium-a356").expect("its name");
    assert!(given.contains(&name), "{given}");
    let process = process_title("gravity-permanent").expect("its title");
    assert!(given.contains(&process), "{given}");
    assert!(!given.contains("gravity-permanent"), "{given}");
    assert!(given.contains("-Z (down)"), "{given}");
}

/// A free direction, typed or resolved from a pick, is named and not taken for upwards; so is one
/// that a script saved without `pull`, which the check takes too (options.rs `pull`).
#[test]
fn the_first_panel_names_a_free_direction() {
    for values in [
        json!({"pull": "xyz", "pull_xyz": "1,0,0"}),
        json!({"pull_xyz": " 1,0,0 "}),
    ] {
        let given = text(Some(values));
        assert!(given.contains("The mold opens: 1,0,0 |"), "{given}");
        assert!(!given.contains("+Z"), "{given}");
    }
    let axis = text(Some(json!({"pull": "+x"})));
    assert!(axis.contains("The mold opens: +X |"), "{axis}");
}

/// The line of a saved direction starts as the one of the default does, in every language: the mold keeps
/// its word when a direction is saved (review of CamCraftLabs#1535).
#[test]
fn a_saved_direction_changes_only_the_direction() {
    for tag in LANGUAGES.iter().map(|(tag, _)| *tag).chain(["en"]) {
        with_language(tag, || {
            let given = t("step.start.pull.given");
            let start = given.strip_suffix("{direction}").expect("ends with it");
            let plain = t("step.start.pull");
            assert!(plain.starts_with(start), "{tag}: {plain} / {given}");
        });
    }
}

/// The build-time names are those of the data files, in every language: a check and the panel before
/// it name one material the same.
#[test]
fn the_names_are_those_of_the_mold_crate_in_every_language() {
    let tags = LANGUAGES.iter().map(|(tag, _)| *tag).chain(["en"]);
    for tag in tags {
        with_language(tag, || {
            let all = materials().expect("the materials");
            assert!(all.len() > 10);
            for (id, _) in all {
                let want = material_name(&id).expect("a name");
                let got = row_name("materials", &id);
                assert_eq!(got, Some(want.as_str()), "{tag}: {id}");
            }
            for id in mold::cast::CASTING {
                let want = process_title(id).expect("a title");
                let got = row_name("processes", id);
                assert_eq!(got, Some(want.as_str()), "{tag}: {id}");
            }
        });
    }
    assert_eq!(row_name("materials", "no-such-material"), None);
}

/// The listener draws these lines on a fixed fuel: no list of the choices and no data file is read
/// for them. ci/listener_check.py measures the fuel.
#[test]
fn the_first_panel_reads_no_list_and_no_data_file() {
    let source = include_str!("../src/steps/first.rs");
    for costly in ["materials(", "material_name(", "process_title(", "data::"] {
        assert!(!source.contains(costly), "{costly}");
    }
}
