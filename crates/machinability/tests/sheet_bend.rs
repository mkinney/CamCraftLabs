//! The bend radius of bent sheet against its material (MACH-SHEET-BEND, CamCraftLabs#642), on an
//! angle built here: two flanges and one 90 degree bend, with any thickness and inside radius.
//! Provenance: our own test geometry; the limits are those of data/machinability/materials.json.

mod common;

use common::{data, transform};
use findings::{Finding, Severity};
use machinability::brep::{Brep, Edge, Face};
use machinability::geom::{V, cross, dot, sub};
use machinability::{Analysis, Settings, analyze, analyze_file, material, material_list, rules};
use machinability::{page, sheet_bend, summary};

type P = [f64; 2];
const STEEL: &str = "steel-sheet";
const AL: &str = "aluminum-1050-h14";

struct Build {
    faces: Vec<Face>,
    len: f64,
}

impl Build {
    /// A face from quads, each turned so that its normal points along `out` of the quad's middle.
    fn face(&mut self, kind: &str, quads: &[[V; 4]], out: impl Fn(V) -> V) -> usize {
        let id = self.faces.len();
        let (mut vertices, mut triangles, mut area) = (Vec::new(), Vec::new(), 0.0);
        for q in quads {
            let n = vertices.len();
            vertices.extend_from_slice(q);
            for t in [[0, 1, 2], [0, 2, 3]] {
                let x = cross(sub(q[t[1]], q[t[0]]), sub(q[t[2]], q[t[0]]));
                area += dot(x, x).sqrt() / 2.0;
                let mid = [
                    (q[0][0] + q[2][0]) / 2.0,
                    (q[0][1] + q[2][1]) / 2.0,
                    (q[0][2] + q[2][2]) / 2.0,
                ];
                let [a, b, c] = t.map(|i| n + i);
                let flip = dot(x, out(mid)) < 0.0;
                triangles.push(if flip { [a, c, b] } else { [a, b, c] });
            }
        }
        self.faces.push(Face {
            tolerance: 0.0,
            id,
            kind: kind.into(),
            area,
            normal: out(quads[0][0]),
            origin: Some(quads[0][0]),
            axis: None,
            radius: None,
            concave: None,
            vertices,
            triangles,
        });
        id
    }

    fn wall(&self, p: P, q: P) -> [V; 4] {
        let l = self.len;
        [
            [p[0], p[1], 0.0],
            [q[0], q[1], 0.0],
            [q[0], q[1], l],
            [p[0], p[1], l],
        ]
    }

    fn plane(&mut self, p: P, q: P, n: V) -> usize {
        let w = self.wall(p, q);
        self.face("plane", &[w], |_| n)
    }

    /// A quarter round about `c` through `pts`, concave (the inside of the bend) or not.
    fn round(&mut self, c: P, r: f64, pts: &[P], concave: bool) -> usize {
        let walls: Vec<[V; 4]> = pts.windows(2).map(|w| self.wall(w[0], w[1])).collect();
        let s = if concave { -1.0 } else { 1.0 };
        let id = self.face("cylinder", &walls, |p| {
            [s * (p[0] - c[0]), s * (p[1] - c[1]), 0.0]
        });
        let f = &mut self.faces[id];
        f.origin = Some([c[0], c[1], 0.0]);
        f.axis = Some([0.0, 0.0, 1.0]);
        f.radius = Some(r);
        f.concave = Some(concave);
        id
    }
}

