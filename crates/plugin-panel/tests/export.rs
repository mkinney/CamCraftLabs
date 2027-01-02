//! A run takes only its own export (CamCraftLabs#1631).

use plugin_panel::export::{TRIES, is_own, own, pause, stamped};
use serde_json::{Value, json};
use std::cell::Cell;

fn file(hash: &str, data: &str) -> Vec<u8> {
    let mark = format!("solidcraft:design-hash={hash}");
    format!("ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('{mark}'),'2;1');\nENDSEC;\nDATA;\n{data}\nENDSEC;\n")
        .into_bytes()
}

fn reply(hash: &str, file: &[u8]) -> Value {
    json!({"path": "/w/a.step", "bytes": file.len(), "stamp": {"design_hash": hash}})
}

#[test]
fn a_file_is_own_by_its_length_and_its_stamp() {
    let mine = file("aaaa", "#1");
    assert!(is_own(&reply("aaaa", &mine), &mine));
    assert!(!is_own(&reply("aaaa", &mine), &file("bbbb", "#1")));
    assert!(!is_own(&reply("aaaa", &mine), &mine[..mine.len() - 1]));
    assert!(!is_own(&reply("aaaa", &mine), b""));
    // The hash as the name of a body in another design's file is no stamp.
    let other = file("bbbb", "aaaa");
    assert!(!is_own(&reply("aaaa", &other), &other));
}

#[test]
fn a_reply_without_a_stamp_proves_nothing() {
    let mine = file("", "#1");
    for bad in [
        json!({"bytes": mine.len()}),
        json!({"bytes": mine.len(), "stamp": null}),
        reply("", &mine),
        json!({"stamp": {"design_hash": "aaaa"}}),
    ] {
        assert!(!is_own(&bad, &mine), "{bad}");
    }
}

#[test]
fn the_export_is_made_again_until_the_file_is_its_own() {
    let mine = file("aaaa", "#1");
    let (writes, waits) = (Cell::new(0), Cell::new(0));
    let got = own::<()>(
        || {
            writes.set(writes.get() + 1);
            Ok(reply("aaaa", &mine))
        },
        || {
            Ok(match writes.get() {
                1 | 2 => file("bbbb", "#2"),
                _ => mine.clone(),
            })
        },
        |steps| waits.set(waits.get() + u64::from(steps > 0)),
    );
    assert_eq!(got.expect("no error").expect("own").1, mine);
    assert_eq!((writes.get(), waits.get()), (3, 2));
}

#[test]
fn another_design_is_never_taken_and_an_error_stands() {
    let mine = file("aaaa", "#1");
    let writes = Cell::new(0);
    let write = || {
        writes.set(writes.get() + 1);
        Ok::<_, String>(reply("aaaa", &mine))
    };
    assert_eq!(own(write, || Ok(file("bbbb", "#2")), |_| ()), Ok(None));
    assert_eq!(writes.get(), TRIES);
    assert_eq!(
        own(write, || Err("no".into()), |_| ()),
        Err("no".to_string())
    );
}

/// Two runs that met wait for other times, so that they do not meet again, and longer ones each time.
#[test]
fn the_waits_of_two_designs_differ_and_grow() {
    let (a, b) = (reply("aaaa", b""), reply("aaab", b""));
    let waits = |r: &Value| (0..TRIES).map(|n| pause(r, n)).collect::<Vec<u64>>();
    let (a, b) = (waits(&a), waits(&b));
    assert!(a.iter().zip(&b).all(|(x, y)| x.abs_diff(*y) > 10_000));
    assert!(a.iter().max() > a.first() && a.iter().all(|x| *x < 320_000_000));
    // All of them together are a small part of SolidCraft's fuel for a run, 100,000,000,000.
    assert!(a.iter().chain(&b).sum::<u64>() < 7_000_000_000);
}

#[test]
fn the_stamp_is_asked_for_beside_the_other_parameters() {
    let params = stamped(json!({"path": "grant:w/a.step", "bodies": ["A"]}));
    let want = json!({"path": "grant:w/a.step", "bodies": ["A"], "stamp": true});
    assert_eq!(params, want);
}
