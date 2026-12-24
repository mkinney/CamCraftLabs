//! MACH-CBORE (CamCraftLabs#640): counterbores at both ends of a hole, a countersink under the
//! step, a chamfer at the mouth, a spotface over a tapped hole, and rows not yet read from the
//! page. Each part is a bore turned about the z axis, made face by face from its profile.

use findings::Finding;
use machinability::brep::{Brep, Edge, Face};
use machinability::cbore;
use machinability::rules::rules;
use machinability::settings::Settings;
use machinability::tapdrills;
use machinability::tapped::{self, NamedThread};
use std::f64::consts::PI;

fn ring(r: f64, z: f64) -> Vec<[f64; 3]> {
    (0..8)
        .map(|i| {
            let a = f64::from(i) * PI / 4.0;
            [r * a.cos(), r * a.sin(), z]
        })
        .collect()
}

fn face(id: usize, kind: &str, normal: [f64; 3], vertices: Vec<[f64; 3]>) -> Face {
    Face {
        tolerance: 0.0,
        id,
        kind: kind.into(),
        area: 1.0,
        normal,
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        vertices,
        triangles: Vec::new(),
    }
}

/// The bore through a 20 mm plate, from its profile: points (radius, z) from the bottom face up
/// to the top face. Two points with one radius are a hole wall, two with one z a flat step, any
/// other two a cone. Face 0 is the bottom, faces 1.. the segments in order, the last the top.
fn bore(profile: &[(f64, f64)]) -> Brep {
    let outer = 2.0 * profile.iter().map(|p| p.0).fold(0.0, f64::max);
    let mut faces = Vec::new();
    let mut edges = Vec::new();
    let (r0, z0) = profile[0];
    let mut bottom = face(0, "plane", [0.0, 0.0, -1.0], ring(outer, z0));
    bottom.vertices.extend(ring(r0, z0));
    faces.push(bottom);
    for (i, w) in profile.windows(2).enumerate() {
        let ((ra, za), (rb, zb)) = (w[0], w[1]);
        let id = i + 1;
        let mut f = if (ra - rb).abs() < 1e-12 {
            let mut f = face(id, "cylinder", [0.0; 3], ring(ra, za));
            f.area = 2.0 * PI * ra * (zb - za);
            f.origin = Some([0.0, 0.0, za]);
            f.axis = Some([0.0, 0.0, 1.0]);
            f.radius = Some(ra);
            f.concave = Some(true);
            f
        } else if (za - zb).abs() < 1e-12 {
            // the bore widens going up: the step faces up; it narrows: the step faces down
            let nz = if rb > ra { 1.0 } else { -1.0 };
            face(id, "plane", [0.0, 0.0, nz], ring(ra, za))
        } else {
            face(id, "cone", [0.0; 3], ring(ra, za))
        };
        f.vertices.extend(ring(rb, zb));
        faces.push(f);
        edges.push(Edge {
            faces: vec![i, id],
            line: false,
            a: [ra, 0.0, za],
            b: [ra, 0.0, za],
            mid: [-ra, 0.0, za],
            normals: None,
        });
    }
    let n = profile.len();
    let (rt, zt) = profile[n - 1];
    let mut top = face(n, "plane", [0.0, 0.0, 1.0], ring(outer, zt));
    top.vertices.extend(ring(rt, zt));
    faces.push(top);
    edges.push(Edge {
        faces: vec![n - 1, n],
        line: false,
        a: [rt, 0.0, zt],
        b: [rt, 0.0, zt],
        mid: [-rt, 0.0, zt],
        normals: None,
    });
    Brep {
        volume: 1.0,
        faces,
        edges,
    }
}

fn findings_with(b: &Brep, s: &Settings) -> Vec<Finding> {
    let r = rules().unwrap_or_else(|e| panic!("{e}"));
    let t = tapped::find(b, s).unwrap_or_else(|e| panic!("{e}"));
    cbore::check(&r, b, &t)
        .unwrap_or_else(|e| panic!("{e}"))
        .into_iter()
        .map(|h| h.finding)
        .collect()
}

fn findings(b: &Brep) -> Vec<Finding> {
    findings_with(b, &Settings::default())
}

#[test]
fn one_counterbore_is_a_note_as_before() {
    let f = findings(&bore(&[(3.3, 0.0), (3.3, 15.0), (5.0, 15.0), (5.0, 20.0)]));
    assert_eq!(f.len(), 1, "{f:?}");
}

#[test]
fn the_same_counterbore_at_both_ends_gives_a_note_for_each() {
    let p = [
        (5.0, 0.0),
        (5.0, 5.0),
        (3.3, 5.0),
        (3.3, 15.0),
        (5.0, 15.0),
        (5.0, 20.0),
    ];
    let c = cbore::find(&bore(&p));
    assert_eq!(c.len(), 2, "{c:?}");
    assert!(c.iter().all(|c| (c.depth - 5.0).abs() < 1e-9), "{c:?}");
    // each end marks its own wall and step
    let mut marked: Vec<Vec<usize>> = c.iter().map(|c| c.faces.clone()).collect();
    marked.sort();
    assert_eq!(marked, vec![vec![1, 2], vec![5, 4]]);
    assert_eq!(findings(&bore(&p)).len(), 2);
}

