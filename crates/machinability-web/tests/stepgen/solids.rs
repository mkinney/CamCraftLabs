//! Solids for the tests of faces that cannot be read (CamCraftLabs#1630), with volumes that are
//! textbook geometry: a block with a round-cornered pocket and through holes, a block with a
//! half-ball pocket, half a ball, and a ball on a post. Our own code.

use super::{P, Step, X, Y, Z};

/// A block from the origin with a pocket and round through holes, in mm.
#[derive(Clone, Debug)]
pub struct Block {
    pub size: P,
    /// The sides of the pocket along X and Y, its corner radius and its depth; it is in the middle.
    pub pocket: [f64; 4],
    /// The centre and the radius of each hole.
    pub holes: Vec<[f64; 3]>,
}

/// The block of the review of #1647: 80 x 60 x 25 mm, a pocket of 40 x 40 mm with R4 corners, 15 mm
/// deep, and one hole. Face 6 is the floor of the pocket and face 8 its first corner.
pub fn block() -> Block {
    Block {
        size: [80.0, 60.0, 25.0],
        pocket: [40.0, 40.0, 4.0, 15.0],
        holes: vec![[10.0, 30.0, 3.0]],
    }
}

/// The floor of the pocket of a [`Block`].
pub const FLOOR: usize = 6;

/// One side of an outline: the point where it starts, and the centre of its arc when it is round.
type Side = ([f64; 2], Option<[f64; 2]>);
type Loop = Vec<(usize, bool)>;

fn ring(s: &mut Step, sides: &[Side], r: f64, v: &[(usize, P)], z: f64) -> Vec<usize> {
    let n = sides.len();
    let mut out = Vec::new();
    for (i, side) in sides.iter().enumerate() {
        let (a, b) = (v[i], v[(i + 1) % n]);
        out.push(match side.1 {
            Some(c) => s.arc(a, b, [c[0], c[1], z], Z, X, r),
            None => s.line(a, b),
        });
    }
    out
}

/// The walls of an opening from `low` up to `high`, whose outline goes counter-clockwise seen from
/// above: the faces, and the edges at its foot and at its mouth.
fn opening(s: &mut Step, sides: &[Side], r: f64, low: f64, high: f64) -> [Vec<usize>; 3] {
    let n = sides.len();
    let mut points = |z: f64| -> Vec<(usize, P)> {
        let each = sides.iter().map(|x| s.vertex([x.0[0], x.0[1], z]));
        each.collect()
    };
    let (foot, mouth) = (points(low), points(high));
    let below = ring(s, sides, r, &foot, low);
    let above = ring(s, sides, r, &mouth, high);
    let up: Vec<usize> = (0..n).map(|i| s.line(foot[i], mouth[i])).collect();
    let mut faces = Vec::new();
    for (i, side) in sides.iter().enumerate() {
        let j = (i + 1) % n;
        let round = [
            (above[i], true),
            (up[j], false),
            (below[i], false),
            (up[i], true),
        ];
        faces.push(match side.1 {
            Some(c) => {
                let wall = s.cylinder([c[0], c[1], low], Z, X, r);
                s.face(wall, false, &round)
            }
            None => {
                let (a, b) = (side.0, sides[j].0);
                let long = (b[0] - a[0]).hypot(b[1] - a[1]);
                let inward = [-(b[1] - a[1]) / long, (b[0] - a[0]) / long, 0.0];
                let wall = s.plane([a[0], a[1], low], inward, Z);
                s.face(wall, true, &round)
            }
        });
    }
    [faces, below, above]
}

fn ways(edges: &[usize], on: bool) -> Loop {
    let mut out: Loop = edges.iter().map(|e| (*e, on)).collect();
    if !on {
        out.reverse();
    }
    out
}

/// The outside of a block: the edges below and above, and the four sides.
fn outside(s: &mut Step, size: P) -> [Vec<usize>; 3] {
    let [w, d, h] = size;
    let xy = [[0.0, 0.0], [w, 0.0], [w, d], [0.0, d]];
    let low = xy.map(|q| s.vertex([q[0], q[1], 0.0]));
    let high = xy.map(|q| s.vertex([q[0], q[1], h]));
    let below = [0, 1, 2, 3].map(|i| s.line(low[i], low[(i + 1) % 4]));
    let above = [0, 1, 2, 3].map(|i| s.line(high[i], high[(i + 1) % 4]));
    let up = [0, 1, 2, 3].map(|i| s.line(low[i], high[i]));
    let normals = [[0.0, -1.0, 0.0], X, Y, [-1.0, 0.0, 0.0]];
    let sides = [0, 1, 2, 3].map(|i| {
        let j = (i + 1) % 4;
        let wall = s.plane(low[i].1, normals[i], Z);
        let round = [
            (below[i], true),
            (up[j], true),
            (above[i], false),
            (up[i], false),
        ];
        s.face(wall, true, &round)
    });
    [below.to_vec(), above.to_vec(), sides.to_vec()]
}

fn with_loops(s: &mut Step, surface: usize, loops: &[Loop]) -> usize {
    let all: Vec<&[(usize, bool)]> = loops.iter().map(Vec::as_slice).collect();
    s.face_with_holes(surface, true, &all)
}

impl Block {
    /// The number of faces.
    pub fn faces(&self) -> usize {
        15 + 2 * self.holes.len()
    }

