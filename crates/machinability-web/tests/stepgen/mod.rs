//! A tiny ISO 10303-21 writer for the B-spline face tests (CamCraftLabs#258), and the two test
//! solids it writes, whose exact volume and areas are known: a block with a saddle top (a
//! bilinear B-spline patch) and a quarter cylinder whose round face is an exact rational
//! B-spline (weights 1, sqrt(2)/2, 1). Our own code; the entities are those of ISO 10303-42.

use std::f64::consts::FRAC_1_SQRT_2;

pub type P = [f64; 3];

pub mod coarse;
#[allow(dead_code)] // each test file compiles this module for itself
pub mod dice;
#[allow(dead_code)] // each test file compiles this module for itself
pub mod post;

pub mod freeform;
#[allow(dead_code)] // each test file compiles this module for itself
pub mod halves;
#[allow(dead_code)] // each test file compiles this module for itself
pub mod lids;
#[allow(dead_code)] // each test file compiles this module for itself
pub mod mouths;
#[allow(dead_code)] // each test file compiles this module for itself
pub mod plate;
#[allow(dead_code)] // each test file compiles this module for itself
pub mod sloped;
#[allow(dead_code)] // each test file compiles this module for itself
pub mod turned;

pub const X: P = [1.0, 0.0, 0.0];
pub const Y: P = [0.0, 1.0, 0.0];
pub const Z: P = [0.0, 0.0, 1.0];

/// Writes closed shells: points, lines, circles, planes, B-spline surfaces and faces.
pub struct Step {
    lines: Vec<String>,
}

