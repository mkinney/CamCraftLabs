//! What the check of a drill's way is not sure of is "not judged" (CamCraftLabs#1617): metal over a
//! hole never goes without a word, and a hole with nothing over it is never an undercut, whatever
//! the kind of the face beside its circle.
//! Provenance: our own parts; the right answer comes from their numbers.

#[allow(dead_code)]
mod stepgen;

use findings::Severity;
use machinability::{Settings, analyze};
use machinability_web::step;
use std::collections::BTreeMap;
use stepgen::dice::Dice;
use stepgen::leaning::Leaning;
use stepgen::lids::{Lid, Shape};
use stepgen::mouths::{Mouth, Top};
use stepgen::sloped::Along;

/// The mesh of the reader, and one 5 um from the true circle at most.
const MESHES: [Option<f64>; 2] = [None, Some(5e-3)];

struct Case {
    name: String,
    text: String,
    mesh: Option<f64>,
    r: f64,
    /// A drill gets down.
    free: bool,
}

/// What is said about the wall of the hole, which is face 0.
fn said(c: &Case) -> &'static str {
    let b = match c.mesh {
        None => step::read(&c.text),
        Some(within) => step::read_within(&c.text, within),
    };
    let s = Settings {
        tool_min_radius: if c.r < 2.95 { 3.0 } else { 8.0 },
        ..Settings::default()
    };
    let b = b.unwrap_or_else(|e| panic!("{}: {e}", c.name));
    let a = analyze("part", &b, &s).expect("an analysis");
    let of = |rule: &'static str| a.report.findings.iter().filter(move |f| f.rule_id == rule);
    let wall = of("MACH-UNDERCUT").find(|f| f.what.contains("cylinder face 0 "));
    match wall {
        Some(f) if f.severity == Severity::WillFail => "will fail",
        Some(_) => "undercut",
        None if of("MACH-NOT-JUDGED").next().is_some() => "not judged",
        None => "nothing",
    }
}

type Count = BTreeMap<&'static str, usize>;

/// How often each answer comes, and the cases with a wrong one: no word about metal over the hole,
/// or an undercut with nothing over it. "Not judged" is never wrong, but it is counted.
fn judge(cases: impl Iterator<Item = Case>) -> (Count, Vec<String>) {
    let (mut count, mut wrong) = (Count::new(), Vec::new());
    for c in cases {
        let said = said(&c);
        *count.entry(said).or_default() += 1;
        let right = if c.free { "nothing" } else { "will fail" };
        if said != right && said != "not judged" {
            wrong.push(format!("{said}: {}", c.name));
        }
    }
    (count, wrong)
}

/// None of `cases` is wrong, and no more than `open` are not judged.
fn none_wrong(cases: impl Iterator<Item = Case>, open: usize) {
    let (count, wrong) = judge(cases);
    println!("{count:?}");
    assert!(wrong.is_empty(), "{count:?}, wrong: {wrong:#?}");
    let not = count.get("not judged").copied().unwrap_or(0);
    assert!(not <= open, "{count:?}");
}

/// The cases `all` in four threads.
fn none_wrong_of_many(all: std::ops::Range<u64>, case: fn(u64) -> Case) {
    let threads: Vec<_> = (0..4)
        .map(|k| {
            let own = all.clone().skip(k).step_by(4);
            std::thread::spawn(move || judge(own.map(case)))
        })
        .collect();
    let (mut count, mut wrong) = (Count::new(), Vec::new());
    for t in threads {
        let (c, w) = t.join().expect("a count");
        for (k, n) in c {
            *count.entry(k).or_default() += n;
        }
        wrong.extend(w);
    }
    println!("{count:?}, {} wrong", wrong.len());
    assert!(wrong.is_empty(), "{count:?}, wrong: {wrong:#?}");
}

/// A level hole of the radius `r` with `shape` 1 mm over it, on the side of +X.
fn under(r: f64, shape: Shape, near: f64, free: bool, mesh: Option<f64>) -> Case {
    let turn = 0.0;
    under_lid(r, Lid { shape, near, turn }, free, mesh)
}

