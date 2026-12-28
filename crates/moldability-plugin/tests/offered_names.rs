//! Each name that a refusal offers is taken when it is typed back (CamCraftLabs#1503): every
//! material of Machinability, and every material, process and machine of Mold, where a user or an
//! agent gives it. It is here because this crate is the one that sees both tools and both plugins;
//! the programs themselves are run in `machinability/tests/material_refusal.rs` and
//! `mold/tests/make_refusal.rs`.
//! Provenance: our own tests against data/machinability/ and data/mold/.

use machinability::material_list;
use machinability::text::{CATALOGS, with_language};
use mold::data::{Table, machines, materials, names_of, processes};
use mold::make::MakeSettings;
use mold::settings::{Settings, goes_with, process_and_material};
use moldability_plugin::{make_mold, options};
use serde_json::json;

/// The refusal ends with the whole list `offered`, so the test types back what a user reads.
fn offers(refusal: &str, offered: &str) {
    assert!(refusal.contains(offered), "{refusal}\nhas not: {offered}");
}

fn name<'a>(table: &'a Table, id: &str) -> &'a str {
    &table.rows[id].name
}

/// Every material of Machinability, on each way in that takes a typed one (`all`), or in the lookup
/// that they share.
fn machinability_materials(all: bool) {
    use machinability_plugin::{intent, options};
    let list = material_list::list().expect("list");
    let names: Vec<&str> = list.iter().map(|e| e.material.name.as_str()).collect();
    let bad = json!({"material": "unobtainium"});
    for refusal in [
        machinability::material::lookup("unobtainium").map(|_| ()),
        machinability::mcp::settings_from(&bad).map(|_| ()),
        options::settings(&bad).map(|_| ()),
        intent::change(&bad).map(|_| ()),
    ] {
        offers(&refusal.expect_err("no such material"), &names.join(", "));
    }
    for e in &list {
        for typed in [&e.material.name, &e.id] {
            let given = json!({"material": typed});
            let (id, _) = machinability::material::lookup(typed).expect(typed);
            assert_eq!(id, e.id, "{typed}");
            if !all {
                continue;
            }
            let mcp = machinability::mcp::settings_from(&given).expect(typed);
            assert_eq!(mcp.material, e.id, "{typed}");
            let rate = options::settings(&given).expect(typed);
            assert_eq!(rate.material, e.id, "{typed}");
            let intent = intent::Intent::from_json(&given).expect(typed);
            assert_eq!(intent.material.as_ref(), Some(&e.id), "{typed}");
        }
    }
}

/// The machines of Edit intent.
fn intent_machines() {
    use machinability_plugin::{intent, text::t};
    let titles = intent::MACHINES.map(|(_, title)| t(title));
    let refusal = intent::change(&json!({"machine": "5axis"})).map(|_| ());
    offers(&refusal.expect_err("no machine"), &titles.join("; "));
    for (id, title) in intent::MACHINES {
        let read = intent::Intent::from_json(&json!({"machine": t(title)})).expect(title);
        assert_eq!(read.machine.as_deref(), Some(id), "{title}");
    }
}

/// Every process of Mold that a part check runs, with every material that a refusal offers for it:
/// on each way in (`all`), or in the reading that they share.
fn mold_materials(all: bool) {
    let (procs, mats) = (processes().expect("table"), materials().expect("table"));
    let plastics = mold::material::ids(&mats);
    let mut checked = vec![
        "injection",
        mold::rotational::PROCESS,
        mold::rubber::PROCESS,
    ];
    checked.extend(mold::cast::CASTING);
    for process in checked {
        let title = name(&procs, process);
        let takes = match process {
            "injection" => &plastics,
            _ => &procs.rows[process].materials,
        };
        let other = mats.rows.keys().find(|id| !takes.contains(id));
        let refusal = goes_with(process, other.expect("a material"), title);
        offers(
            &refusal.expect_err("does not go"),
            &names_of(&mats, takes.as_slice()),
        );
        for id in takes {
            for (process_typed, typed) in [(title, name(&mats, id)), (process, id)] {
                goes_with(process_typed, typed, title).expect(typed);
                let want = (process.to_string(), id.clone());
                let read = process_and_material(Some(process_typed), Some(typed));
                assert_eq!(read.as_ref(), Ok(&want), "{process_typed}, {typed}");
                if !all {
                    continue;
                }
                let given = json!({"process": process_typed, "material": typed});
                for s in [
                    mold::mcp::settings_from(&given).expect(typed),
                    options::settings(&given).expect(typed),
                ] {
                    assert_eq!((s.process, s.material), want, "{process_typed}, {typed}");
                }
            }
        }
    }
}

fn make_settings(process: &str, material: &str, machine: &str) -> MakeSettings {
    let check = Settings {
        process: "injection".into(),
        material: material.into(),
        ..Settings::default()
    };
    let mut s = make_mold::settings(&check, Some(machine), None, "clean").expect("settings");
    s.process = process.into();
    s
}

