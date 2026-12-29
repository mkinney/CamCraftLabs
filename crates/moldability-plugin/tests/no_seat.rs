//! What the panel says before the press about a machine whose data gives no nozzle seat, and the
//! names the Make mold dialog shows (CamCraftLabs#1503): the machine list marks the machines
//! without a seat, the tab Make mold names the machine the press would refuse, and the casting
//! processes show the names of processes.json, not their ids.
//! Provenance: our own tests against data/mold/.

use moldability_plugin::options::{self, check_schema, machines};
use moldability_plugin::{make_mold, mold_tab};
use serde_json::json;

fn title<'a>(machines: &'a [(String, String)], id: &str) -> &'a str {
    machines
        .iter()
        .find(|(i, _)| i == id)
        .unwrap_or_else(|| panic!("{id}"))
        .1
        .as_str()
}

#[test]
fn the_machine_list_says_which_machines_have_no_seat() {
    let list = machines().expect("machines");
    // Morgan G-100T has a ball seat in its data (Morgan manual p. 31), so its title is plain.
    assert_eq!(title(&list, "morgan-g100t"), "Morgan-Press G-100T");
    // Galomb B-100 gives no seat in its data: the list says so before the press.
    assert_eq!(
        title(&list, "galomb-b100"),
        "Galomb B-100 (Make mold stays grey: no known nozzle seat)"
    );
    // The three machines whose data gives a seat are plain, and every other says so.
    let seated = ["morgan-g100t", "tormach", "pim-150a"];
    for (id, name) in &list {
        let marked = name.contains("no known nozzle seat");
        assert_eq!(marked, !seated.contains(&id.as_str()), "{id}: {name}");
    }
}

#[test]
fn the_mold_tab_line_names_the_machine_the_press_would_refuse() {
    let s = mold::Settings {
        process: "injection".into(),
        ..Default::default()
    };
    let line = make_mold::no_seat(&s, Some("galomb-b100")).expect("a line");
    assert!(
        line.contains("Galomb B-100 has no known nozzle seat"),
        "{line}"
    );
    assert!(line.contains("Settings"), "{line}");
    // The line names the machine as the dialog shows it, not its id.
    assert!(!line.contains("galomb-b100"), "{line}");
    // A machine whose data gives a seat takes the press, and names nothing.
    assert!(make_mold::no_seat(&s, Some("morgan-g100t")).is_none());
    // A casting process takes no machine, so it names none.
    let cast = mold::Settings {
        process: "gravity-sand".into(),
        ..Default::default()
    };
    assert!(make_mold::no_seat(&cast, Some("galomb-b100")).is_none());
    // No machine chosen, and a machine the data does not know, name nothing here.
    assert!(make_mold::no_seat(&s, None).is_none());
    assert!(make_mold::no_seat(&s, Some("no-such-machine")).is_none());
}

#[test]
fn the_dialog_names_the_casting_processes_as_the_data_shows_them() {
    let schema = check_schema().expect("schema");
    let processes = schema["properties"]["process"]["oneOf"]
        .as_array()
        .expect("process choices");
    let title = |id: &str| {
        processes
            .iter()
            .find(|c| c["const"] == id)
            .unwrap_or_else(|| panic!("{id}"))["title"]
            .as_str()
            .expect("a title")
            .to_string()
    };
    // The casting processes show the names of processes.json, not their ids (#1503).
    assert_eq!(title("gravity-sand"), "Gravity, sand (reference)");
    assert_eq!(
        title("gravity-permanent"),
        "Gravity, permanent metal mold (aluminium, copper alloys)"
    );
    assert_eq!(title("gravity-plaster"), "Gravity, plaster (reference)");
    // No casting process id is a title of the dialog.
    let all = processes
        .iter()
        .map(|c| c["title"].as_str().unwrap_or_default().to_string())
        .collect::<Vec<_>>()
        .join("\n");
    for id in [
        "gravity-sand",
        "gravity-permanent",
        "zamak-gravity",
        "gravity-plaster",
    ] {
        assert!(!all.contains(id), "{id} is a title of the dialog");
    }
}

/// The line stands under "Missing before a mold can be made" in the tab, and what is missing turns
/// **Make mold** grey (CamCraftLabs#1503).
#[test]
fn a_machine_without_a_seat_is_missing_in_the_tab() {
    let s = options::settings(&json!({})).expect("settings");
    let missing = |id| mold_tab::missing(&s, Some(id), None, 1, 0);
    let line = make_mold::no_seat(&s, Some("galomb-b100")).expect("a line");
    let texts: Vec<String> = missing("galomb-b100").into_iter().map(|l| l.text).collect();
    assert_eq!(texts, [line]);
    assert!(missing("morgan-g100t").is_empty());
}

/// What Check part and Make mold say first of a material that the process does not take: the names of
/// the dialog, no id and no field name (CamCraftLabs#1503).
#[test]
fn a_material_that_does_not_go_with_the_process_is_refused_by_the_dialogs_names() {
    let refused = |process: &str, material: &str| {
        let values = json!({"process": process, "material": material});
        options::settings(&values).expect_err("refused")
    };
    let e = refused("injection", "aluminium-a356");
    let start =
        "Aluminium casting alloy (A356 and similar): Injection molding does not take it; it takes ";
    assert!(e.starts_with(start), "{e}");
    assert!(e.contains("Polypropylene (PP)"), "{e}");
    let ids = mold::material::ids(&mold::data::materials().expect("materials"));
    let words: Vec<&str> = e.split([' ', ',', ':', ';', '.']).collect();
    for id in ids.iter().map(String::as_str).chain(["aluminium-a356"]) {
        assert!(!words.contains(&id), "{id}: {e}");
    }
    for (process, material, name) in [
        ("rotational", "pp", "Polypropylene (PP): Rotational molding"),
        ("rubber", "pp", "Polypropylene (PP): Molded rubber"),
        ("gravity-sand", "pp", "Polypropylene (PP): Gravity, sand"),
    ] {
        let e = refused(process, material);
        assert!(e.starts_with(name), "{e}");
        assert!(!e.contains("gravity-sand"), "{e}");
    }
    // A material left out is the process's own default, and one that goes with it is taken.
    assert!(options::settings(&json!({"process": "rotational"})).is_ok());
    assert!(options::settings(&json!({"material": "abs"})).is_ok());
}