fn under_lid(r: f64, lid: Lid, free: bool, mesh: Option<f64>) -> Case {
    let hole = Mouth {
        r,
        top: Top::Slope(0.0),
        sink: None,
        along: Along::Angle,
    };
    Case {
        name: format!("r {r:.3}: {lid:?}, {mesh:?}"),
        text: hole.text(&[lid], 1.0),
        mesh,
        r,
        free,
    }
}

fn leaning(r: f64, ring: Leaning, beside: f64, mesh: Option<f64>) -> Case {
    let free = ring.nearest(beside) >= r;
    under(r, Shape::Leaning(ring), beside, free, mesh)
}

/// The rings of the triage of #1624: hole, middle of the tube, its radius, beside, leans.
const LEANING: [(f64, f64, f64, f64, f64); 4] = [
    (8.0, 6.0, 3.0, 1.0, 1.0),
    (8.0, 6.0, 3.0, 1.0, 2.0),
    (4.0, 3.5, 2.0, 0.5, 1.0),
    (4.0, 3.0, 1.5, 0.5, 1.0),
];

fn of_the_triage(parts: usize) -> impl Iterator<Item = Case> {
    LEANING
        .into_iter()
        .flat_map(move |(d, far, tube, off, lean)| {
            let ring = Leaning {
                far,
                tube,
                lean,
                parts,
            };
            MESHES.map(|mesh| leaning(d / 2.0, ring, off, mesh))
        })
}

#[test]
fn a_whole_ring_that_leans_stops_the_drill() {
    none_wrong(of_the_triage(1), 0);
}

/// The same rings in two to six faces round their axis.
#[test]
fn a_leaning_ring_in_pieces_is_seen_too() {
    none_wrong((2..=6).flat_map(of_the_triage), 40);
}

/// A whole ring that reaches in by 7 % of the radius or more, or with `beside` stays out.
fn random_leaning(seed: u64, beside: bool) -> Case {
    let mut d = Dice(seed.wrapping_mul(0x6000_0011));
    loop {
        let r = d.scale(1.0, 15.0) / 2.0;
        let tube = r * d.scale(0.1, 3.0);
        let ring = Leaning {
            far: r * d.from(0.5, 1.6) + tube,
            tube,
            lean: d.scale(0.1, 20.0),
            parts: 1,
        };
        let off = r * d.from(0.0, 0.6);
        let near = ring.nearest(off);
        let fits = if beside {
            near >= 1.01 * r
        } else {
            near <= 0.93 * r
        };
        if fits && ring.far + tube + off < 40.0 {
            return leaning(r, ring, off, MESHES[seed as usize % 2]);
        }
    }
}

fn over(seed: u64) -> Case {
    random_leaning(seed, false)
}

fn beside(seed: u64) -> Case {
    random_leaning(seed, true)
}

/// A hole of the diameter `d` whose mouth is a dish of the radius `ball`, from `deep` under the top,
/// with nothing over it. None when the dish does not come out of the top all round.
fn dish(d: f64, slope: f64, ball: f64, deep: f64, along: Along, mesh: Option<f64>) -> Option<Case> {
    let m = Mouth {
        r: d / 2.0,
        top: Top::Dish(slope, ball, deep),
        sink: None,
        along,
    };
    let wide = m.dish()?;
    Some(Case {
        name: format!("{m:?}, {wide:.4} wide, {mesh:?}"),
        text: m.text(&[], 1.0),
        mesh,
        r: m.r,
        free: true,
    })
}

/// The dishes of the triage of #1624: hole, slope, radius of the ball, depth at the axis. The true
/// edge of the ball says that the drill is free.
#[test]
fn a_narrow_dish_on_a_slope_leaves_the_drill_free() {
    let parts = [
        (5.0, 2.0, 2.75, 0.1073),
        (4.0, 8.0, 2.4, 0.3011),
        (5.0, 5.0, 3.75, 0.2387),
        (10.0, 10.0, 5.5, 0.9816),
        (10.0, 2.0, 5.5, 0.2746),
    ];
    let of = |(d, slope, ball, deep)| {
        MESHES.map(|mesh| dish(d, slope, ball, deep, Along::Angle, mesh).expect("a rim"))
    };
    none_wrong(parts.into_iter().flat_map(of), 0);
}

