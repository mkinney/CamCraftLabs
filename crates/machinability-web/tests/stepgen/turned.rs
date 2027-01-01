//! A solid turned about the Z axis from a closed outline of (radius, height) points, as STEP text
//! with exact cylinders, cones and planes (CamCraftLabs#1617, #1619, #1621). Our own code; the
//! entities are those of ISO 10303-42.

use super::{P, Step, X, Z};

impl Step {
    /// A cylinder of radius `r` about `z` through `o`.
    pub fn cylinder(&mut self, o: P, z: P, x: P, r: f64) -> usize {
        let a = self.axis(o, z, x);
        self.add(format!("CYLINDRICAL_SURFACE('',#{a},{r:.9})"))
    }
    /// A cone of radius `r` at `o` that widens along `z` by the half angle `half` (radians).
    pub fn cone(&mut self, o: P, z: P, x: P, r: f64, half: f64) -> usize {
        let a = self.axis(o, z, x);
        self.add(format!("CONICAL_SURFACE('',#{a},{r:.9},{half:.12})"))
    }
    /// A ball about `o`.
    pub fn ball_surface(&mut self, o: P, r: f64) -> usize {
        let a = self.axis(o, Z, X);
        self.add(format!("SPHERICAL_SURFACE('',#{a},{r:.9})"))
    }
    /// A torus about `z`: the middle of its tube, of radius `r`, runs `far` from `o`.
    pub fn torus(&mut self, o: P, z: P, x: P, far: f64, r: f64) -> usize {
        let a = self.axis(o, z, x);
        self.add(format!("TOROIDAL_SURFACE('',#{a},{far:.9},{r:.9})"))
    }
}

/// The solid of `outline`, listed so that the material lies to the left of each line from one point
/// to the next (up the outside, down the inside). Points of radius 0 lie on the axis.
pub fn turned(outline: &[(f64, f64)]) -> String {
    let mut s = Step::new();
    let n = outline.len();
    let at = |(r, z): (f64, f64)| -> P { [r, 0.0, z] };
    let points: Vec<(usize, P)> = outline.iter().map(|p| s.vertex(at(*p))).collect();
    let rings: Vec<Option<usize>> = outline
        .iter()
        .zip(&points)
        .map(|((r, z), v)| (*r > 0.0).then(|| s.arc(*v, *v, [0.0, 0.0, *z], Z, X, *r)))
        .collect();
    let mut faces = Vec::new();
    for i in 0..n {
        let j = (i + 1) % n;
        let ((r0, z0), (r1, z1)) = (outline[i], outline[j]);
        if r0 == 0.0 && r1 == 0.0 {
            continue; // along the axis: no face
        }
        // The outward normal of the line is to its right: (dz, -dr).
        let (dr, dz) = (r1 - r0, z1 - z0);
        if dz == 0.0 {
            let up = dr < 0.0;
            let plane = s.plane([0.0, 0.0, z0], [0.0, 0.0, if up { 1.0 } else { -1.0 }], X);
            let (wide, narrow) = if r0 > r1 { (i, j) } else { (j, i) };
            let outer = [(rings[wide].expect("a wide ring"), up)];
            let inner = rings[narrow].map(|e| [(e, !up)]);
            let mut loops: Vec<&[(usize, bool)]> = vec![&outer];
            loops.extend(inner.iter().map(|l| &l[..]));
            faces.push(s.face_with_holes(plane, true, &loops));
            continue;
        }
        // The surface normal of a cylinder and a cone points away from the axis.
        let out = dz > 0.0;
        let surface = if dr == 0.0 {
            s.cylinder([0.0, 0.0, z0], Z, X, r0)
        } else {
            // Placed at its wide end, widening along its own axis.
            let (r, z, axis) = if (dr > 0.0) == (dz > 0.0) {
                (r0.max(r1), z0.max(z1), Z)
            } else {
                (r0.max(r1), z0.min(z1), [0.0, 0.0, -1.0])
            };
            s.cone([0.0, 0.0, z], axis, X, r, (dr / dz).abs().atan())
        };
        let (low, high) = if out { (i, j) } else { (j, i) };
        let seam = s.line(points[low], points[high]);
        let mut around = Vec::new();
        around.extend(rings[low].map(|e| (e, true)));
        around.push((seam, true));
        around.extend(rings[high].map(|e| (e, false)));
        around.push((seam, false));
        if !out {
            around.reverse();
            for e in &mut around {
                e.1 = !e.1;
            }
        }
        faces.push(s.face(surface, out, &around));
    }
    s.text(&faces)
}

/// The same file in inches: only the unit changes, so each number of `text` is read as inches.
pub fn in_inches(text: &str) -> String {
    let mm = "#5=(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT(.MILLI.,.METRE.));";
    assert!(text.contains(mm));
    text.replace(
        mm,
        "#5=(CONVERSION_BASED_UNIT('INCH',#5000)LENGTH_UNIT()NAMED_UNIT(#5001));\n\
         #5000=LENGTH_MEASURE_WITH_UNIT(LENGTH_MEASURE(25.4),#5002);\n\
         #5001=DIMENSIONAL_EXPONENTS(1.,0.,0.,0.,0.,0.,0.);\n\
         #5002=(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT(.MILLI.,.METRE.));",
    )
}

/// A round block of R20, `tall` high from z = 0, with the hole that `inside` draws down its axis:
/// (radius, height) points from the top face down. A hole that ends at radius 0 is blind; one that
/// ends at height 0 goes through.
pub fn bored(tall: f64, inside: &[(f64, f64)]) -> String {
    let mut line = vec![(20.0, 0.0), (20.0, tall)];
    line.extend(inside);
    if inside.last().is_some_and(|p| p.0 == 0.0) {
        line.push((0.0, 0.0));
    }
    turned(&line)
}
