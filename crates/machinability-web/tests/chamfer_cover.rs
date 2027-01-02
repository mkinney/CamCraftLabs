//! Tool access to a countersink in two half cones is judged for each half (CamCraftLabs#1651): the
//! finding stays when the tool reaches one of them and marks exactly those that it reaches, in
//! whatever order the file lists them.
//! Provenance: our own part, a D40 block with a D10 hole and a countersink to D16, under a cover.

#[allow(dead_code)]
mod stepgen;

use machinability::brep::{Brep, Face};
use machinability::chamfers::{self, Chamfers};
use machinability::{Settings, access, geom::Mesh, rules};
use machinability_web::step;
use stepgen::halves::turned_in_halves;

/// The block with a countersink of `angle` degrees, and its half cones: that at +Y, that at -Y.
fn block(angle: f64) -> (Brep, [usize; 2]) {
    let deep = 3.0 / (angle / 2.0).to_radians().tan();
    let outline = [
        (20.0, 0.0),
        (20.0, 12.0),
        (8.0, 12.0),
        (5.0, 12.0 - deep),
        (5.0, 0.0),
    ];
    let b = step::read(&turned_in_halves(&outline)).expect("the block");
    let half = |side: f64| {
        let mut all = b.faces.iter().filter(|f| f.kind == "cone");
        let f = all.find(|f| b.centre(f)[1] * side > 0.0);
        f.expect("a half cone").id
    };
    let ids = [half(1.0), half(-1.0)];
    (b, ids)
}

/// The same part with the numbers of the faces `x` and `y` exchanged.
fn swap(b: &mut Brep, [x, y]: [usize; 2]) {
    b.faces.swap(x, y);
    b.faces[x].id = x;
    b.faces[y].id = y;
    for f in b.edges.iter_mut().flat_map(|e| &mut e.faces) {
        *f = match *f {
            f if f == x => y,
            f if f == y => x,
            f => f,
        };
    }
}

/// The underside of a cover 2 mm above the block, from y = `from` to y = 10.
fn cover(b: &mut Brep, from: f64) {
    b.faces.push(Face {
        id: b.faces.len(),
        kind: "plane".into(),
        area: 20.0 * (10.0 - from),
        normal: [0.0, 0.0, -1.0],
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        tolerance: 0.0,
        vertices: vec![
            [-10.0, from, 14.0],
            [10.0, from, 14.0],
            [10.0, 10.0, 14.0],
            [-10.0, 10.0, 14.0],
        ],
        triangles: vec![[0, 2, 1], [0, 3, 2]],
    });
}

/// The chamfers of `b` from the top, after a look at how much of each of `faces` is reached.
fn check(b: &Brep, faces: [usize; 2], reached: [f64; 2]) -> Chamfers {
    let s = Settings::default();
    let acc = access::compute(b, &Mesh::from_brep(b), &s);
    assert_eq!(faces.map(|f| acc.face_reach(f, 0)), reached);
    chamfers::check(&rules::rules().expect("the rules"), b, &acc, &[0], &s)
}

/// One finding on the open half `open` alone, with the length of that half.
fn only(found: &Chamfers, open: usize) {
    assert_eq!(found.hits.len(), 1);
    assert_eq!(found.hits[0].faces, [open]);
    assert_eq!(found.faces, [open]);
    let what = &found.hits[0].finding.what;
    assert!(what.contains("20.4 mm long"), "{what}");
}

#[test]
fn an_exposed_half_keeps_its_odd_chamfer_finding() {
    let (mut b, [covered, open]) = block(77.0);
    assert!(covered < open, "the covered half comes first");
    cover(&mut b, 0.0);
    only(&check(&b, [covered, open], [0.0, 1.0]), open);
}

#[test]
fn the_order_of_the_halves_does_not_change_the_finding() {
    let (mut b, [open, covered]) = block(77.0);
    swap(&mut b, [open, covered]);
    assert!(open < covered, "the open half comes first");
    cover(&mut b, 0.0);
    only(&check(&b, [covered, open], [0.0, 1.0]), open);
}

#[test]
fn two_covered_halves_give_no_finding() {
    let (mut b, halves) = block(77.0);
    cover(&mut b, -10.0);
    let found = check(&b, halves, [0.0, 0.0]);
    assert!(found.hits.is_empty() && found.tools.is_empty());
    assert!(found.faces.is_empty());
}

#[test]
fn two_open_halves_are_one_finding_on_both() {
    let (b, [x, y]) = block(77.0);
    let found = check(&b, [x, y], [1.0, 1.0]);
    assert_eq!(found.hits.len(), 1);
    assert_eq!(found.hits[0].faces, [x.min(y), x.max(y)]);
}

#[test]
fn the_tool_line_of_a_stock_countersink_names_the_open_half_alone() {
    let (mut b, [covered, open]) = block(90.0);
    cover(&mut b, 0.0);
    let found = check(&b, [covered, open], [0.0, 1.0]);
    assert!(found.hits.is_empty());
    assert_eq!(found.tools.len(), 1);
    assert_eq!(found.tools[0].faces, [open]);
}