/// An angle of sheet `t` with the inside radius `r` (0: a sharp inside edge). The outside is a
/// round of `r + t`, or a square corner (only with `r` 0).
fn angle(t: f64, r: f64, square: bool) -> Brep {
    let (ro, leg, len) = (r + t, 25.0 * t + r, 20.0 * t);
    let mut b = Build {
        faces: Vec::new(),
        len,
    };
    let at = |rad: f64| -> Vec<P> {
        (0..=12)
            .map(|i| {
                let a = (270.0 - 7.5 * f64::from(i)).to_radians();
                [ro + rad * a.cos(), ro + rad * a.sin()]
            })
            .collect()
    };
    let corner = |p: P| vec![p; 13];
    let outer = if square { corner([0.0, 0.0]) } else { at(ro) };
    let inner = if r > 0.0 { at(r) } else { corner([t, t]) };
    let o0 = b.plane([leg, 0.0], outer[0], [0.0, -1.0, 0.0]);
    let o1 = b.plane(outer[12], [0.0, leg], [-1.0, 0.0, 0.0]);
    let i0 = b.plane([leg, t], inner[0], [0.0, 1.0, 0.0]);
    let i1 = b.plane(inner[12], [t, leg], [1.0, 0.0, 0.0]);
    b.plane([leg, 0.0], [leg, t], [1.0, 0.0, 0.0]);
    b.plane([0.0, leg], [t, leg], [0.0, 1.0, 0.0]);
    // Each round runs on into the flanges beside it.
    let mut smooth = Vec::new();
    if !square {
        let round = b.round([ro, ro], ro, &outer, false);
        smooth.extend([(outer[0], [o0, round]), (outer[12], [round, o1])]);
    }
    if r > 0.0 {
        let round = b.round([ro, ro], r, &inner, true);
        smooth.extend([(inner[0], [i0, round]), (inner[12], [round, i1])]);
    }
    let side = |pts: &[P], a: P, z: P| -> Vec<P> { [&[a], pts, &[z]].concat() };
    let (so, si) = (
        side(&outer, [leg, 0.0], [0.0, leg]),
        side(&inner, [leg, t], [t, leg]),
    );
    for (z, n) in [(0.0, [0.0, 0.0, -1.0]), (len, [0.0, 0.0, 1.0])] {
        let quads: Vec<[V; 4]> = (0..so.len() - 1)
            .map(|i| [so[i], so[i + 1], si[i + 1], si[i]].map(|p| [p[0], p[1], z]))
            .collect();
        b.face("plane", &quads, |_| n);
    }
    let edge = |p: P, faces: [usize; 2]| Edge {
        faces: faces.to_vec(),
        line: true,
        a: [p[0], p[1], 0.0],
        b: [p[0], p[1], len],
        mid: [p[0], p[1], len / 2.0],
        normals: None,
    };
    let mut edges: Vec<Edge> = smooth.into_iter().map(|(p, f)| edge(p, f)).collect();
    if r == 0.0 {
        edges.push(edge([t, t], [i0, i1]));
    }
    if square {
        edges.push(edge([0.0, 0.0], [o0, o1]));
    }
    let bend = std::f64::consts::FRAC_PI_4 * (ro * ro - r * r);
    let flat = 2.0 * (leg - ro) * t;
    Brep {
        volume: (flat + if square { t * t } else { bend }) * len,
        faces: b.faces,
        edges,
    }
}

fn with(material: &str) -> Settings {
    Settings {
        material: material.into(),
        ..Settings::default()
    }
}

fn rate(b: &Brep, material: &str) -> Analysis {
    analyze("angle", b, &with(material)).expect("analyze")
}

fn of<'a>(a: &'a Analysis, rule: &str) -> Vec<&'a Finding> {
    let all = a.report.findings.iter();
    all.filter(|f| f.rule_id == rule).collect()
}

/// The severity and the limit of the one bend finding, or none.
fn bend(t: f64, r: f64, material: &str) -> Option<(Severity, String)> {
    let a = rate(&angle(t, r, false), material);
    assert_eq!(of(&a, "MACH-SHEET-PART").len(), 1, "t {t} R {r}");
    let found = of(&a, "MACH-SHEET-BEND");
    assert!(found.len() <= 1, "{found:?}");
    let f = found.first()?;
    f.validate().expect("complete finding");
    Some((f.severity, f.why.limit.clone().expect("limit")))
}

#[test]
fn the_examples_of_the_issue() {
    let (sev, limit) = bend(2.0, 1.0, AL).expect("1050-H14, t 2, R 1");
    assert_eq!(sev, Severity::Costly);
    assert_eq!(limit, "2.00 mm or more (1 x 2.00 mm)");
    assert_eq!(bend(2.0, 2.0, AL), None);
    assert_eq!(bend(1.0, 0.5, AL), None);
    let (sev, limit) = bend(1.5, 0.0, STEEL).expect("steel, t 1.5, R 0");
    assert_eq!(sev, Severity::WillFail);
    assert_eq!(limit, "1.50 mm or more (1 x 1.50 mm)");
}

#[test]
fn the_factor_follows_the_thickness_and_a_step_belongs_to_the_thinner_row() {
    for (t, k) in [(1.5, 0.5), (1.6, 1.0), (3.0, 1.0), (3.2, 1.5), (6.0, 1.5)] {
        assert_eq!(bend(t, k * t, AL), None, "t {t}: R at the limit");
        let (sev, _) = bend(t, k * t - 0.1, AL).unwrap_or_else(|| panic!("t {t}: under"));
        assert_eq!(sev, Severity::Costly, "t {t}");
    }
}

#[test]
fn the_text_names_the_grain_the_source_and_the_assumed_temper() {
    let a = rate(&angle(1.5, 1.0, false), STEEL);
    let f = of(&a, "MACH-SHEET-BEND")[0];
    for want in [
        "across the rolling grain",
        "along the grain the limit is 3.00 mm (2 x)",
        "Bralla p. 3.62",
        "half-hard is our own default",
    ] {
        assert!(f.why.text.contains(want), "{want}: {}", f.why.text);
    }
    assert_eq!(f.why.measured.as_deref(), Some("inside radius 1.00 mm"));
    assert!(f.what.contains("1.50 mm sheet"), "{}", f.what);
    let a = rate(&angle(2.0, 1.0, false), AL);
    let text = &of(&a, "MACH-SHEET-BEND")[0].why.text;
    assert!(text.contains("the table gives no number for it"), "{text}");
    assert!(text.contains("Bowman p. 205 of the PDF"), "{text}");
}

