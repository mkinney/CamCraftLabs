//! CamCraftLabs#971: which lower edges raise the default parting plane. A drafted wall is not a
//! chamfer, a rounding may be several faces one above the other, and a chamfer may be shallow.
//! Provenance: our own geometry, square parts meshed here from a side profile; the cases are
//! from the reviews of the pull request.

use machinability::brep::{Brep, Edge, Face};
use machinability::geom::{V, cross, len, scale, sub, unit};
use mold::{Check, Settings};

/// One band of a part's side: from the last point of the profile through `points` (half width,
/// height), as one face on each of the four sides.
struct Band {
    kind: &'static str,
    points: Vec<[f64; 2]>,
}

fn band(kind: &'static str, points: &[[f64; 2]]) -> Band {
    Band {
        kind,
        points: points.to_vec(),
    }
}

fn face(brep: &mut Brep, kind: &str, triangles: Vec<[V; 3]>) -> usize {
    let id = brep.faces.len();
    let (mut sum, mut area) = ([0.0; 3], 0.0);
    let mut f = Face {
        id,
        kind: kind.into(),
        area: 0.0,
        normal: [0.0; 3],
        origin: None,
        axis: (kind == "cylinder").then_some([1.0, 0.0, 0.0]),
        radius: None,
        concave: (kind == "cylinder").then_some(false),
        tolerance: 1e-7,
        vertices: vec![],
        triangles: vec![],
    };
    for t in triangles {
        let n = cross(sub(t[1], t[0]), sub(t[2], t[0]));
        area += len(n) / 2.0;
        sum = [sum[0] + n[0], sum[1] + n[1], sum[2] + n[2]];
        let at = f.vertices.len();
        f.vertices.extend(t);
        f.triangles.push([at, at + 1, at + 2]);
    }
    f.area = area;
    f.normal = unit(sum);
    brep.faces.push(f);
    id
}

fn join(brep: &mut Brep, faces: [usize; 2], a: V, b: V) {
    brep.edges.push(Edge {
        faces: faces.to_vec(),
        line: true,
        a,
        b,
        mid: scale([a[0] + b[0], a[1] + b[1], a[2] + b[2]], 0.5),
        normals: None,
    });
}

/// Corner `k` of the square of half width `p[0]` at height `p[1]`, counter-clockwise from above.
fn corner(p: [f64; 2], k: usize) -> V {
    let (x, y) = [(1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)][k % 4];
    [x * p[0], y * p[0], p[1]]
}

/// A solid square part: a flat bottom of half width `start` at height 0, the bands, a flat top.
fn part(start: f64, bands: &[Band]) -> Brep {
    let mut b = Brep {
        volume: 0.0,
        faces: vec![],
        edges: vec![],
    };
    let flat = |p: [f64; 2], up: bool| {
        let c = [0, 1, 2, 3].map(|k| corner(p, k));
        if up {
            vec![[c[0], c[1], c[2]], [c[0], c[2], c[3]]]
        } else {
            vec![[c[0], c[2], c[1]], [c[0], c[3], c[2]]]
        }
    };
    let mut last = [start, 0.0];
    let mut under = [face(&mut b, "plane", flat(last, false)); 4];
    for Band { kind, points } in bands {
        let mut here = [0; 4];
        for (k, id) in here.iter_mut().enumerate() {
            let mut tris = vec![];
            let mut p = last;
            for q in points {
                let (a, c) = (corner(p, k), corner(p, k + 1));
                let (d, e) = (corner(*q, k + 1), corner(*q, k));
                tris.extend([[a, c, d], [a, d, e]]);
                p = *q;
            }
            *id = face(&mut b, kind, tris);
            join(
                &mut b,
                [under[k], *id],
                corner(last, k),
                corner(last, k + 1),
            );
        }
        let end = *points.last().expect("a band has points");
        for k in 0..4 {
            let (a, c) = (corner(last, k + 1), corner(end, k + 1));
            join(&mut b, [here[k], here[(k + 1) % 4]], a, c);
        }
        (last, under) = (end, here);
    }
    let top = face(&mut b, "plane", flat(last, true));
    for (k, id) in under.iter().enumerate() {
        join(&mut b, [*id, top], corner(last, k), corner(last, k + 1));
    }
    b.volume = b
        .faces
        .iter()
        .flat_map(|f| f.triangles.iter().map(move |t| t.map(|i| f.vertices[i])))
        .map(|[p, q, r]| {
            let n = cross(q, r);
            (p[0] * n[0] + p[1] * n[1] + p[2] * n[2]) / 6.0
        })
        .sum();
    assert!(b.volume > 0.0, "the part is inside out");
    b
}

