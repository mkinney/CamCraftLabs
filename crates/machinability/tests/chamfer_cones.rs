//! Chamfers of different cones never get together (CamCraftLabs#1651). Two cones that touch along a
//! straight edge, with the same normals there, are two findings; the pieces of one cone are one. The
//! same part with no edge between two cone faces is the measure: there each face is judged alone.
//! Provenance: our own parts; the first is that of the third review of the pull request #1709.

#[path = "chamfer_cones/patch.rs"]
mod patch;

use machinability::access::{self, Access};
use machinability::brep::Brep;
use machinability::chamfers::{self, Chamfers};
use machinability::edgegeo;
use machinability::geom::{Mesh, dot};
use machinability::settings::six_axes;
use machinability::{Settings, rules};
use patch::{Cone, Part, Touch, evenly, part};
use std::collections::BTreeSet;

const DOWN_Z: usize = 0;
const DOWN_X: usize = 3;

fn settings() -> Settings {
    Settings {
        directions: six_axes(),
        ..Settings::default()
    }
}

/// The faces of each finding and of each tool line.
fn marks(found: &Chamfers) -> Vec<Vec<usize>> {
    let hits = found.hits.iter().map(|h| h.faces.clone());
    hits.chain(found.tools.iter().map(|t| t.faces.clone()))
        .collect()
}

/// The part with no edge between two faces: each is judged alone.
fn apart(b: &Brep) -> Brep {
    let mut b = b.clone();
    b.edges = b
        .edges
        .iter()
        .flat_map(|e| {
            (0..e.faces.len()).map(|i| {
                let mut one = e.clone();
                one.faces = vec![e.faces[i]];
                one.normals = e.normals.map(|n| [n[i]; 2]);
                one
            })
        })
        .collect();
    b
}

/// The two quarter cones of the review, of 77 degrees from +Z and of 103 degrees from -X.
fn quarters(order: &[usize]) -> Part {
    let quarter = || vec![0.0, 90.0];
    let x = [1.0, 0.0, 0.0];
    let z = [0.0, 0.0, 1.0];
    let a = Cone::sink([0.0; 3], z, x, 38.5, vec![5.0, 8.0], quarter());
    let b = a.touching(false, Touch::Square, quarter(), 1);
    part(&[a, b], &[(0, 1, false)], order)
}

#[test]
fn two_cones_that_touch_along_an_edge_are_two_findings() {
    let (rules, s) = (rules::rules().expect("the rules"), settings());
    for order in [[0, 1], [1, 0]] {
        let p = quarters(&order);
        let seam = p.brep.edges.iter().find(|e| e.faces.len() == 2);
        let [m, n] = seam.and_then(|e| e.normals).expect("the normals");
        assert!((0..3).all(|k| (m[k] - n[k]).abs() < 1e-12), "{m:?} {n:?}");
        let acc = access::compute(&p.brep, &Mesh::from_brep(&p.brep), &s);
        for (i, k) in [(0, DOWN_Z), (1, DOWN_X)] {
            assert_eq!(acc.face_reach(order[i], k), 1.0, "face {i}");
        }
        for set in [[DOWN_Z, DOWN_X], [DOWN_X, DOWN_Z]] {
            let found = chamfers::check(&rules, &p.brep, &acc, &set, &s);
            assert_eq!(found.hits.len(), 2, "{order:?} {set:?}");
            let mut faces = marks(&found);
            faces.sort();
            assert_eq!(faces, [[0], [1]]);
            assert_eq!(found.faces.len(), 2);
        }
    }
}

/// SplitMix64 (Steele, Lea and Flood, 2014): the same numbers on each machine.
struct Dice(u64);