    /// The faces: the bottom, the four sides, the top, the floor, the eight walls of the pocket (a
    /// flat one, then a corner), and two halves for each hole.
    pub fn step(&self) -> String {
        let [w, d, h] = self.size;
        let [pw, pd, r, deep] = self.pocket;
        let (x0, y0) = ((w - pw) / 2.0, (d - pd) / 2.0);
        let (x1, y1) = (x0 + pw, y0 + pd);
        let outline: [Side; 8] = [
            ([x0 + r, y0], None),
            ([x1 - r, y0], Some([x1 - r, y0 + r])),
            ([x1, y0 + r], None),
            ([x1, y1 - r], Some([x1 - r, y1 - r])),
            ([x1 - r, y1], None),
            ([x0 + r, y1], Some([x0 + r, y1 - r])),
            ([x0, y1 - r], None),
            ([x0, y0 + r], Some([x0 + r, y0 + r])),
        ];
        let mut s = Step::new();
        let [below, above, sides] = outside(&mut s, self.size);
        let [walls, foot, mouth] = opening(&mut s, &outline, r, h - deep, h);
        let mut low = vec![ways(&below, false)];
        let mut top = vec![ways(&above, true), ways(&mouth, false)];
        let mut round = Vec::new();
        for [x, y, r] in &self.holes {
            let middle = Some([*x, *y]);
            let halves: [Side; 2] = [([x + r, *y], middle), ([x - r, *y], middle)];
            let [wall, foot, mouth] = opening(&mut s, &halves, *r, 0.0, h);
            low.push(ways(&foot, true));
            top.push(ways(&mouth, false));
            round.extend(wall);
        }
        let bottom = s.plane([0.0; 3], [0.0, 0.0, -1.0], X);
        let lid = s.plane([0.0, 0.0, h], Z, X);
        let floor = s.plane([0.0, 0.0, h - deep], Z, X);
        let mut faces = vec![with_loops(&mut s, bottom, &low)];
        faces.extend(sides);
        faces.push(with_loops(&mut s, lid, &top));
        faces.push(s.face(floor, true, &ways(&foot, true)));
        faces.extend(walls);
        faces.extend(round);
        s.text(&faces)
    }
}

/// Half a sphere's face about `o`, from its rim to its pole along a seam: a dome when `up`, and else
/// a bowl that looks at its middle.
fn half(s: &mut Step, o: P, r: f64, up: bool, rim: usize, at: (usize, P)) -> usize {
    let a = s.axis(o, Z, X);
    let ball = s.add(format!("SPHERICAL_SURFACE('',#{a},{r:.9})"));
    let way = if up { 1.0 } else { -1.0 };
    let pole = s.vertex([o[0], o[1], o[2] + way * r]);
    let seam = s.arc(at, pole, o, [0.0, -way, 0.0], X, r);
    s.face(ball, up, &[(rim, true), (seam, true), (seam, false)])
}

/// A block of `size` with a half-ball pocket of radius `r` in the middle of its top: face 5 is the
/// top and face 6 the half ball.
pub fn bowl_block(size: P, r: f64) -> String {
    let mut s = Step::new();
    let [below, above, sides] = outside(&mut s, size);
    let o = [size[0] / 2.0, size[1] / 2.0, size[2]];
    let v = s.vertex([o[0] + r, o[1], o[2]]);
    let rim = s.arc(v, v, o, Z, X, r);
    let bottom = s.plane([0.0; 3], [0.0, 0.0, -1.0], X);
    let lid = s.plane([0.0, 0.0, size[2]], Z, X);
    let mut faces = vec![s.face(bottom, true, &ways(&below, false))];
    faces.extend(sides);
    let top = [ways(&above, true), vec![(rim, false)]];
    faces.push(with_loops(&mut s, lid, &top));
    faces.push(half(&mut s, o, r, false, rim, v));
    s.text(&faces)
}

/// The upper half of a ball of radius `r`: face 0 is round and face 1 flat.
pub fn half_ball(r: f64) -> String {
    let mut s = Step::new();
    let v = s.vertex([r, 0.0, 0.0]);
    let rim = s.arc(v, v, [0.0; 3], Z, X, r);
    let round = half(&mut s, [0.0; 3], r, true, rim, v);
    let below = s.plane([0.0; 3], [0.0, 0.0, -1.0], X);
    let flat = s.face(below, true, &[(rim, false)]);
    s.text(&[round, flat])
}

/// A ball of radius `r` on a post of radius `post` and height `h` about Z. The ball is face 2, and
/// only its rim bounds it: the file has no seam for it, which the reader does not take.
pub fn ball_on_post(r: f64, post: f64, h: f64) -> String {
    let mut s = Step::new();
    let (a, b) = (s.vertex([post, 0.0, 0.0]), s.vertex([post, 0.0, h]));
    let foot = s.arc(a, a, [0.0; 3], Z, X, post);
    let neck = s.arc(b, b, [0.0, 0.0, h], Z, X, post);
    let seam = s.line(a, b);
    let below = s.plane([0.0; 3], [0.0, 0.0, -1.0], X);
    let wall = s.cylinder([0.0; 3], Z, X, post);
    let o = s.axis([0.0, 0.0, h + (r * r - post * post).sqrt()], Z, X);
    let ball = s.add(format!("SPHERICAL_SURFACE('',#{o},{r:.9})"));
    let round = [(foot, true), (seam, true), (neck, false), (seam, false)];
    let faces = [
        s.face(below, true, &[(foot, false)]),
        s.face(wall, true, &round),
        s.face(ball, true, &[(neck, true)]),
    ];
    s.text(&faces)
}
