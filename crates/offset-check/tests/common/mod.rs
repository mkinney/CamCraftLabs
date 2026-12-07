//! Helpers of the catalog tests: a small project that is written here.

#![allow(dead_code)]

use std::fs;

use offset_check::cases::CaseFile;
use offset_check::run::{Status, run};

/// A square floor, 10 x 10 mm at Z 5.
pub const FLOOR: &str = "v 0 0 5\nv 10 0 5\nv 10 10 5\nv 0 10 5\nf 1 2 3 4\n";

pub fn feed(a: [f64; 2], b: [f64; 2]) -> String {
    feed_z(a, b, 5.0)
}

/// A feed move at height `z`.
pub fn feed_z(a: [f64; 2], b: [f64; 2], z: f64) -> String {
    format!(
        "{{\"kind\":\"feed\",\"from\":[{},{},{z}],\"to\":[{},{},{z}]}}",
        a[0], a[1], b[0], b[1]
    )
}

pub fn arc(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> String {
    format!(
        "{{\"kind\":\"feed\",\"from\":[{},{},5],\"to\":[{},{},5],\"arc\":{{\"center\":[{},{}],\"ccw\":true}}}}",
        a[0], a[1], b[0], b[1], c[0], c[1]
    )
}

pub fn rapid() -> String {
    "{\"kind\":\"rapid\",\"from\":[0,0,9],\"to\":[0,0,5]}".into()
}

/// A closed rectangle as four feed moves, counterclockwise or clockwise.
pub fn rect(lo: f64, hi: f64, ccw: bool) -> Vec<String> {
    rect_z(lo, hi, ccw, 5.0)
}

/// The same at height `z`.
pub fn rect_z(lo: f64, hi: f64, ccw: bool, z: f64) -> Vec<String> {
    let c = [[lo, lo], [hi, lo], [hi, hi], [lo, hi], [lo, lo]];
    let mut pts: Vec<[f64; 2]> = c.to_vec();
    if !ccw {
        pts.reverse();
    }
    pts.windows(2).map(|w| feed_z(w[0], w[1], z)).collect()
}

/// Runs one catalog case on a project with one 4 mm tool and the given
/// operation parameters (the JSON inside `"params":{...}`) and moves.
pub fn status(tag: &str, obj: Option<&str>, params: &str, moves: &[String], extra: &str) -> Status {
    status_in(tag, obj, "", params, moves, extra)
}

/// The same, with extra entities (for example a sketch, ending in a comma)
/// in front of the tool.
pub fn status_in(
    tag: &str,
    obj: Option<&str>,
    entities: &str,
    params: &str,
    moves: &[String],
    extra: &str,
) -> Status {
    let dir = std::env::temp_dir().join(format!("offset-check-modes-{}-{tag}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    if let Some(o) = obj {
        fs::write(dir.join("m.obj"), o).unwrap();
    }
    fs::write(
        dir.join("p.camproj"),
        format!(
            "{{\"entities\":[{entities}{{\"kind\":\"tool\",\"name\":\"T\",\"tool\":{{\"diameter\":4.0}}}},\
             {{\"kind\":\"operation\",\"name\":\"P\",\"operation\":{{\"tool\":\"T\",\"order\":0,\
             \"params\":{{{params}}},\"cache\":{{\"moves\":[{}]}}}}}}]}}",
            moves.join(",")
        ),
    )
    .unwrap();
    let text = format!(
        "[tolerance]\nhausdorff=0.01\nsag=0.002\ndensity=0.02\n\
         [[catalog]]\nname=\"c\"\ncamproj=\"p.camproj\"\nop=\"P\"\n{extra}"
    );
    let rows = run(&CaseFile::parse(&text).unwrap(), Some(&dir));
    fs::remove_dir_all(&dir).unwrap();
    rows.into_iter().next().unwrap().status
}

pub const POCKET: &str = "\"pocket\":{\"stock_to_leave\":0.0,\"stepover\":2.0}";
pub const FLOOR_CASE: &str = "boundary=\"obj_floor\"\nobj=\"m.obj\"\nfloor_z=5.0\n";
