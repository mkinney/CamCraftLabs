//! Faces that are a whole closed surface (CamCraftLabs#1630): a ball, a ring, and a block with a
//! closed ball-shaped hollow, each in the three ways in which ISO 10303-42 lets a file say that the
//! surface ends nowhere. Our own code.

use super::{P, Step, X, Y, Z};

/// How the file writes the boundary of a surface that ends nowhere.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bound {
    /// The seam, gone along there and back.
    Seam,
    /// One point of the surface.
    Vertex,
    /// Nothing.
    None,
}

pub const BOUNDS: [Bound; 3] = [Bound::Seam, Bound::Vertex, Bound::None];

impl Step {
    fn whole(
        &mut self,
        surface: usize,
        out: bool,
        seams: &[(usize, bool)],
        at: P,
        b: Bound,
    ) -> usize {
        let sense = if out { ".T." } else { ".F." };
        match b {
            Bound::Seam => self.face(surface, out, seams),
            Bound::Vertex => {
                let v = self.vertex(at).0;
                let l = self.add(format!("VERTEX_LOOP('',#{v})"));
                let l = self.add(format!("FACE_BOUND('',#{l},.T.)"));
                self.add(format!("ADVANCED_FACE('',(#{l}),#{surface},{sense})"))
            }
            Bound::None => self.add(format!("ADVANCED_FACE('',(),#{surface},{sense})")),
        }
    }

    /// The face of a full sphere, which looks away from its middle when `out`.
    fn sphere(&mut self, o: P, r: f64, out: bool, b: Bound) -> usize {
        let a = self.axis(o, Z, X);
        let surface = self.add(format!("SPHERICAL_SURFACE('',#{a},{r:.9})"));
        let (low, high) = ([o[0], o[1], o[2] - r], [o[0], o[1], o[2] + r]);
        let (s, n) = (self.vertex(low), self.vertex(high));
        // From the south pole through +X to the north pole.
        let seam = self.arc(s, n, o, [0.0, -1.0, 0.0], [0.0, 0.0, -1.0], r);
        self.whole(surface, out, &[(seam, true), (seam, false)], low, b)
    }
}

/// A ball of radius `r` about `o`.
pub fn ball(o: P, r: f64, b: Bound) -> String {
    let mut s = Step::new();
    let f = s.sphere(o, r, true, b);
    s.text(&[f])
}

/// A ring about Z: a tube of radius `r` whose middle runs `far` from the axis.
pub fn ring(far: f64, r: f64, b: Bound) -> String {
    let mut s = Step::new();
    let surface = s.torus([0.0; 3], Z, X, far, r);
    let at = [far + r, 0.0, 0.0];
    let v = s.vertex(at);
    let long = s.arc(v, v, [0.0; 3], Z, X, far + r);
    let tube = s.arc(v, v, [far, 0.0, 0.0], [0.0, -1.0, 0.0], X, r);
    let seams = [(long, true), (tube, true), (long, false), (tube, false)];
    let f = s.whole(surface, true, &seams, at, b);
    s.text(&[f])
}

/// A cube of `side` with a closed hollow in its middle: a ball of radius `r`. `turned` writes the
/// hollow's face as looking into it, with a shell of the same sense, and else as looking away from
/// its middle with a shell that is turned round.
pub fn cube_with_hollow(side: f64, r: f64, turned: bool, b: Bound) -> String {
    let mut s = Step::new();
    let xy = [[0.0, 0.0], [side, 0.0], [side, side], [0.0, side]];
    let at = |z: f64| xy.map(|q| [q[0], q[1], z]);
    let (low, high) = (at(0.0).map(|p| s.vertex(p)), at(side).map(|p| s.vertex(p)));
    let below = [0, 1, 2, 3].map(|i| s.line(low[i], low[(i + 1) % 4]));
    let above = [0, 1, 2, 3].map(|i| s.line(high[i], high[(i + 1) % 4]));
    let up = [0, 1, 2, 3].map(|i| s.line(low[i], high[i]));
    let floor = s.plane([0.0; 3], [0.0, 0.0, -1.0], X);
    let lid = s.plane([0.0, 0.0, side], Z, X);
    let back = [3, 2, 1, 0].map(|i| (below[i], false));
    let mut faces = vec![s.face(floor, true, &back)];
    faces.push(s.face(lid, true, &above.map(|e| (e, true))));
    let normals = [[0.0, -1.0, 0.0], X, Y, [-1.0, 0.0, 0.0]];
    for (i, n) in normals.into_iter().enumerate() {
        let j = (i + 1) % 4;
        let wall = s.plane(low[i].1, n, Z);
        let round = [
            (below[i], true),
            (up[j], true),
            (above[i], false),
            (up[i], false),
        ];
        faces.push(s.face(wall, true, &round));
    }
    let hollow = s.sphere([side / 2.0; 3], r, !turned, b);
    let shell = s.add(format!("CLOSED_SHELL('',(#{hollow}))"));
    let sense = if turned { ".T." } else { ".F." };
    let shell = s.add(format!("ORIENTED_CLOSED_SHELL('',*,#{shell},{sense})"));
    let text = s.text(&faces);
    let (before, solid) = text
        .split_once("MANIFOLD_SOLID_BREP('part',")
        .expect("solid");
    let (outer, after) = solid.split_once(')').expect("end");
    format!("{before}BREP_WITH_VOIDS('part',{outer},(#{shell})){after}")
}
