//! A round boss on a round plate as a B-rep, turned from its outline, for the tests of the boss
//! height (CamCraftLabs#1112). Provenance: our own test geometry.
use machinability::brep::{Brep, Edge, Face};
use machinability::geom::{V, add, cross, dot, scale, sub};
use std::f64::consts::TAU;

pub mod cut;

/// The turns of the mesh; a multiple of 4, so that it has a point at the lowest side of a slope.
const N: usize = 48;

/// What closes the boss at its top.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Top {
    Sharp,
    /// An edge rounded by this radius.
    Round(f64),
    /// A 45 degree chamfer this wide.
    Chamfer(f64),
    /// A half ball of the radius of the boss.
    Dome,
    /// A second plate, this much wider than the boss.
    Flange(f64),
    /// A full round rim round a hole of this radius (the hole of the part).
    Rim(f64),
}

/// A thinner post that stands on the flat top of the boss, `POST` high.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Post {
    /// A round pin of this radius.
    Round(f64),
    /// A drafted pin (a cone), of this radius at its foot.
    Drafted(f64),
    /// A drafted pin whose foot runs out into the top with a fillet of the second radius.
    Filleted(f64, f64),
}

pub const POST: f64 = 8.0;

#[derive(Debug, Clone, Copy)]
pub struct Part {
    pub radius: f64,
    /// From the plate (at the axis) to the top.
    pub height: f64,
    pub top: Top,
    /// The radius of a cylindrical hole down to the plate.
    pub hole: Option<f64>,
    /// The hole is drafted instead (a cone, 0.3 mm narrower at its end) and goes through the plate.
    pub drafted: bool,
    /// The radius of the fillet at the foot of the boss, or 0.
    pub foot: f64,
    pub post: Option<Post>,
    /// How far the plate leans, in degrees, about the Y axis.
    pub lean: f64,
    /// The file gives the cylinder axis pointing down.
    pub reversed: bool,
    /// The file gives the edges in the opposite order.
    pub edges_back: bool,
}

pub const PLAIN: Part = Part {
    radius: 5.0,
    height: 10.0,
    top: Top::Sharp,
    hole: None,
    drafted: false,
    foot: 0.0,
    post: None,
    lean: 0.0,
    reversed: false,
    edges_back: false,
};

/// The plate runs from Z 0 to 2 at the axis, with this radius.
pub const FLOOR: f64 = 2.0;
const PLATE: f64 = 30.0;

type Ring = (f64, f64);

