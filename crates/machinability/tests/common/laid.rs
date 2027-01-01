//! A part laid on each of its six sides, and whether a hint how to rotate it is true
//! (CamCraftLabs#1642): the part is really rotated and checked from the top, and the sides that the hint
//! names are checked against every smaller set of sides. Whether the part fits the machine is measured
//! here on the rotated part, and what can be made is asked of a check without a machine.
//! Provenance: our own geometry, against the crate's own check.
#![allow(dead_code)]

use machinability::brep::Brep;
use machinability::geom::V;
use machinability::outlook::Kind;
use machinability::rotate::names;
use machinability::settings::{label, parse_directions, six_axes};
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

/// Whether the part with the side `up` rotated to the top is within the `travel`: measured on its corners.
pub fn stands(b: &Brep, up: V, travel: V) -> bool {
    let b = upright(b, up);
    let corners = b.faces.iter().flat_map(|f| &f.vertices);
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for v in corners {
        for k in 0..3 {
            (lo[k], hi[k]) = (lo[k].min(v[k]), hi[k].max(v[k]));
        }
    }
    let [x, y, z] = [0, 1, 2].map(|k| hi[k] - lo[k] - 1e-6);
    let on_table = (x <= travel[0] && y <= travel[1]) || (y <= travel[0] && x <= travel[1]);
    on_table && z <= travel[2]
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

/// A finding says "cannot be made", also when a way out of the ordinary is known for it (CamCraftLabs#1644).
pub fn stops(a: &Analysis) -> bool {
    a.outlook.is_some()
}

/// The ways of the verdict, without the sides, which have other names on the rotated part; else its words.
fn ways(a: &Analysis) -> String {
    match &a.outlook {
        Some(o) => format!("{:?} {:?} {:?}", o.kind, o.ways, o.open),
        None => a.verdict.clone(),
    }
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
    let free = &Settings {
        travel: None,
        ..s.clone()
    };
    let is_fit = |up: &V| s.travel.is_none_or(|t| stands(b, *up, t));
    let (fit, over): (Vec<V>, Vec<V>) = six_axes().into_iter().partition(is_fit);
    let within = |w: &Vec<V>| w.iter().all(|d| fit.contains(d));
    let few = sets().into_iter().filter(|w| is_one_way(w) && within(w));
    let one_way = |good: &dyn Fn(&Analysis) -> bool| few.clone().find(|w| good(&from(b, w, free)));
    // A set of the sides that fit, however many, that makes the part.
    let any_set = || {
        let mut all = sets().into_iter().filter(within);
        all.find(|w| made(&from(b, w, free))).map(|w| names(&w))
    };
    say(
        stops(a) || fit.contains(&six_axes()[0]),
        "from the top it is larger than the machine, and that does not stop it".into(),
    );
    if fit.is_empty() {
        let words = "The part is larger than the machine travel with any side up.";
        say(hint["text"] == words, format!("no side fits, but {hint}"));
        return out;
    }
    if hint.is_null() {
        if stops(a) {
            let way = one_way(&|x| made(x) || !stops(x));
            say(way.is_none(), format!("no hint, but {way:?} helps"));
            let set = any_set();
            say(set.is_none(), format!("no hint, but {set:?} makes it"));
        }
        return out;
    }
    let text = hint["text"].as_str().unwrap_or_default();
    // "Possible" never stands without the sides or the way (CamCraftLabs#1644), and the sides are those of the hint.
    let o = &hint["outlook"];
    let sides = [&hint["sides"], &hint["needs"]["sides"]];
    let is_tilted = o["ways"][0] == "tilt";
    let same = sides.contains(&&o["setups"]);
    say(
        o["kind"] != "possible" || is_tilted || same,
        format!("{text} | the verdict has {o}"),
    );
    let faces: Vec<usize> = serde_json::from_value(hint["faces"].clone()).unwrap_or_default();
    let directions = hint["directions"].as_str().unwrap_or_default();
    let named: Vec<String> = serde_json::from_value(hint["no_fit"].clone()).unwrap_or_default();
    let over: Vec<String> = over.iter().map(|d| label(*d)).collect();
    say(named == over, format!("{text} | larger with {over:?}"));
    let words = format!("machine travel with this side up: {}.", over.join(", "));
    say(
        over.is_empty() || text.contains(&words),
        format!("{text} | without {words}"),
    );
    // Whatever a hint leaves open, a corner or a place out of reach: only when no set of sides makes the whole
    // part. A hint that names such a set is held against the smaller ones below.
    let is_whole = hint["needs"]["made"] == true && faces.is_empty();
    if hint["made"] != true && !is_whole {
        let set = any_set();
        say(set.is_none(), format!("{text} | but {set:?} makes it"));
    }
    if !directions.is_empty() {
        let set = parse_directions(directions).expect("directions");
        say(within(&set), format!("{text} | larger than the machine"));
        // Really rotated: that side up, and for two setups then flipped over.
        let laid = upright(b, set[0]);
        let top = &six_axes()[..set.len()];
        let real = from(&laid, top, s);
        let there = from(b, &set, s);
        let same = ways(&real) == ways(&there) && open(&real) == faces;
        say(same, format!("{text} | rotated: {}", real.verdict));
        let same = hint["verdict"] == there.verdict.as_str() && open(&there) == faces;
        say(same, format!("{text} | from there"));
        let is_made = made(&from(&laid, top, free));
        say(hint["made"] == is_made, format!("{text} | made"));
        say(
            real.setups == Some(set.len()),
            format!("{text} | {}", real.setups_text),
        );
        return out;
    }
    let way = one_way(&made);
    say(way.is_none(), format!("{text} | but {way:?} makes it"));
    let six = from(b, &fit, free);
    say(open(&six) == faces, format!("{text} | {:?}", open(&six)));
    let needs = &hint["needs"];
    let titles = |x: &Analysis| -> bool {
        // With a way for each of them, the text has the verdict, which names the ways.
        if x.outlook.as_ref().is_some_and(|o| o.kind == Kind::Possible) {
            return text.contains(&x.verdict);
        }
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
    say(within(&set), format!("{text} | larger than the machine"));
    let verdict = from(b, &set, s).verdict;
    let there = from(b, &set, free);
    let sides: Vec<String> = set.iter().map(|d| label(*d)).collect();
    say(
        text.contains(&sides.join(", ")),
        format!("{text} | {sides:?}"),
    );
    say(open(&there) == faces, format!("{text} | reach"));
    say(
        needs["verdict"] == verdict.as_str(),
        format!("{text} | checked: {verdict}"),
    );
    say(
        needs["made"] == !stops(&there),
        format!("{text} | {}", there.verdict),
    );
    if stops(&there) {
        say(titles(&there), format!("{text} | the reason"));
    }
    // No smaller set makes it, and when these sides do not, no set does.
    for other in sets().into_iter().filter(within) {
        if !stops(&there) && other.len() >= set.len() {
            continue;
        }
        let x = from(b, &other, free);
        let better = !stops(&x) && open(&x) == faces;
        say(!better, format!("{text} | but {}", names(&other)));
    }
    out
}
