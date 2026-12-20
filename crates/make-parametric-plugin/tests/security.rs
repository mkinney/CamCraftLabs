//! The security findings of the review of the plugin (CamCraftLabs#751): a scan that never ends
//! (#797), a scan whose cost and record grow without a cap (#798), and kept panel state used for a
//! design it was not made for (#799). Each test failed before its fix.

mod common;

use make_parametric_plugin::group::{Group, unique};
use make_parametric_plugin::names::{self, MAX_NAME};
use make_parametric_plugin::plan::{Refusal, chosen};
use make_parametric_plugin::state;
use serde_json::{Value, json};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// `f()`, or a failed test when it has not returned within `secs` (a search that never ends
/// must fail the test, not hang it).
fn within<T: Send + 'static>(secs: u64, f: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(f());
    });
    rx.recv_timeout(Duration::from_secs(secs))
        .unwrap_or_else(|_| panic!("did not return within {secs} s"))
}

const LONG: &str = "PlateSketchWithAVeryLongNameThatTheUserTypedForDocumentationPurposes";

/// One sketch named `sketch` with `n` driving `distance_x` dimensions `d0`, `d1`, … of
/// `value(k)` mm: the replies of `document.inspect`, `sketch.inspect` and `parameters.list`.
fn sketch_design(
    sketch: &str,
    n: usize,
    value: impl Fn(usize) -> f64,
) -> (Value, Vec<Value>, Value) {
    let doc = json!({"name": "probe", "units": "mm",
        "timeline": [{"id": 1, "name": sketch, "type": "Sketch"}]});
    let constraints: Vec<Value> = (0..n)
        .map(|k| {
            json!({"id": format!("k{k}"), "name": "LinearDimension", "type": "distance_x",
                        "param": format!("d{k}"), "expression": format!("{}", value(k))})
        })
        .collect();
    let details = vec![json!({"id": 1, "name": sketch, "constraints": constraints})];
    let rows: Vec<Value> = (0..n)
        .map(|k| {
            json!({"name": format!("d{k}"), "expression": format!("{}", value(k)),
                        "unit": "mm", "value": value(k), "display_value": value(k), "error": null,
                        "source": "sketch"})
        })
        .collect();
    (doc, details, json!({"count": n, "parameters": rows}))
}

fn scan(d: &(Value, Vec<Value>, Value)) -> Result<Vec<Group>, String> {
    make_parametric_plugin::scan_checked(&d.0, &d.1, &d.2, Some("doc-a"))
}

#[test]
fn unique_ends_when_a_long_stem_and_its_999_numbered_names_are_taken() {
    let base = "a".repeat(MAX_NAME - 4);
    let mut taken = vec![base.clone()];
    taken.extend((2..1000).map(|k| format!("{base}_{k}")));
    let check = taken.clone();
    let name = within(10, move || unique(&base, &taken));
    assert!(names::is_valid(&name), "{name}");
    assert!(!check.contains(&name), "{name} is taken");
}

#[test]
fn a_long_named_sketch_with_1000_different_dimensions_scans_with_1000_unique_names() {
    // #797: one sketch with a long name and 1000 different dimensions never returned.
    let d = sketch_design(LONG, 1000, |k| 1.0 + k as f64);
    let checked = d.clone();
    let groups = within(20, move || {
        let (doc, details, list) = d;
        make_parametric_plugin::scan_replies(&doc, &details, &list)
    });
    // The entries' scan returns too, with the same groups: the panel's record keeps one signature
    // and only what the user changed (CamCraftLabs#742), so 1000 long names fit in it.
    let entries = within(20, move || scan(&checked)).expect("the entries' scan");
    assert_eq!(entries, groups);
    assert_eq!(groups.len(), 1000);
    let mut names: Vec<&str> = groups.iter().map(|g| g.name.as_str()).collect();
    assert!(
        names.iter().all(|n| names::is_valid(n)),
        "every name is valid"
    );
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 1000, "every name is unique");
}

#[test]
fn grouping_2000_different_dimensions_of_one_kind_takes_no_more_than_a_second() {
    // #798: about cubic before (2000 took 2.2 s in a release build); this runs in a debug build.
    let d = sketch_design(LONG, 2000, |k| 1.0 + k as f64 / 8.0);
    let t = Instant::now();
    let groups = within(60, move || {
        let (doc, details, list) = d;
        make_parametric_plugin::scan_replies(&doc, &details, &list)
    });
    assert_eq!(groups.len(), 2000);
    assert!(t.elapsed() < Duration::from_secs(1), "{:?}", t.elapsed());
}

#[test]
fn a_scan_of_more_inputs_than_the_cap_is_refused_before_it_groups_them() {
    // #798: no cap on the inputs. Equal values make one small group, so only the cap refuses it.
    let n = make_parametric_plugin::MAX_INPUTS;
    assert!(scan(&sketch_design("Plate", n, |_| 5.0)).is_ok());
    let refused = scan(&sketch_design("Plate", n + 1, |_| 5.0)).expect_err("over the cap");
    assert!(refused.contains(&n.to_string()), "{refused}");
}

