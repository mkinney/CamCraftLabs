//! The work zeros of the setup sheet against the project's (PRJ-DOC-04,
//! CamCraftLabs#93): a zero that is missing from the sheet, or replaced by
//! another one, is as wrong as one at another place. Our own tests; the row
//! layout is the one CamCraft's setup-sheet export writes.

use camcraft_audit::sheet::audit;
use serde_json::{Value, json};

const G54: &str = "  WCS (G54)  X 0.000  Y 0.000  Z 10.000   (entity G54)\n";

fn wcs(name: &str, z: f64) -> Value {
    json!({ "name": name, "kind": "wcs", "translation": [0.0, 0.0, z] })
}

fn setup(name: &str, wcs: &str) -> Value {
    json!({ "name": name, "kind": "setup", "setup": { "stock": "Stock", "wcs": wcs } })
}

/// One page of a sheet, with the given rows in its WCS section.
fn page(title: &str, rows: &str) -> String {
    format!(
        "SETUP SHEET - {title}\nPAGE 1 OF 1 (single-page sheet)\n\nSTOCK\n  \
         box      X 40.000  Y 40.000  Z 10.000\n\nWCS\n{rows}\nOPERATIONS (program order)\n\nEND OF SHEET\n"
    )
}

/// What the stale-sheet findings say of a project with one stock and the
/// given entities.
fn stale(mut entities: Vec<Value>, sheet: &str) -> Vec<String> {
    entities.push(json!({ "name": "Stock", "kind": "stock", "translation": [0.0, 0.0, 0.0],
        "rotation": [0.0, 0.0, 0.0, 1.0], "stock": { "box": { "dx": 40.0, "dy": 40.0, "dz": 10.0 } } }));
    let doc = json!({ "version": 98, "entities": entities }).to_string();
    audit(&doc, "p.camproj", None, Some((sheet, "p.txt")))
        .unwrap()
        .into_iter()
        .filter(|f| f.rule_id == "PRJ-DOC-04")
        .map(|f| f.why.measured.unwrap_or_default())
        .collect()
}

#[test]
fn a_missing_or_replaced_work_zero_is_reported() {
    let sheet = |rows: &str| stale(vec![wcs("G54", 10.0)], &page("Implicit", rows));
    assert!(sheet(G54).is_empty(), "the matching sheet");
    let low = G54.replace("Z 10.000", "Z 0.000");
    let renamed = low.replace("entity G54", "entity OldZero");
    for (rows, says) in [
        (low.as_str(), "Z 10.000 in the project, 0.000 on the sheet"),
        (renamed.as_str(), "`G54` is not on the sheet"),
        ("", "`G54` is not on the sheet"),
        (
            "  WCS (G54)  (not placed - at the origin)\n",
            "`G54` is not on the sheet",
        ),
    ] {
        let found = sheet(rows);
        assert_eq!(found.len(), 1, "{rows}");
        assert!(found[0].contains(says), "{rows}: {}", found[0]);
    }
    // The project no longer has the zero that the sheet shows.
    let found = stale(Vec::new(), &page("Implicit", G54));
    assert_eq!(found.len(), 1);
    assert!(found[0].contains("is not in the project"), "{}", found[0]);
}

#[test]
fn a_work_zero_that_no_setup_uses_is_not_missed() {
    // CamCraft prints the one offset that the setup runs in.
    let row = G54.replace("entity G54", "entity S1/WCS");
    for named in ["S1/WCS", ""] {
        let d = vec![setup("S1", named), wcs("S1/WCS", 10.0), wcs("Spare", 3.0)];
        assert!(stale(d, &page("S1", &row)).is_empty(), "`{named}`");
    }
    // A setup whose offset is not placed, as CamCraft prints it.
    let none = "  WCS (G54)  (not placed - at the origin)\n";
    assert!(stale(vec![setup("S1", "")], &page("S1", none)).is_empty());
}

#[test]
fn each_setup_has_its_own_zero_on_its_own_page() {
    let d = || {
        vec![
            setup("S1", "A"),
            setup("S2", "B"),
            wcs("A", 10.0),
            wcs("B", 2.0),
        ]
    };
    let a = G54.replace("entity G54", "entity A");
    let b = G54
        .replace("entity G54", "entity B")
        .replace("Z 10.000", "Z 2.000");
    let both = |one: &str, two: &str| page("S1", one) + "\u{0c}" + &page("S2", two);
    assert!(stale(d(), &both(&a, &b)).is_empty());
    // The two zeros changed places since the sheet was printed.
    let swapped = stale(d(), &both(&b, &a));
    assert_eq!(swapped.len(), 1);
    for page in ["S1", "S2"] {
        let says = format!("is not on the sheet's page of setup `{page}`");
        assert!(swapped[0].contains(&says), "{}", swapped[0]);
    }
    // A shared zero that is wrong on the second page only.
    let shared = vec![setup("S1", "A"), setup("S2", "A"), wcs("A", 10.0)];
    let low = a.replace("Z 10.000", "Z 0.000");
    assert!(stale(shared.clone(), &both(&a, &a)).is_empty());
    assert_eq!(stale(shared, &both(&a, &low)).len(), 1);
}
