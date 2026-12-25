//! Plates with pieces in a row on the top (CamCraftLabs#1293): posts, walls, blocks and open boxes,
//! as B-rep facts with a mesh. All sizes in mm; every part stands on z = 0.
//! Provenance: our own geometry, with the helpers of `shapes.rs` and `posts.rs`.
#![allow(dead_code)]

use crate::posts::{circle, square_ring};
use crate::shapes::{P, Shape, Z, band, closed, down, pocket, rect, up, walls};
use machinability::brep::Brep;

#[derive(Clone, Copy)]
pub enum Piece {
    /// A round post of this diameter.
    Post(f64),
    /// A wall or a block, so wide along X and Y.
    Block(f64, f64),
    /// A square box, open at the top and hollow down to the plate: its width and its wall.
    Hollow(f64, f64),
}

/// A piece, how high it is, and where its middle is along X.
pub type On = (Piece, f64, f64);

/// A plate from `-x / 2` to `x / 2` with the pieces on it, from left to right.
pub fn row((x, y, h): (f64, f64, f64), all: &[On]) -> Brep {
    let half = |(p, _, _): &On| match p {
        Piece::Post(d) => d / 2.0,
        Piece::Block(w, _) | Piece::Hollow(w, _) => w / 2.0,
    };
    // Each piece has its own part of the plate: up to the middle of the gap to the next one.
    let between = |w: &[On]| (w[0].2 + half(&w[0]) + w[1].2 - half(&w[1])) / 2.0;
    let mut xs = vec![-x / 2.0];
    xs.extend(all.windows(2).map(between));
    xs.push(x / 2.0);
    let y = y / 2.0;
    let line = |y: f64| -> Vec<P> { xs.iter().map(|x| [*x, y]).collect() };
    let part = |w: &[f64]| vec![[w[0], -y], [w[1], -y], [w[1], y], [w[0], y]];
    let parts: Vec<Vec<P>> = xs.windows(2).map(part).collect();
    let (front, mut back) = (line(-y), line(y));
    back.reverse();
    let right = [front[front.len() - 1], back[0]];
    let left = [back[back.len() - 1], front[0]];
    let mut s = Shape::default();
    let bottom = parts.iter().map(|p| down(p, 0.0)).collect();
    s.plane([0.0, 0.0, -1.0], bottom);
    s.plane([0.0, -1.0, 0.0], band(&front, &front, 0.0, h));
    s.plane([0.0, 1.0, 0.0], band(&back, &back, 0.0, h));
    s.plane([1.0, 0.0, 0.0], band(&right, &right, 0.0, h));
    s.plane([-1.0, 0.0, 0.0], band(&left, &left, 0.0, h));
    let at = |p: Vec<P>, x: f64| -> Vec<P> { p.iter().map(|q| [q[0] + x, q[1]]).collect() };
    let mut top = Vec::new();
    for ((piece, _, x), part) in all.iter().zip(&parts) {
        let ring = match piece {
            Piece::Post(d) => square_ring(part, &at(circle(d / 2.0), *x)),
            Piece::Block(w, l) => frame(part, &at(rect(*w, *l), *x)),
            Piece::Hollow(w, _) => frame(part, &at(rect(*w, *w), *x)),
        };
        top.extend(ring.iter().map(|p| up(p, h)));
    }
    s.plane(Z, top);
    // Six faces so far, then those of each piece; the axis of a post is moved to its place.
    let (mut faces, mut posts) = (6, Vec::new());
    for (piece, tall, x) in all {
        let end = h + tall;
        match piece {
            Piece::Post(d) => {
                let c = at(circle(d / 2.0), *x);
                s.round(d / 2.0, band(&closed(&c), &closed(&c), h, end));
                s.plane(Z, vec![up(&c, end)]);
                posts.push((faces, *x));
                faces += 2;
            }
            Piece::Block(w, l) => {
                let o = at(rect(*w, *l), *x);
                walls(&mut s, &o, &o, h, end);
                s.plane(Z, vec![up(&o, end)]);
                faces += 5;
            }
            Piece::Hollow(w, wall) => {
                let o = at(rect(*w, *w), *x);
                let i = at(rect(w - 2.0 * wall, w - 2.0 * wall), *x);
                walls(&mut s, &o, &o, h, end);
                pocket(&mut s, &o, &i, end, *tall);
                faces += 10;
            }
        }
    }
    let mut out = s.done();
    for (face, x) in posts {
        out.faces[face].origin = Some([x, 0.0, 0.0]);
    }
    out
}

/// The face between two outlines of four corners.
fn frame(outer: &[P], inner: &[P]) -> Vec<Vec<P>> {
    let (o, i) = (closed(outer), closed(inner));
    let quad = |k: usize| vec![o[k - 1], o[k], i[k], i[k - 1]];
    (1..o.len()).map(quad).collect()
}