#[test]
fn a_scan_whose_record_would_not_fit_in_user_storage_is_refused_before_anything_is_kept() {
    // #798: about 800 groups made a record over SolidCraft's 64 KiB and failed at the keep, after
    // an Apply's writes. Now the scan itself refuses, and every entry scans before it writes.
    let small = scan(&sketch_design("Plate", 300, |k| 1.0 + k as f64)).expect("300 groups");
    assert!(state::fits(&small, Some("doc-a")));
    // `fits` measures the record that is kept: one signature and the groups the user changed
    // (CamCraftLabs#742). A fresh scan of 1500 long names fits; the same groups each renamed by
    // the user do not, and the entries refuse to keep them (component.rs `keep`).
    let big = sketch_design(LONG, 1500, |k| 1.0 + k as f64);
    let (doc, details, list) = &big;
    let groups = make_parametric_plugin::scan_replies(doc, details, list);
    assert!(state::fits(&groups, Some("doc-a")));
    assert_eq!(scan(&big), Ok(groups.clone()));
    let mut renamed = groups;
    for g in &mut renamed {
        g.name = format!("{}_x", &g.name[..g.name.len().min(names::MAX_NAME - 2)]);
    }
    assert!(!state::fits(&renamed, Some("doc-a")));
    assert!(state::save_in(&renamed, Some("doc-a")).to_string().len() > state::MAX_BYTES);
    // The scan's own check: a record that cannot fit (here, its design id alone) is refused.
    let id = "d".repeat(state::MAX_BYTES);
    let (doc, details, list) = sketch_design("Plate", 3, |k| 1.0 + k as f64);
    let refused = make_parametric_plugin::scan_checked(&doc, &details, &list, Some(&id));
    assert!(refused.is_err());
}

#[test]
fn a_name_that_would_change_what_an_expression_means_is_refused() {
    // The review's open point (CamCraftLabs#751): `e` and `E` were taken. SolidCraft reads a name
    // written after a number as a product (`2x+1` is 11 with x = 5), but `2e+1` as an exponent
    // (20, CamCraftLabs#800's headless probe), and `2e1` too, so `e`, `E` and `e1` would not mean
    // one thing.
    for n in [
        "e", "E", "e1", "E10", "e3x", "pi", "PI", "mm", "in", "deg", "sin", "atan2", "mod",
    ] {
        assert!(!names::is_valid(n), "{n} is refused");
    }
    // No built-in meaning in SolidCraft 0.67.0's expressions, and no exponent (the probe): taken.
    for n in [
        "true", "false", "Pi", "inf", "nan", "NaN", "tau", "t", "ex", "e_x", "E_2", "x1",
    ] {
        assert!(names::is_valid(n), "{n} is a name");
    }
}

fn plate() -> Vec<Group> {
    make_parametric_plugin::scan_replies(&common::doc(), &common::details(), &common::list())
}

/// The synthetic plate with input `param` set to `expression`, `value` mm.
fn plate_with(param: &str, expression: &str, value: f64, unit: &str) -> Vec<Group> {
    let mut list = common::list();
    let rows = list["parameters"].as_array_mut().expect("rows");
    let row = rows.iter_mut().find(|r| r["name"] == param).expect("row");
    row["expression"] = json!(expression);
    row["value"] = json!(value);
    row["display_value"] = json!(value);
    row["unit"] = json!(unit);
    make_parametric_plugin::scan_replies(&common::doc(), &common::details(), &list)
}

#[test]
fn a_direct_apply_refuses_the_kept_state_of_a_changed_design_and_never_ticks_again() {
    // #799 (1): the user unticked every row; then one fillet radius changed. A direct Apply took
    // a fresh scan with the default ticks and made the parameters the user had unticked.
    let mut gs = plate();
    for g in &mut gs {
        g.ticked = false;
    }
    let kept = state::load_in(&state::save_in(&gs, Some("doc-a")), Some("doc-a")).expect("load");
    let changed = plate_with("d12", "3.5", 3.5, "mm");
    assert_eq!(
        state::for_direct(changed.clone(), Some(&kept)),
        Err(Refusal::Stale)
    );
    // Nothing kept: a direct Apply uses a fresh scan.
    assert_eq!(state::for_direct(changed.clone(), None), Ok(changed));
    // The same design: the kept ticks hold, so nothing is chosen.
    let same = state::for_direct(plate(), Some(&kept)).expect("same design");
    assert_eq!(chosen(&json!({}), &same), Ok(vec![]));
}

#[test]
fn a_record_kept_for_one_design_is_not_used_for_another() {
    // #799 (2): a copy of the part has the same names and expressions.
    let record = state::save_in(&plate(), Some("doc-a"));
    assert_eq!(state::load_in(&record, Some("doc-b")), None);
    assert_eq!(state::load_in(&record, None), None);
    assert!(state::load_in(&record, Some("doc-a")).is_some());
    // Two designs without an id are not known to be one design.
    let unnamed = state::save_in(&plate(), None);
    assert_eq!(state::load_in(&unnamed, None), None);
    assert_eq!(state::load_in(&unnamed, Some("doc-a")), None);
}

#[test]
fn the_signature_changes_with_the_unit_and_the_value() {
    // #799 (3): the same expression text in another unit kept the old ticks and names.
    let before = plate();
    let kept =
        state::load_in(&state::save_in(&before, Some("doc-a")), Some("doc-a")).expect("load");
    // The pocket depth (d30, its own group) was "4" mm and is now "4" in.
    let inch = plate_with("d30", "4", 101.6, "in");
    let pocket = |gs: &[Group]| {
        gs.iter()
            .find(|g| g.members.iter().any(|m| m.param == "d30"))
            .cloned()
            .expect("pocket")
    };
    assert_eq!(pocket(&before).expression, pocket(&inch).expression);
    assert_ne!(state::sig(&pocket(&before)), state::sig(&pocket(&inch)));
    assert_eq!(state::merge(inch, &kept), None);
}
