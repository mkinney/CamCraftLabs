//! The nozzle seat of a machine comes only from its maker's data and is never guessed
//! (CamCraftLabs#1503): `seat_of` reads the machine's own sizes, `seated` names the machines that
//! have a seat, and the refusals of `mold make` name the machine as the dialog shows it, with no
//! file name, field name or id in them.
//! Provenance: our own tests against data/mold/machines/.

mod make_common;

use make_common::{part, settings};
use mold::data::{Row, Table, machines};
use mold::make::make;
use mold::make_feed::{Seat, SeatLack, has_seat, seat_of, seated, sprue};
use mold::rules::rules;
use serde_json::json;

const IN: f64 = 25.4;

/// The machine row of `id` from data/mold/machines/.
fn machine<'a>(table: &'a Table, id: &str) -> &'a Row {
    table.rows.get(id).unwrap_or_else(|| panic!("{id}"))
}

#[test]
fn a_machine_gets_a_seat_only_from_its_makers_data() {
    let table = machines().expect("machines");
    // Morgan G-100T: a ball seat of the 1/2 in nozzle radius, 3/32 in deep (Morgan manual p. 31).
    let m = machine(&table, "morgan-g100t");
    assert_eq!(
        seat_of(m),
        Ok(Seat::Ball {
            radius: 0.5 * IN,
            depth: 3.0 / 32.0 * IN
        })
    );
    // Tormach: a 90 deg countersink 0.300 in deep (Tormach manual p. 23).
    let t = machine(&table, "tormach");
    assert_eq!(
        seat_of(t),
        Ok(Seat::Countersink {
            half_angle_deg: 45.0,
            depth: 0.3 * IN
        })
    );
    // PIM-Shooter: the nozzle tip enters the sprue hole, so the data says `seat_none` (PIM p. 6).
    let p = machine(&table, "pim-150a");
    assert_eq!(seat_of(p), Ok(Seat::None));
    assert!(has_seat(m) && has_seat(t) && has_seat(p));
    // Galomb B-100 gives an orifice but no seat of any kind; nothing is guessed from it.
    let g = machine(&table, "galomb-b100");
    assert_eq!(seat_of(g), Err(SeatLack::None));
    assert!(!has_seat(g));
    // A `sprue_seat` without the angle of it is no countersink (Buster Beagle MK1).
    let b = machine(&table, "buster-beagle-mk1");
    assert_eq!(seat_of(b), Err(SeatLack::None));
    assert!(!has_seat(b));
    // A machine with no seat data at all (LNS 300A).
    let l = machine(&table, "lns-300a");
    assert_eq!(seat_of(l), Err(SeatLack::None));
    assert!(!has_seat(l));
}

#[test]
fn a_nozzle_radius_without_a_seat_depth_says_which_size_is_missing() {
    // A machine of the data gives the radius of its nozzle but not the depth of its seat; the
    // record says so instead of guessing a depth.
    let row: Row = serde_json::from_value(json!({
        "name": "Test machine",
        "kind": "machine",
        "values": {
            "sprue": {"max": 0.25, "unit": "in", "text": "1/4 in", "checked": true},
            "nozzle_radius": {"max": 0.5, "unit": "in", "text": "1/2 in", "checked": true}
        }
    }))
    .expect("row");
    assert_eq!(seat_of(&row), Err(SeatLack::NoDepth));
    assert!(!has_seat(&row));
    let e = sprue(&rules().expect("rules"), &row, &[]).expect_err("no seat depth");
    assert!(
        e.contains("Test machine gives the radius of its nozzle but not the depth of its seat"),
        "{e}"
    );
    assert!(
        !e.contains("seat_depth") && !e.contains("machines.json"),
        "{e}"
    );
}

#[test]
fn the_seated_names_are_the_machines_whose_data_gives_a_seat() {
    let table = machines().expect("machines");
    let names = seated(&table);
    let mut want = vec![
        "Morgan-Press G-100T",
        "PIM-Shooter 150A (LNS Technologies)",
        "Tormach injection molder (on a PCNC mill)",
    ];
    want.sort();
    let mut names = names;
    names.sort();
    assert_eq!(names, want);
    // Every row of the table with a seat is in the list, and no other.
    for (id, row) in &table.rows {
        assert_eq!(
            has_seat(row),
            seated(&table).contains(&row.name),
            "{id}: the list and the seat disagree"
        );
    }
}

#[test]
fn the_refusal_names_the_machine_and_the_machines_with_a_seat() {
    // Galomb B-100: no seat in its data, so Make mold refuses it by its name and lists the
    // machines whose data gives a seat (CamCraftLabs#1503).
    let s = settings("clean", "galomb-b100", "pp", false);
    let e = make("clean.brep.json", &part("clean"), &s).expect_err("no seat");
    assert!(e.contains("Galomb B-100 has no known nozzle seat"), "{e}");
    assert!(e.contains("Machines with a known seat:"), "{e}");
    for name in [
        "Morgan-Press G-100T",
        "PIM-Shooter 150A (LNS Technologies)",
        "Tormach injection molder (on a PCNC mill)",
    ] {
        assert!(e.contains(name), "{e}");
    }
    // No file name, field name or id is in the refusal.
    for hidden in [
        "galomb-b100",
        "machines.json",
        "nozzle_radius",
        "seat_none",
        "seat_depth",
    ] {
        assert!(!e.contains(hidden), "{e}");
    }
    // A machine with neither a sprue nor a nozzle orifice is refused by its name too.
    let s = settings("clean", "lns-300a", "pp", false);
    let e = make("clean.brep.json", &part("clean"), &s).expect_err("no orifice");
    assert!(
        e.contains("LNS Technologies 300A gives neither a sprue nor a nozzle orifice"),
        "{e}"
    );
    assert!(
        !e.contains("lns-300a") && !e.contains("machines.json"),
        "{e}"
    );
}