#[test]
fn a_material_or_thickness_without_a_value_gets_the_note_and_no_finding() {
    let a = rate(&angle(2.0, 0.0, false), "aluminum-6061");
    assert!(of(&a, "MACH-SHEET-BEND").is_empty());
    let text = &of(&a, "MACH-SHEET-PART")[0].why.text;
    assert!(
        text.ends_with("not checked: Aluminium 6061-T6 is not in the table of least bend radii."),
        "{text}"
    );
    let a = rate(&angle(14.0, 1.0, false), AL);
    assert!(of(&a, "MACH-SHEET-BEND").is_empty());
    let text = &of(&a, "MACH-SHEET-PART")[0].why.text;
    assert!(text.contains("no value for Aluminium 1050-H14"), "{text}");
    let a = rate(&angle(2.0, 2.0, false), AL);
    let text = &of(&a, "MACH-SHEET-PART")[0].why.text;
    assert!(!text.contains("not checked"), "{text}");
}

#[test]
fn a_bend_with_no_inside_radius_is_found_in_any_position() {
    let b = angle(1.5, 0.0, false);
    let (s, c) = 0.5f64.sin_cos();
    let turned = transform(
        &b,
        |p| [c * p[0] - s * p[1] + 7.0, s * p[0] + c * p[1] - 3.0, p[2]],
        false,
    );
    for b in [&b, &turned] {
        let a = rate(b, STEEL);
        let f = of(&a, "MACH-SHEET-BEND");
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].severity, Severity::WillFail);
        assert!(f[0].what.contains("no inside radius"), "{}", f[0].what);
        // the mark: the two inner flats
        let m = a.marks.iter().find(|m| m.rule_id == "MACH-SHEET-BEND");
        assert_eq!(m.expect("mark").faces, [2, 3]);
        assert!(of(&a, "MACH-SHEET-PART")[0].what.contains("with 1 bend"));
    }
}

/// An angle with a sharp inside edge and a square outside corner may be milled or extruded: it is
/// no sheet part by itself, and its corner counts only beside another bend.
#[test]
fn a_square_corner_alone_makes_no_sheet_part() {
    let b = angle(2.0, 0.0, true);
    let a = rate(&b, STEEL);
    assert!(of(&a, "MACH-SHEET-PART").is_empty());
    assert!(of(&a, "MACH-SHEET-BEND").is_empty());
    let found = sheet_bend::sharp(&b, 2.0);
    assert_eq!(found.len(), 1);
    assert!(!found[0].round);
    // the sheet is 2 mm, so behind a 3 mm sheet there is no other side
    assert!(sheet_bend::sharp(&b, 3.0).is_empty());
}

#[test]
fn the_bracket_with_its_r1_5_bends_passes_in_both_sheet_materials() {
    for m in [STEEL, AL] {
        let a = analyze_file(&data("parts/sheet_bracket.brep.json"), &with(m)).expect("analyze");
        assert_eq!(of(&a, "MACH-SHEET-PART").len(), 1, "{m}");
        assert!(of(&a, "MACH-SHEET-BEND").is_empty(), "{m}");
        // the hole check of CamCraftLabs#641 runs beside the bend check
        assert_eq!(of(&a, "MACH-SHEET-HOLE").len(), 1, "{m}");
    }
}

#[test]
fn the_check_is_listed_only_for_a_material_with_a_limit_and_the_page_shows_it() {
    let r = rules::rules().expect("rules");
    let title = "sheet bend tighter than the material takes".to_string();
    assert!(summary::checks(&r, &with(STEEL)).contains(&title));
    assert!(!summary::checks(&r, &with("steel-1018")).contains(&title));
    let b = angle(1.5, 0.0, false);
    let html = page::html(&b, &rate(&b, STEEL));
    assert!(html.contains("Sheet bend tighter than the material takes"));
}

#[test]
fn the_table_check_refuses_a_bad_bend_table() {
    let r = rules::rules().expect("rules");
    let problems = |edit: &dyn Fn(&mut material::Material)| {
        let mut t = material::table().expect("table");
        edit(t.materials.get_mut(AL).expect("1050"));
        material_list::check(&t, &r)
    };
    assert_eq!(problems(&|_| ()), Vec::<String>::new());
    for (want, p) in [
        ("not rising", problems(&|m| m.bend_k.swap(0, 1))),
        ("not rising", problems(&|m| m.bend_k[0].up_to = None)),
        ("bad factors", problems(&|m| m.bend_k[0].across = -1.0)),
        ("bad factors", problems(&|m| m.bend_k[0].along = Some(0.1))),
        ("without bend_source", problems(&|m| m.bend_source = None)),
        (
            "is not a source",
            problems(&|m| m.bend_source = Some("Somebody p. 3".into())),
        ),
    ] {
        assert!(p.iter().any(|x| x.contains(want)), "{want}: {p:?}");
    }
}