/// A dish of 0.005 to 0.1 mm where it is narrowest.
fn random_dish(seed: u64) -> Case {
    let mut d = Dice(seed.wrapping_mul(0x7000_0013));
    loop {
        let (size, slope) = (d.from(2.0, 10.0), d.from(0.0, 15.0));
        let r = size / 2.0;
        let (ball, wide) = (r * d.from(1.02, 2.0), d.scale(0.005, 0.1));
        let half = |r: f64| (ball * ball - r * r).sqrt();
        if r + wide >= ball {
            continue;
        }
        let up = half(r) - half(r + wide);
        let deep = up + slope.to_radians().tan() * (r + wide);
        let along = d.pick(&[Along::Length, Along::Angle]);
        if let Some(c) = dish(size, slope, ball, deep, along, MESHES[seed as usize % 2]) {
            return c;
        }
    }
}

/// A ring about the axis that reaches in by 0.2 to 5 % of the radius, often less than the mesh of its
/// tube is off (#1659): whole, or with the side to the axis as a face of its own.
fn throat(seed: u64) -> Case {
    let mut d = Dice(seed.wrapping_mul(0x8000_0017));
    let r = d.scale(1.0, 15.0) / 2.0;
    let near = r - (2e-3 * r.max(1.0)).max(r * d.scale(2e-3, 0.05));
    let tube = r * d.scale(0.1, 6.0);
    let mesh = MESHES[seed as usize % 2];
    let side = [d.from(100.0, 170.0), d.from(190.0, 260.0)];
    let shape = d.pick(&[Shape::Ring(tube), Shape::Strips(tube, side)]);
    under(r, shape, near, false, mesh)
}

/// Throats as in #1659 that reach in by 0.015 to 0.09 mm, between the points of the mesh: radius of
/// the hole, of the tube, where its side to the axis begins and ends in degrees, free in the throat.
#[test]
fn a_rounded_throat_within_the_error_of_the_mesh_is_not_silent() {
    let throats = [
        (4.575, 16.031, [137.187, 222.641], 4.485),
        (7.136, 22.460, [123.701, 203.105], 7.094),
        (1.201, 6.792, [105.690, 201.183], 1.176),
        (3.625, 7.193, [160.408, 198.844], 3.610),
    ];
    let of = |(r, tube, side, near)| under(r, Shape::Strips(tube, side), near, false, None);
    none_wrong(throats.into_iter().map(of), 4);
}

/// The plate of #1659: its hole is a narrow cone, D36.41 below and D36.50 above, and its lower rim
/// stays 0.015 mm out of a D15 hole. The mesh of the upper rim runs across the cone into the circle.
#[test]
fn a_narrow_cone_beside_the_drill_is_no_undercut() {
    let all = (0..36).map(|i| {
        let lid = Lid {
            shape: Shape::Flare(18.205, 18.25),
            near: 7.515,
            turn: (10.0 * i as f64).to_radians(),
        };
        under_lid(7.5, lid, true, MESHES[i % 2])
    });
    none_wrong(all, 36);
}

#[test]
fn random_rims_are_judged_right_or_not_at_all() {
    none_wrong((0..40).map(over), 40);
    none_wrong((0..20).map(beside), 20);
    none_wrong((0..40).map(random_dish), 40);
    none_wrong((0..40).map(throat), 40);
}

// The large sets: run them with `--release -- --ignored --nocapture`.

#[test]
#[ignore = "1200 rings take minutes"]
fn twelve_hundred_leaning_rings() {
    none_wrong_of_many(0..1200, over);
}

#[test]
#[ignore = "400 rings take minutes"]
fn many_leaning_rings_beside_the_drill() {
    none_wrong_of_many(0..400, beside);
}

#[test]
#[ignore = "551 dishes take minutes"]
fn many_narrow_dishes() {
    none_wrong_of_many(0..551, random_dish);
}

#[test]
#[ignore = "600 throats take minutes"]
fn many_rounded_throats() {
    none_wrong_of_many(0..600, throat);
}