/// Points of a rounding of radius `r` that starts on the bottom at half width `w`, from step
/// `from` (left out) to step `to` of `n`.
fn arc(w: f64, r: f64, from: usize, to: usize, n: usize) -> Vec<[f64; 2]> {
    (from + 1..=to)
        .map(|i| {
            let t = std::f64::consts::FRAC_PI_2 * i as f64 / n as f64;
            [w + r * t.sin(), r * (1.0 - t.cos())]
        })
        .collect()
}

fn check(b: &Brep, parting: Option<f64>) -> Check {
    let s = Settings {
        parting,
        material: "pp".to_string(),
        ..Settings::default()
    };
    mold::check("part", b, &s).expect("check")
}

fn undercuts(c: &Check) -> usize {
    c.report
        .findings
        .iter()
        .filter(|f| ["MOLD-UNDERCUT", "MOLD-STRIP"].contains(&f.rule_id.as_str()))
        .count()
}

/// The plane goes to `to`, the note names `faces` faces, and nothing holds the part there.
fn raised(name: &str, b: &Brep, to: f64, faces: usize) {
    let c = check(b, None);
    let r = c
        .parting_raised
        .as_ref()
        .unwrap_or_else(|| panic!("{name}: the plane was not raised"));
    assert!((r.to - to).abs() < 1e-6, "{name}: raised to {}", r.to);
    assert!((c.parting - to).abs() < 1e-6, "{name}: at {}", c.parting);
    assert_eq!(r.faces.len(), faces, "{name}: {:?}", r.faces);
    assert_eq!(undercuts(&c), 0, "{name}");
}

/// The plane stays at the lowest point, and the undercut there is reported.
fn kept(name: &str, b: &Brep) {
    let c = check(b, None);
    assert!(c.parting_raised.is_none(), "{name}: {:?}", c.parting_raised);
    assert!(c.parting.abs() < 1e-6, "{name}: at {}", c.parting);
    assert!(undercuts(&c) > 0, "{name}: the undercut is hidden");
}

/// Walls that open upward from a sharp bottom edge: the plane goes to their top, where the part is
/// widest (CamCraftLabs#1670), whatever stands on them.
#[test]
fn walls_that_open_upward_raise_the_plane_to_their_top() {
    let frustum = part(5.0, &[band("plane", &[[6.0, 10.0]])]);
    raised("frustum", &frustum, 10.0, 4);
    for deg in [0.2_f64, 1.0, 2.0, 3.0, 10.0] {
        let w = 20.0 + 20.0 * deg.to_radians().tan();
        let side = || band("plane", &[[w, 20.0]]);
        raised(&format!("{deg} deg"), &part(20.0, &[side()]), 20.0, 4);
        let rim = band("plane", &[[w, 25.0]]);
        let b = part(20.0, &[side(), rim]);
        raised(&format!("{deg} deg, a rim"), &b, 20.0, 4);
        let top: Vec<[f64; 2]> = arc(0.0, 2.0, 0, 8, 8)
            .iter()
            .map(|p| [w - p[1], 20.0 + p[0]])
            .collect();
        let top = band("cylinder", &top);
        let b = part(20.0, &[side(), top]);
        raised(&format!("{deg} deg, a round top"), &b, 20.0, 4);
    }
}

/// At the lowest plane, typed, a wall that leans a little against its way out is an undercut whatever
/// its kind of surface: the ray meets it close by, and the hit counts as soon as the face does not run along the pull.
#[test]
fn a_small_lean_against_the_way_out_is_held_on_every_kind_of_face() {
    for kind in ["plane", "cone", "other"] {
        for deg in [0.2_f64, 0.5, 1.0, 1.1, 1.2] {
            let w = 20.0 + 20.0 * deg.to_radians().tan();
            let b = part(20.0, &[band(kind, &[[w, 20.0]])]);
            let c = check(&b, Some(0.0));
            assert!(undercuts(&c) > 0, "{kind}, {deg} deg");
            let drafts = |f: &&findings::Finding| f.rule_id == "MOLD-DRAFT";
            let draft = c.report.findings.iter().filter(drafts).count();
            assert_eq!(
                draft, 0,
                "{kind}, {deg} deg: an undercut is not a draft note"
            );
        }
    }
}