#[test]
fn a_shallow_pair_at_both_ends_is_too_shallow_at_each() {
    let r = 14.25 / 2.0;
    let p = [
        (r, 0.0),
        (r, 3.0),
        (4.2, 3.0),
        (4.2, 17.0),
        (r, 17.0),
        (r, 20.0),
    ];
    let f = findings(&bore(&p));
    assert_eq!(f.len(), 2, "{f:?}");
    for x in &f {
        assert_eq!(x.why.measured.as_deref(), Some("3.0 mm deep"));
        assert_eq!(x.why.limit.as_deref(), Some("at least 8.0 mm (M8 head)"));
    }
}

#[test]
fn a_countersink_under_the_step_still_finds_the_counterbore() {
    let p = [
        (3.3, 0.0),
        (3.3, 16.6),
        (3.7, 17.0),
        (5.0, 17.0),
        (5.0, 20.0),
    ];
    let c = cbore::find(&bore(&p));
    assert_eq!(c.len(), 1, "{c:?}");
    assert!((c[0].hole - 6.6).abs() < 1e-9 && (c[0].depth - 3.0).abs() < 1e-9);
    assert_eq!(findings(&bore(&p)).len(), 1);
}

#[test]
fn a_chamfer_at_the_mouth_counts_in_the_depth() {
    let r = 11.25 / 2.0;
    let p = [
        (3.2, 0.0),
        (3.2, 14.0),
        (r, 14.0),
        (r, 19.5),
        (r + 0.5, 20.0),
    ];
    let c = cbore::find(&bore(&p));
    assert_eq!(c.len(), 1, "{c:?}");
    assert!((c[0].depth - 6.0).abs() < 1e-9, "{c:?}");
    assert_eq!(c[0].faces, vec![3, 4, 2]);
    assert!(findings(&bore(&p)).is_empty());
}

#[test]
fn a_wall_split_along_its_axis_is_measured_whole() {
    let r = 11.25 / 2.0;
    // the M6 counterbore from z=14 to z=20, its wall in two faces split at z=17
    let p = [(3.2, 0.0), (3.2, 14.0), (r, 14.0), (r, 17.0), (r, 20.0)];
    let c = cbore::find(&bore(&p));
    assert_eq!(c.len(), 1, "{c:?}");
    assert!((c[0].depth - 6.0).abs() < 1e-9, "{c:?}");
    assert_eq!(c[0].faces, vec![3, 4, 2]);
    assert!(findings(&bore(&p)).is_empty());
    // the same, with a chamfer at the mouth after the split
    let p = [
        (3.2, 0.0),
        (3.2, 14.0),
        (r, 14.0),
        (r, 17.0),
        (r, 19.5),
        (r + 0.5, 20.0),
    ];
    let c = cbore::find(&bore(&p));
    assert_eq!(c.len(), 1, "{c:?}");
    assert!((c[0].depth - 6.0).abs() < 1e-9, "{c:?}");
    assert_eq!(c[0].faces, vec![3, 4, 5, 2]);
    assert!(findings(&bore(&p)).is_empty());
    // split at both ends: each end is still its own counterbore
    let p = [
        (5.0, 0.0),
        (5.0, 2.0),
        (5.0, 5.0),
        (3.3, 5.0),
        (3.3, 15.0),
        (5.0, 15.0),
        (5.0, 18.0),
        (5.0, 20.0),
    ];
    let c = cbore::find(&bore(&p));
    assert_eq!(c.len(), 2, "{c:?}");
    assert!(c.iter().all(|c| (c.depth - 5.0).abs() < 1e-9), "{c:?}");
}

#[test]
fn a_spotface_over_a_tapped_hole_is_no_screw_counterbore() {
    let p = [(3.4, 0.0), (3.4, 19.0), (7.5, 19.0), (7.5, 20.0)];
    // untapped, the D6.8 hole is the M6 normal-fit hole
    let f = findings(&bore(&p));
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].why.text.contains("(M6)"), "{}", f[0].why.text);
    // a confirmed M8 tap drill match
    let m8 = tapdrills::thread_for(6.8).unwrap_or_else(|| panic!("no thread for D6.8"));
    let confirmed = Settings {
        tapped: vec![m8],
        ..Settings::default()
    };
    assert!(findings_with(&bore(&p), &confirmed).is_empty());
    // a hole feature that names the thread
    let named = Settings {
        hole_threads: vec![NamedThread {
            face: 1,
            thread: "M8x1.25".into(),
        }],
        ..Settings::default()
    };
    assert!(findings_with(&bore(&p), &named).is_empty());
}

#[test]
fn a_row_not_yet_read_from_the_page_says_so() {
    // M10: close fit D10.5, counterbore D17.25; a D15 counterbore is a note
    let f = findings(&bore(&[
        (5.25, 0.0),
        (5.25, 10.0),
        (7.5, 10.0),
        (7.5, 20.0),
    ]));
    assert_eq!(f.len(), 1, "{f:?}");
    let text = &f[0].why.text;
    assert!(
        text.contains("The M10 row of counterbores.json is not yet compared with p. 1744"),
        "{text}"
    );
    // M6 was read from the page
    let f = findings(&bore(&[(3.3, 0.0), (3.3, 15.0), (5.0, 15.0), (5.0, 20.0)]));
    assert!(
        !f[0].why.text.contains("not yet compared"),
        "{}",
        f[0].why.text
    );
    let t = cbore::screws().unwrap_or_else(|e| panic!("{e}"));
    let read: Vec<&str> = t
        .screws
        .iter()
        .filter(|w| w.checked)
        .map(|w| w.name.as_str())
        .collect();
    assert_eq!(read, vec!["M6", "M8"]);
}