impl Step {
    pub fn new() -> Self {
        Step { lines: Vec::new() }
    }
    fn add(&mut self, s: String) -> usize {
        self.lines.push(s);
        self.lines.len() + 9 // #1..#9 are the header entities written by `text`
    }
    fn pt(&mut self, p: P) -> usize {
        self.add(format!(
            "CARTESIAN_POINT('',({:.9},{:.9},{:.9}))",
            p[0], p[1], p[2]
        ))
    }
    fn dir(&mut self, d: P) -> usize {
        self.add(format!(
            "DIRECTION('',({:.9},{:.9},{:.9}))",
            d[0], d[1], d[2]
        ))
    }
    fn axis(&mut self, o: P, z: P, x: P) -> usize {
        let (o, z, x) = (self.pt(o), self.dir(z), self.dir(x));
        self.add(format!("AXIS2_PLACEMENT_3D('',#{o},#{z},#{x})"))
    }
    pub fn plane(&mut self, o: P, z: P, x: P) -> usize {
        let a = self.axis(o, z, x);
        self.add(format!("PLANE('',#{a})"))
    }
    /// A cylinder of radius `r` about `z` through `o`.
    #[allow(dead_code)] // each test file compiles this module for itself
    pub fn cylinder(&mut self, o: P, z: P, x: P, r: f64) -> usize {
        let a = self.axis(o, z, x);
        self.add(format!("CYLINDRICAL_SURFACE('',#{a},{r:.9})"))
    }
    /// A cone of radius `r` at `o` that widens along `z` by the half angle `half` (radians).
    #[allow(dead_code)] // each test file compiles this module for itself
    pub fn cone(&mut self, o: P, z: P, x: P, r: f64, half: f64) -> usize {
        let a = self.axis(o, z, x);
        self.add(format!("CONICAL_SURFACE('',#{a},{r:.9},{half:.12})"))
    }
    /// A torus about `z`: the middle of its tube, of radius `r`, runs `far` from `o`.
    #[allow(dead_code)]
    pub fn torus(&mut self, o: P, z: P, x: P, far: f64, r: f64) -> usize {
        let a = self.axis(o, z, x);
        self.add(format!("TOROIDAL_SURFACE('',#{a},{far:.9},{r:.9})"))
    }
    pub fn vertex(&mut self, p: P) -> (usize, P) {
        let q = self.pt(p);
        (self.add(format!("VERTEX_POINT('',#{q})")), p)
    }
    pub fn line(&mut self, a: (usize, P), b: (usize, P)) -> usize {
        let d = [b.1[0] - a.1[0], b.1[1] - a.1[1], b.1[2] - a.1[2]];
        let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        let p = self.pt(a.1);
        let u = self.dir([d[0] / l, d[1] / l, d[2] / l]);
        let v = self.add(format!("VECTOR('',#{u},{l:.9})"));
        let c = self.add(format!("LINE('',#{p},#{v})"));
        self.add(format!("EDGE_CURVE('',#{},#{},#{c},.T.)", a.0, b.0))
    }
    /// An arc from `a` to `b`, counter-clockwise round `axis` through the centre `o`.
    pub fn arc(&mut self, a: (usize, P), b: (usize, P), o: P, axis: P, x: P, r: f64) -> usize {
        let ax = self.axis(o, axis, x);
        let c = self.add(format!("CIRCLE('',#{ax},{r:.9})"));
        self.add(format!("EDGE_CURVE('',#{},#{},#{c},.T.)", a.0, b.0))
    }
    /// A face of `surface` bounded by one loop of (edge, same direction).
    pub fn face(&mut self, surface: usize, same_sense: bool, lp: &[(usize, bool)]) -> usize {
        self.face_with_holes(surface, same_sense, &[lp])
    }
    /// A face of `surface` with an outer loop and, after it, the loops of its holes.
    pub fn face_with_holes(
        &mut self,
        surface: usize,
        same_sense: bool,
        loops: &[&[(usize, bool)]],
    ) -> usize {
        let mut bounds = Vec::new();
        for (k, lp) in loops.iter().enumerate() {
            let oe: Vec<String> = lp
                .iter()
                .map(|(e, f)| {
                    let id = self.add(format!(
                        "ORIENTED_EDGE('',*,*,#{e},{})",
                        if *f { ".T." } else { ".F." }
                    ));
                    format!("#{id}")
                })
                .collect();
            let l = self.add(format!("EDGE_LOOP('',({}))", oe.join(",")));
            let kind = if k == 0 {
                "FACE_OUTER_BOUND"
            } else {
                "FACE_BOUND"
            };
            bounds.push(format!("#{}", self.add(format!("{kind}('',#{l},.T.)"))));
        }
        let s = if same_sense { ".T." } else { ".F." };
        self.add(format!(
            "ADVANCED_FACE('',({}),#{surface},{s})",
            bounds.join(",")
        ))
    }
    /// A one-span B-spline surface: control points by rows along u; `weights` makes it rational.
    pub fn bspline(
        &mut self,
        degrees: (usize, usize),
        rows: &[Vec<P>],
        weights: Option<&[Vec<f64>]>,
    ) -> usize {
        let grid: Vec<String> = rows
            .iter()
            .map(|r| {
                let ids: Vec<String> = r.iter().map(|p| format!("#{}", self.pt(*p))).collect();
                format!("({})", ids.join(","))
            })
            .collect();
        let grid = grid.join(",");
        let (du, dv) = degrees;
        // One Bezier span each way: end knots 0 and 1, each repeated degree + 1 times.
        let (mu, mv) = (format!("({0},{0})", du + 1), format!("({0},{0})", dv + 1));
        let (ku, kv) = ("(0.0,1.0)", "(0.0,1.0)");
        match weights {
            None => self.add(format!(
                "B_SPLINE_SURFACE_WITH_KNOTS('',{du},{dv},({grid}),.UNSPECIFIED.,.F.,.F.,.F.,{mu},{mv},{ku},{kv},.UNSPECIFIED.)"
            )),
            Some(w) => {
                let w: Vec<String> = w
                    .iter()
                    .map(|r| {
                        let v: Vec<String> = r.iter().map(|x| format!("{x:.15}")).collect();
                        format!("({})", v.join(","))
                    })
                    .collect();
                self.add(format!(
                    "(BOUNDED_SURFACE()B_SPLINE_SURFACE({du},{dv},({grid}),.UNSPECIFIED.,.F.,.F.,.F.)B_SPLINE_SURFACE_WITH_KNOTS({mu},{mv},{ku},{kv},.UNSPECIFIED.)GEOMETRIC_REPRESENTATION_ITEM()RATIONAL_B_SPLINE_SURFACE(({}))REPRESENTATION_ITEM('')SURFACE())",
                    w.join(",")
                ))
            }
        }
    }
    /// A one-span B-spline curve entity through the control points, of the given degree (a
    /// Bezier); the geometry of [`Step::bspline_edge`], not an edge by itself.
    pub fn bspline_curve(&mut self, degree: usize, pts: &[P]) -> usize {
        let ids: Vec<String> = pts.iter().map(|p| format!("#{}", self.pt(*p))).collect();
        let r = degree + 1;
        self.add(format!(
            "B_SPLINE_CURVE_WITH_KNOTS('',{degree},({}),.UNSPECIFIED.,.F.,.F.,({r},{r}),(0.0,1.0),.UNSPECIFIED.)",
            ids.join(",")
        ))
    }
    /// A B-spline curve edge from `a` to `b` through the control points (the first and the last
    /// of them are the two ends), of the given degree.
    pub fn bspline_edge(
        &mut self,
        a: (usize, P),
        b: (usize, P),
        degree: usize,
        pts: &[P],
    ) -> usize {
        let c = self.bspline_curve(degree, pts);
        self.add(format!("EDGE_CURVE('',#{},#{},#{c},.T.)", a.0, b.0))
    }

