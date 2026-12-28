//! Bodies for the looks at a rigid shell round silicone (CamCraftLabs#961): bars with an outline of
//! our own, and the look itself.
//! Provenance: our own geometry.

use super::cut_box::{P, brep, face};
use machinability::brep::Brep;
use mold::finished::Body;
use mold::shell::{Half, Off, RULE, Shell, shell};

pub fn moved(mut b: Brep, by: P) -> Brep {
    for p in b.faces.iter_mut().flat_map(|f| f.vertices.iter_mut()) {
        *p = [p[0] + by[0], p[1] + by[1], p[2] + by[2]];
    }
    b
}

pub fn body(name: &str, brep: Brep) -> Body {
    Body {
        name: name.into(),
        brep,
    }
}

pub fn look(silicone: Brep, halves: Vec<(&str, Brep, Option<P>)>) -> Shell {
    let halves: Vec<Half> = halves
        .into_iter()
        .map(|(name, b, pull)| Half {
            body: body(name, b),
            pull,
        })
        .collect();
    let rules = mold::rules::rules().expect("rules");
    let s = shell(&rules, &[body("skin", silicone)], &halves).expect("a shell");
    for one in &s.report.findings {
        one.validate().expect("a whole finding");
        assert_eq!(one.rule_id, RULE);
    }
    s
}

/// The one thing in the way of a half: its depth.
pub fn depth(off: &Off) -> f64 {
    assert_eq!(off.in_way.len(), 1, "{off:?}");
    off.in_way[0].hook.depth_mm
}

pub fn near(got: f64, want: f64, within: f64) {
    assert!((got - want).abs() <= within, "{got}, not {want}");
}

/// The outline as triangles: ears are cut off a polygon that turns to the left.
fn ears(outline: &[[f64; 2]]) -> Vec<[usize; 3]> {
    let turn = |a: usize, b: usize, c: usize| {
        let ([ax, ay], [bx, by], [cx, cy]) = (outline[a], outline[b], outline[c]);
        (bx - ax) * (cy - ay) - (by - ay) * (cx - ax)
    };
    let mut left: Vec<usize> = (0..outline.len()).collect();
    let mut out = Vec::new();
    while left.len() > 2 {
        let n = left.len();
        let at = |k: usize| [left[(k + n - 1) % n], left[k], left[(k + 1) % n]];
        let ear = |k: &usize| {
            let [a, b, c] = at(*k);
            let inside = |p: usize| {
                ![a, b, c].contains(&p)
                    && turn(a, b, p) >= 0.0
                    && turn(b, c, p) >= 0.0
                    && turn(c, a, p) >= 0.0
            };
            turn(a, b, c) > 0.0 && !left.iter().any(|p| inside(*p))
        };
        let k = (0..n).find(ear).expect("an ear");
        out.push(at(k));
        left.remove(k);
    }
    out
}

/// A closed solid with this outline (x, z), which turns to the left, from y = 0 to `long`.
pub fn bar(outline: &[[f64; 2]], long: f64) -> Brep {
    let n = outline.len();
    let at = |[x, z]: [f64; 2], y: f64| [x, y, z];
    let mut faces: Vec<_> = (0..n)
        .map(|k| {
            let (p, q) = (outline[k], outline[(k + 1) % n]);
            let v = vec![at(p, 0.0), at(q, 0.0), at(q, long), at(p, long)];
            face(k, v, vec![[0, 2, 1], [0, 3, 2]])
        })
        .collect();
    let ends = ears(outline);
    let back = ends.iter().map(|[a, b, c]| [*a, *c, *b]).collect();
    let cap = |y: f64| outline.iter().map(|p| at(*p, y)).collect();
    faces.push(face(n, cap(0.0), ends));
    faces.push(face(n + 1, cap(long), back));
    brep(faces)
}