/// The part, and the volume of the solid is left 0: `bosses::find` does not read it.
pub fn part(p: &Part) -> Brep {
    let (r, end) = (p.radius, FLOOR + p.height);
    let inner = p.hole.unwrap_or(0.0);
    let arc = |radius: f64| -> Vec<Ring> {
        (0..=8)
            .map(|i| f64::from(i) * TAU / 32.0)
            .map(|a| {
                (
                    r - radius + radius * a.cos(),
                    end - radius + radius * a.sin(),
                )
            })
            .collect()
    };
    // Each face is a run of rings, from the bottom of the plate outward and up to the top.
    let mut runs: Vec<(&str, Vec<Ring>)> = vec![
        (
            "plane",
            vec![
                (if p.drafted { inner - 0.3 } else { 0.0 }, 0.0),
                (PLATE, 0.0),
            ],
        ),
        ("cylinder", vec![(PLATE, 0.0), (PLATE, FLOOR)]),
        ("plane", vec![(PLATE, FLOOR), (r + p.foot, FLOOR)]),
    ];
    if p.foot > 0.0 {
        let arc = (0..=8).map(|i| f64::from(i) * TAU / 32.0).map(|a| {
            (
                r + p.foot * (1.0 - a.sin()),
                FLOOR + p.foot * (1.0 - a.cos()),
            )
        });
        runs.push(("torus", arc.collect()));
    }
    let mut side = |to: f64| runs.push(("cylinder", vec![(r, FLOOR + p.foot), (r, to)]));
    match p.top {
        Top::Sharp => side(end),
        Top::Round(e) => {
            side(end - e);
            runs.push(("torus", arc(e)));
        }
        Top::Chamfer(c) => {
            side(end - c);
            runs.push(("cone", vec![(r, end - c), (r - c, end)]));
        }
        Top::Dome => {
            side(end - r);
            runs.push(("sphere", arc(r)));
        }
        Top::Rim(h) => {
            let e = (r - h) / 2.0;
            side(end - e);
            let rim = (0..=16).map(|i| f64::from(i) * TAU / 32.0);
            let rim = rim.map(|a| (r - e + e * a.cos(), end - e + e * a.sin()));
            runs.push(("torus", rim.collect()));
        }
        Top::Flange(w) => {
            side(end);
            runs.push(("plane", vec![(r, end), (r + w, end)]));
            runs.push(("cylinder", vec![(r + w, end), (r + w, end + 2.0)]));
        }
    }
    let last = runs[runs.len() - 1].1.last().copied().unwrap_or((r, end));
    let last = match p.post {
        Some(post) => stand(&mut runs, post, last),
        None => last,
    };
    if last.0 > inner + 1e-9 {
        runs.push(("plane", vec![last, (inner, last.1)]));
    }
    if p.drafted {
        runs.push(("cone", vec![(inner, last.1), (inner - 0.3, 0.0)]));
    } else if inner > 0.0 {
        runs.push(("cylinder", vec![(inner, last.1), (inner, FLOOR)]));
        runs.push(("plane", vec![(inner, FLOOR), (0.0, FLOOR)]));
    }
    let slope = p.lean.to_radians().tan();
    let place = |(d, z): Ring, i: usize| -> V {
        let a = TAU * i as f64 / N as f64;
        // Only the plate leans: the cylinder of the boss is cut by it.
        let lift = if z <= FLOOR { slope * d * a.cos() } else { 0.0 };
        [d * a.cos(), d * a.sin(), z + lift]
    };
    let faces: Vec<Face> = runs
        .iter()
        .enumerate()
        .map(|(id, (kind, rings))| face(id, kind, rings, p.reversed, &place))
        .collect();
    let mut edges: Vec<Edge> = runs
        .iter()
        .enumerate()
        .skip(1)
        .map(|(id, (_, rings))| {
            let at = |i| place(rings[0], i);
            Edge {
                faces: vec![id - 1, id],
                line: false,
                a: at(0),
                b: at(0),
                mid: at(N / 4),
                normals: None,
            }
        })
        .collect();
    if p.edges_back {
        edges.reverse();
    }
    Brep {
        volume: 0.0,
        faces,
        edges,
    }
}

/// Puts the post on the top of the boss, which ends at `edge`; gives the outside of the post's top.
fn stand(runs: &mut Vec<(&str, Vec<Ring>)>, post: Post, edge: Ring) -> Ring {
    let end = edge.1 + POST;
    let (foot, fillet) = match post {
        Post::Round(r) | Post::Drafted(r) => (r, 0.0),
        Post::Filleted(r, f) => (r, f),
    };
    // A fillet as wide as the shoulder leaves no flat between it and the boss.
    if edge.0 > foot + fillet + 1e-9 {
        runs.push(("plane", vec![edge, (foot + fillet, edge.1)]));
    }
    if fillet > 0.0 {
        let arc = (0..=8).map(|i| f64::from(i) * TAU / 32.0).map(|a| {
            (
                foot + fillet - fillet * a.sin(),
                edge.1 + fillet - fillet * a.cos(),
            )
        });
        runs.push(("torus", arc.collect()));
    }
    let (kind, top) = match post {
        Post::Round(r) => ("cylinder", r),
        _ => ("cone", foot - 0.3),
    };
    runs.push((kind, vec![(foot, edge.1 + fillet), (top, end)]));
    (top, end)
}

/// The normal of a triangle of `f`, twice as long as its area.
fn twice(f: &Face, t: &[usize; 3]) -> V {
    let [a, b, c] = t.map(|v| f.vertices[v]);
    cross(sub(b, a), sub(c, a))
}

fn area(f: &Face) -> f64 {
    f.triangles
        .iter()
        .map(|t| dot(twice(f, t), twice(f, t)).sqrt() / 2.0)
        .sum()
}