impl Dice {
    fn roll(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn from(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.roll()
    }
    fn below(&mut self, n: usize) -> usize {
        (self.roll() * n as f64) as usize % n
    }
    fn shuffle(&mut self, n: usize) -> Vec<usize> {
        let mut all: Vec<usize> = (0..n).collect();
        for i in (1..n).rev() {
            all.swap(i, self.below(i + 1));
        }
        all
    }
    /// One to three sectors of `turn` degrees, none much thinner than the others.
    fn sectors(&mut self, turn: f64) -> Vec<f64> {
        let mut all = evenly(0.0, turn, 1 + self.below(3));
        let step = all[1];
        let n = all.len();
        for a in &mut all[1..n - 1] {
            *a += self.from(-0.3, 0.3) * step;
        }
        all
    }
}

/// A group of one to three cones, each after the first touching it along a straight edge.
fn cones(d: &mut Dice) -> (Vec<Cone>, Vec<(usize, usize, bool)>) {
    let dirs = six_axes();
    let k = d.below(6);
    let axis = dirs[k];
    let e = dirs[(k + 2 + d.below(4)) % 6];
    let tip = [0; 3].map(|_| d.from(-50.0, 50.0));
    let half = d.from(20.0, 70.0);
    let low = d.from(3.0, 8.0);
    let wide = d.from(1.0, 8.0) * half.to_radians().sin();
    let more = d.below(3);
    let turn = match more {
        0 => 360.0,
        _ => [90.0, 180.0][d.below(2)],
    };
    let rings = evenly(low, low + wide, 1 + d.below(3));
    let mut all = vec![Cone::sink(tip, axis, e, half, rings, d.sectors(turn))];
    let mut touch = Vec::new();
    for i in 0..more {
        let how = match d.below(3) {
            0 => Touch::Square,
            1 => Touch::Wider(d.from(0.5, 5.0)),
            _ => Touch::Outside(d.from(2.0, 8.0)),
        };
        let turn = d.from(40.0, 90.0);
        let (sectors, rings) = (d.sectors(turn), 1 + d.below(3));
        let last = i == 1;
        let next = all[0].touching(last, how, sectors, rings);
        touch.push((0, all.len(), last));
        all.push(next);
    }
    (all, touch)
}

/// Some faces are hidden from every side.
fn hide(acc: &mut Access, d: &mut Dice, faces: usize) {
    for f in 0..faces {
        if d.below(6) == 0 {
            for i in acc.samples.of_face(f).to_vec() {
                acc.mask[i as usize] = 0;
            }
        }
    }
}

/// How many findings the open faces of the cone `c` are: one when they have a face in each ring from
/// the first to the last of them, else one each.
fn expected(p: &Part, c: usize, open: &BTreeSet<usize>) -> usize {
    let mine = open.iter().filter(|f| p.of[**f].0 == c);
    let rings: BTreeSet<usize> = mine.clone().map(|f| p.of[*f].1).collect();
    match (rings.first(), rings.last()) {
        (Some(a), Some(b)) if b - a + 1 == rings.len() => 1,
        _ => mine.count(),
    }
}

/// 500 random groups of cones: no finding of a face alone is lost but for the one of its cone.
fn prove(seed: u64) {
    let (rules, s) = (rules::rules().expect("the rules"), settings());
    let mut d = Dice(seed);
    let (mut alone, mut joined, mut touching, mut counted) = (0, 0, 0, 0);
    for case in 0..500 {
        let (cones, touch) = cones(&mut d);
        let count = cones.iter().map(Cone::count).sum();
        let p = part(&cones, &touch, &d.shuffle(count));
        let mut acc = access::compute(&p.brep, &Mesh::from_brep(&p.brep), &s);
        if case % 2 == 1 {
            hide(&mut acc, &mut d, count);
        }
        let set = d.shuffle(6);
        let each = marks(&chamfers::check(&rules, &apart(&p.brep), &acc, &set, &s));
        assert!(each.iter().all(|f| f.len() == 1), "case {case}");
        let open: BTreeSet<usize> = each.iter().flatten().copied().collect();
        assert_eq!(open.len(), each.len(), "case {case}");

        let found = marks(&chamfers::check(&rules, &p.brep, &acc, &set, &s));
        // Each face with a finding of its own has one still, and one only.
        let marked: Vec<usize> = found.iter().flatten().copied().collect();
        let all: BTreeSet<usize> = marked.iter().copied().collect();
        assert_eq!(marked.len(), all.len(), "case {case}: {found:?}");
        assert!(open.is_subset(&all), "case {case}: {found:?}");
        // No finding is on two cones.
        for f in &found {
            assert!(f.iter().all(|x| p.of[*x].0 == p.of[f[0]].0), "case {case}");
        }
        assert!(found.len() <= each.len(), "case {case}: {found:?}");
        // Alone, a narrow face can look like a cone about another axis, and be open to another side
        // or to none. Where no face does, the findings are counted from the cones.
        let found_axis = edgegeo::chamfers(&p.brep, &s.directions);
        let true_axis = |c: &edgegeo::Chamfer| {
            let axis = cones[p.of[c.face].0].axis;
            c.axis.is_some_and(|a| dot(a, axis).abs() > 0.9999)
        };
        if found_axis.iter().all(true_axis) {
            let own: usize = (0..cones.len()).map(|c| expected(&p, c, &open)).sum();
            assert_eq!(all, open, "case {case}: {found:?}");
            assert_eq!(found.len(), own, "case {case}: {found:?}");
            counted += 1;
        }
        alone += each.len();
        joined += found.len();
        touching += touch.len();
    }
    println!(
        "{alone} findings of single faces, {joined} of cones, {touching} touching lines, {counted} counted"
    );
    assert!(counted > 400 && touching > 400);
}

// Four parts of one proof over 2,000 groups, so that they run at the same time.
#[test]
fn no_finding_is_lost_in_groups_of_cones_1() {
    prove(1651);
}

#[test]
fn no_finding_is_lost_in_groups_of_cones_2() {
    prove(1652);
}

#[test]
fn no_finding_is_lost_in_groups_of_cones_3() {
    prove(1653);
}

#[test]
fn no_finding_is_lost_in_groups_of_cones_4() {
    prove(1654);
}