    /// The whole file with one closed shell of `faces`, in millimetres.
    pub fn text(self, faces: &[usize]) -> String {
        self.solids(&[faces])
    }

    /// The whole file with one solid for each list of faces, in millimetres.
    pub fn solids(mut self, solids: &[&[usize]]) -> String {
        let mut ids = Vec::new();
        for faces in solids {
            let f: Vec<String> = faces.iter().map(|f| format!("#{f}")).collect();
            let shell = self.add(format!("CLOSED_SHELL('',({}))", f.join(",")));
            let solid = self.add(format!("MANIFOLD_SOLID_BREP('part',#{shell})"));
            ids.push(format!("#{solid}"));
        }
        let solids = ids.join(",");
        let o = self.axis([0.0; 3], Z, X);
        let rep = self.add(format!(
            "ADVANCED_BREP_SHAPE_REPRESENTATION('part',({solids},#{o}),#9)"
        ));
        // The product-definition chain from PRODUCT to the shape representation (CamCraftLabs#1081):
        // a conforming STEP reader, OpenCascade, transfers a shape representation as a root only
        // through SHAPE_DEFINITION_REPRESENTATION, so without the chain it reads the file as
        // holding no shape. The Rust reader does not need it; with it the files are STEP of the
        // standard and both readers read them.
        let pdf = self.add("PRODUCT_DEFINITION_FORMATION('','',#3)".to_string());
        let pd = self.add(format!("PRODUCT_DEFINITION('design','',#{pdf},#4)"));
        let pds = self.add(format!("PRODUCT_DEFINITION_SHAPE('','',#{pd})"));
        self.add(format!("SHAPE_DEFINITION_REPRESENTATION(#{pds},#{rep})"));
        let mut out = String::from(
            "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('test part'),'2;1');\n\
             FILE_NAME('part.step','',(''),(''),'','','');\n\
             FILE_SCHEMA(('AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }'));\nENDSEC;\nDATA;\n\
             #1=APPLICATION_CONTEXT('automotive design');\n\
             #2=PRODUCT_CONTEXT('',#1,'mechanical');\n\
             #3=PRODUCT('part','part','',(#2));\n\
             #4=PRODUCT_DEFINITION_CONTEXT('part definition',#1,'design');\n\
             #5=(LENGTH_UNIT()NAMED_UNIT(*)SI_UNIT(.MILLI.,.METRE.));\n\
             #6=(NAMED_UNIT(*)PLANE_ANGLE_UNIT()SI_UNIT($,.RADIAN.));\n\
             #7=(NAMED_UNIT(*)SI_UNIT($,.STERADIAN.)SOLID_ANGLE_UNIT());\n\
             #8=UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.0E-5),#5,'distance_accuracy_value','');\n\
             #9=(GEOMETRIC_REPRESENTATION_CONTEXT(3)GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#8))GLOBAL_UNIT_ASSIGNED_CONTEXT((#5,#6,#7))REPRESENTATION_CONTEXT('',''));\n",
        );
        for (i, l) in self.lines.iter().enumerate() {
            out.push_str(&format!("#{}={l};\n", i + 10));
        }
        out.push_str("ENDSEC;\nEND-ISO-10303-21;\n");
        out
    }
}