/// The materials, machines and processes that the refusals of `mold make` offer.
fn mold_make() {
    let path = format!(
        "{}/../../data/mold/parts/clean.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let brep = machinability::reader::load(&path).expect("part");
    let (procs, mats, machs) = (
        processes().expect("table"),
        materials().expect("table"),
        machines().expect("table"),
    );
    // A mold is made, or refused, the same by the names as by the ids.
    let made = |s: &MakeSettings| {
        let made = if mold::silicone::is_silicone(&mold::settings::process_id(&s.process).unwrap())
        {
            mold::silicone::make("clean", &brep, s).map(|m| serde_json::to_value(&m.plan))
        } else {
            mold::make::make("clean", &brep, s).map(|m| serde_json::to_value(&m.plan))
        };
        made.map(|plan| plan.expect("plan"))
    };
    let pp = |machine: &str| make_settings("injection", "pp", machine);

    let ids: Vec<&String> = machs.rows.keys().collect();
    let refusal = made(&pp("lathe")).expect_err("no machine");
    offers(&refusal, &names_of(&machs, &ids));
    std::thread::scope(|threads| {
        for id in ids {
            let (pp, made, machs, brep) = (&pp, &made, &machs, &brep);
            threads.spawn(move || {
                let by_name = made(&pp(name(machs, id)));
                assert_eq!(by_name, made(&pp(id)), "{id}");
                if mold::make_feed::has_seat(&machs.rows[id]) {
                    assert_eq!(by_name.expect(id)["machine"], json!(id));
                }
                let s = Settings::default();
                let press = |m| mold::press::check("clean", brep, &s, m).map(|(_, p)| p.machine);
                assert_eq!(press(name(machs, id)).as_ref(), Ok(id));
                assert_eq!(
                    make_mold::no_seat(&s, Some(name(machs, id))),
                    make_mold::no_seat(&s, Some(id)),
                );
            });
        }
    });
    let list = mold::make_feed::seated(&machs);
    let refusal = made(&pp("galomb-b100")).expect_err("no seat");
    offers(&refusal, &list.join(", "));

    // The processes that make a mold which is cast, with each material that they take.
    for process in ["epoxy-tooling", "pewter-silicone", "resin-silicone"] {
        let (machine, other) = match process {
            "epoxy-tooling" => ("morgan-g100t", "pom"),
            _ => ("", "smooth-cast-300"),
        };
        let takes = &procs.rows[process].materials;
        if process != "resin-silicone" {
            let refusal = made(&make_settings(process, other, machine));
            offers(&refusal.expect_err("does not go"), &names_of(&mats, takes));
        }
        for id in takes {
            let by_name = made(&make_settings(
                name(&procs, process),
                name(&mats, id),
                machine,
            ));
            assert_eq!(by_name, made(&make_settings(process, id, machine)), "{id}");
        }
    }

    // The gravity molds: a reference row offers the processes that a mold is cut for.
    let cast = |process: &str, metal: &str| {
        let mut s = make_settings(process, metal, "");
        s.check.process = process.into();
        made(&s)
    };
    let refusal = cast("gravity-sand", "bronze").expect_err("a reference row");
    offers(&refusal, &names_of(&procs, &mold::cast::MAKE));
    for process in mold::cast::MAKE {
        for id in &procs.rows[process].materials {
            let by_name = cast(name(&procs, process), name(&mats, id));
            assert_eq!(by_name, cast(process, id), "{process}, {id}");
        }
    }
}

#[test]
fn every_name_that_a_refusal_offers_is_taken_when_it_is_typed_back() {
    // The names are in the language of the refusal, so a list is walked in each language.
    let others = CATALOGS.others.iter().map(|(tag, _)| *tag);
    std::thread::scope(|threads| {
        for tag in std::iter::once("en").chain(others) {
            threads.spawn(move || {
                with_language(tag, || {
                    let all = tag == "en";
                    machinability_materials(all);
                    intent_machines();
                    mold_materials(all);
                })
            });
        }
        threads.spawn(mold_make);
    });
}

/// No name of a table is the id or the name of another row: it would mean that row, or none.
#[test]
fn a_name_means_one_row_in_each_language() {
    let others = CATALOGS.others.iter().map(|(tag, _)| *tag);
    for tag in std::iter::once("en").chain(others) {
        with_language(tag, || {
            for table in [processes(), materials(), machines()] {
                let table = table.expect("table");
                for (id, row) in &table.rows {
                    for typed in [id, &row.name] {
                        let found = mold::data::find_id(&table, typed);
                        assert_eq!(found.as_ref(), Some(id), "{tag}: {typed}");
                    }
                }
            }
        });
    }
}
