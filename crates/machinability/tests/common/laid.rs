//! A part laid on each of its six sides, and whether a hint how to rotate it is true
//! (CamCraftLabs#1642): the part is really rotated and checked from the top, and the sides that the hint
//! names are checked against every smaller set of sides.
//! Provenance: our own geometry, against the crate's own check.
#![allow(dead_code)]

use machinability::brep::Brep;
use machinability::geom::V;
use machinability::rotate::names;
use machinability::settings::{parse_directions, six_axes};
use machinability::{Analysis, Settings, analyze};
use serde_json::Value;

/// The part with the side `up` rotated to the top.
pub fn upright(b: &Brep, up: V) -> Brep {
    let to = |v: V| match up {
        [1.0, _, _] => [-v[2], v[1], v[0]],
        [-1.0, _, _] => [v[2], v[1], -v[0]],
        [_, 1.0, _] => [v[0], -v[2], v[1]],
        [_, -1.0, _] => [v[0], v[2], -v[1]],
        [_, _, -1.0] => [v[0], -v[1], -v[2]],
        _ => v,
    };
    let mut out = b.clone();
    for f in &mut out.faces {
        f.vertices.iter_mut().for_each(|v| *v = to(*v));
        f.normal = to(f.normal);
        (f.axis, f.origin) = (f.axis.map(to), f.origin.map(to));
    }
    for e in &mut out.edges {
        (e.a, e.b, e.mid) = (to(e.a), to(e.b), to(e.mid));
        e.normals = e.normals.map(|n| n.map(to));
    }
    out
}

pub fn from(b: &Brep, directions: &[V], s: &Settings) -> Analysis {
    let mut own = s.clone();
    own.directions = directions.to_vec();
    analyze("part", b, &own).expect("analyze")
}

/// The faces that a tool does not reach, in whole or in part.
pub fn open(a: &Analysis) -> Vec<usize> {
    let marks = a.marks.iter().filter(|m| m.rule_id == "MACH-UNDERCUT");
    let mut out: Vec<usize> = marks.flat_map(|m| m.faces.iter().copied()).collect();
    out.sort_unstable();
    out.dedup();
    out
}

pub fn stops(a: &Analysis) -> bool {
    a.verdict.contains("impossible")
}

fn made(a: &Analysis) -> bool {
    !stops(a) && open(a).is_empty()
}

/// Every set of the six sides.
fn sets() -> Vec<Vec<V>> {
    let six = six_axes();
    let of = |bits: usize| (0..6).filter(move |k| bits >> k & 1 == 1);
    (1usize..64)
        .map(|bits| of(bits).map(|k| six[k]).collect())
        .collect()
}

/// One setup, or one side and then the one opposite to it.
fn is_one_way(set: &[V]) -> bool {
    match set {
        [_] => true,
        [a, b] => *a == b.map(|x| -x),
        _ => false,
    }
}

/// What is not true in the hint `hint` for the part `b`, whose check from the top is `a`.
pub fn untrue(b: &Brep, a: &Analysis, hint: &Value, s: &Settings) -> Vec<String> {
    let mut out = Vec::new();
    let mut say = |ok: bool, what: String| {
        if !ok {
            out.push(what);
        }
    };
    let ways = sets().into_iter().filter(|w| is_one_way(w));
    let one_way = |fits: &dyn Fn(&Analysis) -> bool| ways.clone().find(|w| fits(&from(b, w, s)));
    if hint.is_null() {
        if stops(a) {
            let way = one_way(&|x| made(x) || !stops(x));
            say(way.is_none(), format!("no hint, but {way:?} helps"));
        }
        return out;
    }
    let text = hint["text"].as_str().unwrap_or_default();
    let faces: Vec<usize> = serde_json::from_value(hint["faces"].clone()).unwrap_or_default();
    let directions = hint["directions"].as_str().unwrap_or_default();
    if !directions.is_empty() {
        let set = parse_directions(directions).expect("directions");
        // Really rotated: that side up, and for two setups then flipped over.
        let laid = upright(b, set[0]);
        let top = &six_axes()[..set.len()];
        let real = from(&laid, top, s);
        let same = |x: &Analysis| hint["verdict"] == x.verdict.as_str() && open(x) == faces;
        say(same(&real), format!("{text} | rotated: {}", real.verdict));
        say(same(&from(b, &set, s)), format!("{text} | from there"));
        say(hint["made"] == made(&real), format!("{text} | made"));
        say(
            real.setups == set.len(),
            format!("{text} | {}", real.setups_text),
        );
        return out;
    }
    let way = one_way(&made);
    say(way.is_none(), format!("{text} | but {way:?} makes it"));
    let six = from(b, &six_axes(), s);
    say(open(&six) == faces, format!("{text} | {:?}", open(&six)));
    let needs = &hint["needs"];
    let titles = |x: &Analysis| -> bool {
        let all = x.groups.iter().filter(|g| (g.severity as u8) <= 1);
        let mut titles = all.map(|g| g.title.as_str());
        titles.clone().count() > 0 && titles.all(|t| text.contains(t))
    };
    if needs.is_null() {
        let why = stops(&six) && titles(&six);
        say(why, format!("{text} | six sides: {}", six.verdict));
        return out;
    }
    let set = parse_directions(needs["directions"].as_str().unwrap_or_default());
    let set = set.expect("directions");
    let there = from(b, &set, s);
    let sides: Vec<String> = set
        .iter()
        .map(|d| machinability::settings::label(*d))
        .collect();
    say(
        text.contains(&sides.join(", ")),
        format!("{text} | {sides:?}"),
    );
    say(open(&there) == faces, format!("{text} | reach"));
    let verdict = needs["verdict"] == there.verdict.as_str();
    say(verdict, format!("{text} | checked: {}", there.verdict));
    say(
        needs["made"] == !stops(&there),
        format!("{text} | {}", there.verdict),
    );
    if stops(&there) {
        say(titles(&there), format!("{text} | the reason"));
    }
    // No smaller set makes it, and when these sides do not, no set does.
    for other in sets() {
        if !stops(&there) && other.len() >= set.len() {
            continue;
        }
        let x = from(b, &other, s);
        let better = !stops(&x) && open(&x) == faces;
        say(!better, format!("{text} | but {}", names(&other)));
    }
    out
}