/// A 40 x 30 block whose top is the bilinear patch through the corner heights `top`
/// (at (0,0), (40,0), (40,30), (0,30)); its volume is 40 * 30 * the mean height.
/// `lift` moves the top corners' vertices (not the surface) up, to make a broken file.
pub fn saddle_block(top: [f64; 4], lift: f64) -> String {
    let mut s = Step::new();
    let xy = [[0.0, 0.0], [40.0, 0.0], [40.0, 30.0], [0.0, 30.0]];
    let b: Vec<(usize, P)> = xy.iter().map(|q| s.vertex([q[0], q[1], 0.0])).collect();
    let t: Vec<(usize, P)> = xy
        .iter()
        .zip(top)
        .map(|(q, z)| s.vertex([q[0], q[1], z + lift]))
        .collect();
    let eb: Vec<usize> = (0..4).map(|i| s.line(b[i], b[(i + 1) % 4])).collect();
    let et: Vec<usize> = (0..4).map(|i| s.line(t[i], t[(i + 1) % 4])).collect();
    let ev: Vec<usize> = (0..4).map(|i| s.line(b[i], t[i])).collect();
    // u along x, v along y: the patch normal points up (out of the block).
    let rows = vec![
        vec![[0.0, 0.0, top[0]], [0.0, 30.0, top[3]]],
        vec![[40.0, 0.0, top[1]], [40.0, 30.0, top[2]]],
    ];
    let saddle = s.bspline((1, 1), &rows, None);
    let mut faces = vec![s.face(
        saddle,
        true,
        &[(et[0], true), (et[1], true), (et[2], true), (et[3], true)],
    )];
    let bottom = s.plane([0.0; 3], [0.0, 0.0, -1.0], X);
    let back: Vec<(usize, bool)> = eb.iter().rev().map(|e| (*e, false)).collect();
    faces.push(s.face(bottom, true, &back));
    // The four sides, each counter-clockwise seen from outside: bottom edge, up, top edge back, down.
    let normals = [[0.0, -1.0, 0.0], X, Y, [-1.0, 0.0, 0.0]];
    for i in 0..4 {
        let j = (i + 1) % 4;
        let side = s.plane(b[i].1, normals[i], Z);
        faces.push(s.face(
            side,
            true,
            &[(eb[i], true), (ev[j], true), (et[i], false), (ev[i], false)],
        ));
    }
    s.text(&faces)
}

/// `n` domes in a row: each a flat square of `side` mm under a bicubic patch with straight edges
/// and its four inner control points `rise` mm up, so a large one takes many triangles and few
/// bytes (CamCraftLabs#760). `broken` adds one whose patch is 3 mm off its edges.
#[allow(dead_code)] // each test file compiles this module for itself
pub fn domes(n: usize, side: f64, rise: f64, broken: bool) -> String {
    let mut s = Step::new();
    let mut faces = Vec::new();
    for k in 0..n + usize::from(broken) {
        let (x0, off) = (2.0 * side * k as f64, if k < n { 0.0 } else { 3.0 });
        let xy = [[0.0, 0.0], [side, 0.0], [side, side], [0.0, side]];
        let v: Vec<(usize, P)> = xy
            .iter()
            .map(|q| s.vertex([x0 + q[0], q[1], 0.0]))
            .collect();
        let e: Vec<usize> = (0..4).map(|i| s.line(v[i], v[(i + 1) % 4])).collect();
        let inner = |i: usize| i == 1 || i == 2;
        let at = |i: usize| side * i as f64 / 3.0;
        // u along x, v along y: the patch normal points up.
        let rows: Vec<Vec<P>> = (0..4)
            .map(|i| {
                (0..4)
                    .map(|j| {
                        let up = if inner(i) && inner(j) { rise } else { 0.0 };
                        [x0 + at(i), at(j), up + off]
                    })
                    .collect()
            })
            .collect();
        let top = s.bspline((3, 3), &rows, None);
        let round: Vec<(usize, bool)> = e.iter().map(|e| (*e, true)).collect();
        faces.push(s.face(top, true, &round));
        let bottom = s.plane([x0, 0.0, 0.0], [0.0, 0.0, -1.0], X);
        let back: Vec<(usize, bool)> = e.iter().rev().map(|e| (*e, false)).collect();
        faces.push(s.face(bottom, true, &back));
    }
    s.text(&faces)
}