/// A side at 45 degrees all the way to the top of the part leads to no wall: no chamfer, but a wall
/// that leans outward (CamCraftLabs#1670).
#[test]
fn a_leaning_side_up_to_the_top_raises_the_plane() {
    let b = part(10.0, &[band("plane", &[[20.0, 10.0]])]);
    raised("45 deg", &b, 10.0, 4);
}

/// A rounding under walls that open upward: the plane goes to the top of the walls.
#[test]
fn a_rounding_under_walls_that_open_upward_raises_to_their_top() {
    let round = band("cylinder", &arc(18.0, 2.0, 0, 8, 8));
    let wall = band("plane", &[[21.0, 20.0]]);
    raised("rounded", &part(18.0, &[round, wall]), 20.0, 8);
}

/// The same R2 rounding as one, two or three faces one above the other gives the same plane,
/// under a vertical wall and under one that closes upward.
#[test]
fn a_rounding_of_several_faces_raises_as_one() {
    for top in [20.0, 19.0] {
        for cuts in [vec![], vec![4], vec![1], vec![7], vec![3, 6]] {
            let mut bands = vec![];
            let mut from = 0;
            for to in cuts.iter().copied().chain([8]) {
                bands.push(band("cylinder", &arc(18.0, 2.0, from, to, 8)));
                from = to;
            }
            let faces = 4 * bands.len();
            bands.push(band("plane", &[[top, 20.0]]));
            let name = format!("cut at {cuts:?}, top {top}");
            raised(&name, &part(18.0, &bands), 2.0, faces);
        }
    }
}

/// A chamfer counts at any slope that is not flat: 45 degrees, and 2 mm wide by 0.07 mm high.
#[test]
fn a_shallow_chamfer_raises_the_default() {
    for (wide, high) in [(2.0, 2.0), (2.0, 0.3), (2.0, 0.07), (1.0, 2.0)] {
        let chamfer = band("plane", &[[20.0, high]]);
        let wall = band("plane", &[[20.0, 20.0]]);
        let name = format!("chamfer {wide} x {high}");
        raised(&name, &part(20.0 - wide, &[chamfer, wall]), high, 4);
    }
}

/// A flat ledge over a foot with upright sides is reported at the lowest plane. Over a foot that
/// leans outward the plane goes to the ledge, as to the top of any such side (CamCraftLabs#1670).
#[test]
fn a_flat_ledge_over_an_upright_foot_keeps_the_default() {
    let leaning = band("plane", &[[12.0, 2.0]]);
    let foot = band("plane", &[[10.0, 2.0]]);
    let ledge = band("plane", &[[20.0, 2.0]]);
    let wall = band("plane", &[[20.0, 20.0]]);
    kept("ledge", &part(10.0, &[foot, ledge, wall]));
    let (ledge, wall) = (
        band("plane", &[[20.0, 2.0]]),
        band("plane", &[[20.0, 20.0]]),
    );
    raised("foot", &part(10.0, &[leaning, ledge, wall]), 2.0, 8);
}

/// The per cent undercut has two decimals in the report, and the bound of 1000 % holds for the
/// number shown: 999.996 % would read 1000.00 %. A little under the bound it is still a measure.
#[test]
fn a_per_cent_that_rounds_to_the_bound_is_not_shown() {
    let measures = |bottom: f64| -> Vec<String> {
        let c = check(&part(bottom, &[band("plane", &[[5.0, 4.0]])]), Some(0.0));
        let held = c.report.findings.iter();
        held.filter(|f| f.rule_id == "MOLD-UNDERCUT")
            .map(|f| f.why.measured.clone().unwrap_or_default())
            .collect()
    };
    // The frustum of the review of the pull request.
    let at = measures(0.363_576_634_412);
    assert_eq!(at.len(), 1, "{at:?}");
    assert!(
        at.iter().all(|m| m.contains("no sideways move frees it")),
        "{at:?}"
    );
    let under = measures(0.364);
    assert_eq!(under.len(), 1, "{under:?}");
    assert!(under.iter().all(|m| m.contains("% undercut")), "{under:?}");
}