fn face(
    id: usize,
    kind: &str,
    rings: &[Ring],
    reversed: bool,
    place: &impl Fn(Ring, usize) -> V,
) -> Face {
    let mut f = Face {
        id,
        kind: kind.into(),
        area: 0.0,
        normal: [0.0; 3],
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        tolerance: 0.0,
        vertices: rings
            .iter()
            .flat_map(|r| (0..N).map(|i| place(*r, i)))
            .collect(),
        triangles: Vec::new(),
    };
    for k in 0..rings.len() - 1 {
        for i in 0..N {
            let j = (i + 1) % N;
            let [a, b, c, d] = [k * N + i, k * N + j, (k + 1) * N + j, (k + 1) * N + i];
            f.triangles.extend([[a, b, c], [a, c, d]]);
        }
    }
    // A ring of no radius (the middle of a disc) gives triangles of no area.
    let mut triangles = std::mem::take(&mut f.triangles);
    triangles.retain(|t| dot(twice(&f, t), twice(&f, t)) > 1e-18);
    f.triangles = triangles;
    f.area = area(&f);
    match kind {
        "plane" => {
            let n = f
                .triangles
                .iter()
                .fold([0.0; 3], |s, t| add(s, twice(&f, t)));
            f.normal = scale(n, 1.0 / dot(n, n).sqrt());
            // Far from the boss, as in a CAD file that starts a plane in a corner.
            f.origin = f.vertices.first().copied();
        }
        "cylinder" => {
            f.axis = Some([0.0, 0.0, if reversed { -1.0 } else { 1.0 }]);
            f.origin = Some([0.0, 0.0, rings[0].1]);
            f.radius = Some(rings[0].0);
            f.concave = Some(rings[0].1 > rings[1].1);
        }
        _ => {}
    }
    f
}

/// The part with the flat of a D-shaft on the top of its boss: one side face, `POST` high, 1.5 mm
/// from the axis. The top must be the last face of the part (a solid boss with no post).
pub fn with_flat(p: &Part) -> Brep {
    let mut b = part(p);
    let (id, z) = (b.faces.len(), FLOOR + p.height);
    let at = |y: f64, z: f64| [1.5, y, z];
    b.faces.push(Face {
        id,
        kind: "plane".into(),
        area: 4.0 * POST,
        normal: [1.0, 0.0, 0.0],
        origin: Some(at(0.0, z)),
        axis: None,
        radius: None,
        concave: None,
        tolerance: 0.0,
        vertices: vec![
            at(-2.0, z),
            at(2.0, z),
            at(2.0, z + POST),
            at(-2.0, z + POST),
        ],
        triangles: vec![[0, 1, 2], [0, 2, 3]],
    });
    b.edges.push(Edge {
        faces: vec![id - 1, id],
        line: true,
        a: at(-2.0, z),
        b: at(2.0, z),
        mid: at(0.0, z),
        normals: None,
    });
    b
}

/// The part with a wall beside the boss: its inside face, `gap` mm from the boss, from the plate
/// to `rise` above it.
pub fn beside_wall(p: &Part, gap: f64, rise: f64) -> Brep {
    wall(part(p), p, gap, rise)
}

pub fn wall(mut b: Brep, p: &Part, gap: f64, rise: f64) -> Brep {
    let x = p.radius + gap;
    let low = FLOOR + p.lean.to_radians().tan() * x;
    let id = b.faces.len();
    b.faces.push(Face {
        id,
        kind: "plane".into(),
        area: 40.0 * rise,
        normal: [-1.0, 0.0, 0.0],
        origin: Some([x, -20.0, low]),
        axis: None,
        radius: None,
        concave: None,
        tolerance: 0.0,
        vertices: vec![
            [x, -20.0, low],
            [x, -20.0, low + rise],
            [x, 20.0, low + rise],
            [x, 20.0, low],
        ],
        triangles: vec![[0, 1, 2], [0, 2, 3]],
    });
    b
}

/// The part with a rib that runs into the boss: only the top of the rib, `rise` above the plate. A
/// boss with a fillet all round its foot is found by it.
pub fn with_rib(p: &Part, rise: f64) -> Brep {
    let mut b = part(p);
    let (id, z) = (b.faces.len(), FLOOR + rise);
    let at = |x: f64, y: f64| [p.radius + x, y, z];
    b.faces.push(Face {
        id,
        kind: "plane".into(),
        area: 8.0,
        normal: [0.0, 0.0, 1.0],
        origin: Some(at(8.0, 0.0)),
        axis: None,
        radius: None,
        concave: None,
        tolerance: 0.0,
        vertices: vec![at(0.0, -0.5), at(8.0, -0.5), at(8.0, 0.5), at(0.0, 0.5)],
        triangles: vec![[0, 1, 2], [0, 2, 3]],
    });
    let side = b.faces.iter().position(|f| {
        f.kind == "cylinder" && f.concave == Some(false) && f.radius == Some(p.radius)
    });
    b.edges.push(Edge {
        faces: vec![side.expect("the boss"), id],
        line: false,
        a: at(0.0, -0.5),
        b: at(0.0, 0.5),
        mid: at(0.0, 0.0),
        normals: None,
    });
    b
}