/// A pyramid on a 40 x 40 base, apex 30 above its centre, whose four sides are B-spline
/// patches with one side shrunk to the apex (two control points there): three-sided faces
/// as CAD writes them, with a pole at the apex where the surface's u derivative is zero.
/// Volume 40 * 40 * 30 / 3 = 16000. `weights` (rows along u, as the control points) makes each
/// side a rational B-spline; with any positive weights a side is still the same flat triangle,
/// only its parametrisation changes.
pub fn bspline_pyramid(weights: Option<[[f64; 2]; 2]>) -> String {
    let mut s = Step::new();
    let xy = [[0.0, 0.0], [40.0, 0.0], [40.0, 40.0], [0.0, 40.0]];
    let b: Vec<(usize, P)> = xy.iter().map(|q| s.vertex([q[0], q[1], 0.0])).collect();
    let top = [20.0, 20.0, 30.0];
    let apex = s.vertex(top);
    let eb: Vec<usize> = (0..4).map(|i| s.line(b[i], b[(i + 1) % 4])).collect();
    let es: Vec<usize> = (0..4).map(|i| s.line(b[i], apex)).collect();
    let mut faces = Vec::new();
    for i in 0..4 {
        let j = (i + 1) % 4;
        // u along the base edge, v up to the apex: d/du x d/dv points out of the pyramid.
        let rows = vec![vec![b[i].1, top], vec![b[j].1, top]];
        let w: Option<Vec<Vec<f64>>> = weights.map(|w| w.iter().map(|r| r.to_vec()).collect());
        let side = s.bspline((1, 1), &rows, w.as_deref());
        faces.push(s.face(side, true, &[(eb[i], true), (es[j], true), (es[i], false)]));
    }
    let bottom = s.plane([0.0; 3], [0.0, 0.0, -1.0], X);
    let back: Vec<(usize, bool)> = eb.iter().rev().map(|e| (*e, false)).collect();
    faces.push(s.face(bottom, true, &back));
    s.text(&faces)
}

/// A quarter cylinder: radius 10 round the y axis, x >= 0 and z >= 0, 20 long; its round face is
/// a rational B-spline. Volume 500 pi; round face area 100 pi.
pub fn rational_quarter_cylinder() -> String {
    let mut s = Step::new();
    let r = 10.0;
    let (o0, a0, c0) = (
        s.vertex([0.0, 0.0, 0.0]),
        s.vertex([r, 0.0, 0.0]),
        s.vertex([0.0, 0.0, r]),
    );
    let (o1, a1, c1) = (
        s.vertex([0.0, 20.0, 0.0]),
        s.vertex([r, 20.0, 0.0]),
        s.vertex([0.0, 20.0, r]),
    );
    let ny = [0.0, -1.0, 0.0];
    let arc0 = s.arc(a0, c0, [0.0; 3], ny, X, r);
    let arc1 = s.arc(a1, c1, [0.0, 20.0, 0.0], ny, X, r);
    let (oa0, oc0) = (s.line(o0, a0), s.line(o0, c0));
    let (oa1, oc1) = (s.line(o1, a1), s.line(o1, c1));
    let (oo, aa, cc) = (s.line(o0, o1), s.line(a0, a1), s.line(c0, c1));
    let w = FRAC_1_SQRT_2;
    let rows = vec![
        vec![[r, 0.0, 0.0], [r, 20.0, 0.0]],
        vec![[r, 0.0, r], [r, 20.0, r]],
        vec![[0.0, 0.0, r], [0.0, 20.0, r]],
    ];
    let weights = vec![vec![1.0, 1.0], vec![w, w], vec![1.0, 1.0]];
    let round = s.bspline((2, 1), &rows, Some(&weights));
    // The surface normal (d/du x d/dv) points to the axis: the face is reversed.
    let mut faces = vec![s.face(
        round,
        false,
        &[(aa, true), (arc1, true), (cc, false), (arc0, false)],
    )];
    let p = s.plane([0.0; 3], ny, X);
    faces.push(s.face(p, true, &[(oa0, true), (arc0, true), (oc0, false)]));
    let p = s.plane([0.0, 20.0, 0.0], Y, X);
    faces.push(s.face(p, true, &[(oc1, true), (arc1, false), (oa1, false)]));
    let p = s.plane([0.0; 3], [0.0, 0.0, -1.0], X);
    faces.push(s.face(
        p,
        true,
        &[(oo, true), (oa1, true), (aa, false), (oa0, false)],
    ));
    let p = s.plane([0.0; 3], [-1.0, 0.0, 0.0], Z);
    faces.push(s.face(
        p,
        true,
        &[(oc0, true), (cc, true), (oc1, false), (oo, false)],
    ));
    s.text(&faces)
}
