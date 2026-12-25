//! The page's pictures, drawn from the same outlines as the check of the movement.
//! Provenance: our own drawings.

use super::bends::{as_leaf_b, part_bent, section};
use super::sizes::{Sizes, Way};
use crate::length::{Length, number};
use crate::svg::{Drawing, Point, Style, TEXT};
use crate::text::{t, tf};
use crate::thing::Picture;
use std::f64::consts::PI;

/// The room for a drawing on the page, mm.
const ROOM: (f64, f64) = (180.0, 215.0);

/// The y spans of the fingers of leaf A (`first`) or leaf B, from the hinge's end.
pub fn fingers(s: &Sizes, first: bool) -> Vec<(f64, f64)> {
    let (p, half, l) = (s.pitch(), s.gap.mm / 2.0, s.length.mm);
    let start = u32::from(!first);
    (start..s.knuckles)
        .step_by(2)
        .map(|k| {
            let k = f64::from(k);
            (
                if k == 0.0 { 0.0 } else { k * p + half },
                if (k + 1.0) * p > l - half { l } else { (k + 1.0) * p - half },
            )
        })
        .collect()
}

/// The outline of a leaf seen from above: its outer edge at `edge`, the bottom of its cut-outs at
/// `body`, the ends of its fingers at `tip`.
fn comb(s: &Sizes, first: bool, edge: f64, body: f64, tip: f64) -> Vec<Point> {
    let l = s.length.mm;
    let mut out = vec![(edge, 0.0)];
    if !first {
        out.push((body, 0.0));
    }
    for (a, b) in fingers(s, first) {
        if a > 0.0 {
            out.push((body, a));
        }
        out.extend([(tip, a), (tip, b)]);
        if b < l {
            out.push((body, b));
        }
    }
    if !first {
        out.push((body, l));
    }
    out.push((edge, l));
    out
}

fn hole_rows(s: &Sizes) -> impl Iterator<Item = f64> + use<> {
    let (n, l) = (s.holes, s.length.mm);
    (0..n).map(move |k| l * (f64::from(k) + 0.5) / f64::from(n))
}

/// The open hinge from above.
fn from_above(s: &Sizes) -> Picture {
    let (w, l, o) = (s.width.mm, s.length.mm, s.eye_o());
    let scale = (110.0 / (2.0 * w)).min(75.0 / l).min(3.0);
    let (side, top) = (38.0, 9.0);
    let size = (2.0 * w * scale + 2.0 * side, l * scale + top + 8.0);
    let mut d = Drawing::new(size.0, size.1, scale, (side + w * scale, top + l * scale));
    d.shape(&[comb(s, true, -w, -s.notch(), o)], true, Style::MetalA);
    d.shape(&[comb(s, false, w, s.notch(), -o)], true, Style::MetalB);
    let eyes = [(true, Style::MetalA), (false, Style::MetalB)];
    for (first, style) in eyes {
        for (a, b) in fingers(s, first) {
            d.rectangle((-o, a), (o, b), style);
        }
    }
    for y in hole_rows(s) {
        for x in [-s.hole_at(), s.hole_at()] {
            d.circle((x, y), s.hole.mm / 2.0, Style::Cut);
        }
    }
    d.line((0.0, -3.0 / scale), (0.0, l + 3.0 / scale), Style::Bend);
    let knuckle = l - s.pitch() / 2.0;
    d.label((-w, l * 0.5), (-2.0, 1.0), "end", &t("hinge.mark.leaf_a"));
    d.label((w, l * 0.5), (2.0, 1.0), "start", &t("hinge.mark.leaf_b"));
    d.label((0.0, l), (0.0, -4.0), "middle", &t("hinge.mark.axis"));
    d.line((o, knuckle), (w + 2.0 / scale, knuckle), Style::Dim);
    d.label((w, knuckle), (3.0, 1.0), "start", &t("hinge.mark.knuckle"));
    let caption = t("hinge.pic.above");
    Picture {
        svg: d.finish(&caption),
        caption,
    }
}

/// The hinge with leaves short enough to see the eye.
fn short(s: &Sizes) -> Sizes {
    let mm = s.width.mm.min(s.leaf_start().max(3.0 * s.eye_o()) + s.eye_o());
    Sizes {
        width: Length { mm, ..s.width },
        ..s.clone()
    }
}

/// The hinge from its end: open as asked, and closed.
fn from_the_end(whole: &Sizes) -> Picture {
    let s = short(whole);
    let finger = section(&s);
    let open = as_leaf_b(&finger, s.opening);
    let closed = as_leaf_b(&finger, 0.0);
    let all: Vec<Point> = [&finger, &open, &closed].into_iter().flatten().copied().collect();
    let low = |f: fn(&Point) -> f64| all.iter().map(f).fold(f64::INFINITY, f64::min);
    let high = |f: fn(&Point) -> f64| all.iter().map(f).fold(f64::NEG_INFINITY, f64::max);
    let (x0, x1, y0, y1) = (low(|p| p.0), high(|p| p.0), low(|p| p.1), high(|p| p.1));
    let scale = (125.0 / (x1 - x0)).min(80.0 / (y1 - y0)).min(8.0);
    let (left, top) = (26.0, 7.0);
    let size = (
        (x1 - x0) * scale + left + 32.0,
        (y1 - y0) * scale + top + 10.0,
    );
    let mut d = Drawing::new(size.0, size.1, scale, (left - x0 * scale, top + y1 * scale));
    d.shape(&[open], true, Style::MetalB);
    d.shape(&[finger], true, Style::MetalA);
    if s.way == Way::Milled {
        d.circle((0.0, 0.0), s.r(), Style::Cut);
    }
    d.circle((0.0, 0.0), s.pin.mm / 2.0, Style::Rod);
    d.shape(&[closed], true, Style::Ghost);
    let (w, o) = (s.width.mm, s.eye_o());
    d.label((-w, -s.mid()), (-2.0, 1.0), "end", &t("hinge.mark.leaf_a"));
    d.label((-w, s.mid()), (-2.0, 1.0), "end", &t("hinge.mark.closed"));
    // Beside the end of leaf B, on its outer side.
    let end = as_leaf_b(&[(-w, -o), (-w, -s.r()), (-w, -s.mid())], s.opening);
    let right = end[2].0 >= 0.0;
    let x = if right { end[0].0.max(end[1].0) } else { end[0].0.min(end[1].0) };
    let (by, anchor) = if right { (2.0, "start") } else { (-2.0, "end") };
    d.label((x, end[2].1), (by, 3.0), anchor, &t("hinge.mark.leaf_b"));
    d.label((0.0, 0.0), (0.0, 1.0), "middle", &t("hinge.mark.pin"));
    let caption = tf("hinge.pic.end", &[("angle", &number(s.opening, 0))]);
    Picture {
        svg: d.finish(&caption),
        caption,
    }
}

/// The flat pattern of both leaves on one strip, with its sizes.
fn flat(s: &Sizes) -> Picture {
    let show = |mm: f64| s.unit.show(mm);
    let (strip, l, w, body) = (s.strip(), s.length.mm, s.width.mm, s.width.mm - s.notch());
    let (left, right, top, foot) = (26.0, 24.0, 10.0, 37.0);
    let scale = ((ROOM.0 - left - right) / strip)
        .min((ROOM.1 - top - foot) / l)
        .min(1.0);
    let size = (strip * scale + left + right, l * scale + top + foot);
    let mut d = Drawing::new(size.0, size.1, scale, (left, top + l * scale));
    d.shape(&[comb(s, true, 0.0, body, body + s.finger())], true, Style::MetalA);
    let b = strip - body;
    d.shape(&[comb(s, false, strip, b, b - s.finger())], true, Style::MetalB);
    let edge = w - s.hole_at();
    for y in hole_rows(s) {
        for x in [edge, strip - edge] {
            d.circle((x, y), s.hole.mm / 2.0, Style::Cut);
        }
    }
    for (first, x) in [(true, w), (false, strip - w)] {
        for (y0, y1) in fingers(s, first) {
            d.line((x, y0), (x, y1), Style::Bend);
        }
    }
    let above = |d: &mut Drawing, x: f64, words: &str| d.label((x, l), (0.0, -3.0), "middle", words);
    above(&mut d, body / 2.0, &t("hinge.mark.leaf_a"));
    above(&mut d, strip - body / 2.0, &t("hinge.mark.leaf_b"));
    for (k, x) in [body, w, body + s.finger(), strip].into_iter().enumerate() {
        d.dimension((0.0, 0.0), (x, 0.0), 5.0 + 7.0 * k as f64, &show(x));
    }
    // The first finger and the first cut-out, when there is room for the words.
    if let [first, second, ..] = fingers(s, true)[..] {
        for (y0, y1) in [first, (first.1, second.0)] {
            if (y1 - y0) * scale > TEXT + 1.0 {
                d.dimension((0.0, y0), (0.0, y1), -5.0, &show(y1 - y0));
            }
        }
    }
    d.dimension((strip, 0.0), (strip, l), 5.0, &show(l));
    let size_note = if scale >= 1.0 { "hinge.pic.flat_true" } else { "hinge.pic.flat_small" };
    let caption = format!(
        "{} {}",
        t("hinge.pic.flat"),
        tf(size_note, &[("strip", &show(strip))])
    );
    Picture {
        svg: d.finish(&caption),
        caption,
    }
}

/// The leaf stands up in the vise: a point of the section, turned.
fn upright(o: &[Point]) -> Vec<Point> {
    o.iter().map(|(x, y)| (-y, *x)).collect()
}

/// How far the strip can be turned before its end touches the leaf, rad, at least half round.
fn until_it_touches(s: &Sizes) -> f64 {
    let clear = |turn: f64| {
        let tail = s.finger() - s.notch() - turn * s.mid();
        let (sin, cos) = turn.sin_cos();
        let low = -s.mid() * cos + tail * sin - s.t() / 2.0 * cos.abs();
        low > -s.r()
    };
    let mut turn = PI;
    while turn + PI / 180.0 <= s.eye_turn() && clear(turn + PI / 180.0) {
        turn += PI / 180.0;
    }
    turn
}

/// The bends in their order, each as it stands in the vise.
fn bends(whole: &Sizes) -> Picture {
    let mut s = short(whole);
    let (r, o, thick) = (s.r(), s.eye_o(), s.t());
    let folded = s.way.folded();
    s.width.mm = 40.0 * o;
    let turns = [0.0, PI / 2.0, if folded { until_it_touches(&s) } else { PI }];
    let up = s.finger() - s.notch();
    // For the third picture the leaf stands higher, so that the end has room beside the jaws.
    let tail = (up - turns[2] * s.mid()) * turns[2].cos().abs() + o;
    let grip = if folded { s.neck() + s.tab } else { 2.6 * o };
    let down = grip.max(tail) + 1.2 * o;
    s.width.mm = down;
    // In the second picture the strip lies to the left with all that is not yet round the rod.
    let reach = (up - PI / 2.0 * s.mid() + s.mid()).max(1.8 * o);
    let across = reach + 1.9 * o;
    let scale = ((ROOM.0 - 4.0) / 4.0 / across).min(85.0 / (up + down)).min(6.0);
    let cell = across * scale;
    let (top, foot) = (4.0, 9.0);
    let size = (4.0 * cell + 4.0, (up + down) * scale + top + foot);
    let left = 2.0 + reach * scale;
    let mut d = Drawing::new(size.0, size.1, scale, (left, top + up * scale));
    let jaw = 0.7 * o;
    for (k, (done, from)) in turns.into_iter().zip([-r, -r, -tail]).enumerate() {
        d.ox = left + cell * k as f64;
        d.rectangle((r - 1.4 * o, from), (r, -down), Style::Tool);
        d.rectangle((o, from), (o + jaw, -down), Style::Tool);
        d.shape(&[upright(&part_bent(&s, done))], true, Style::MetalA);
        d.circle((0.0, 0.0), r, Style::Rod);
    }
    d.ox = left + cell * 3.0;
    let (from, near) = if folded { (-s.neck(), r - thick) } else { (1.1 * o, -o) };
    d.rectangle((near - jaw, from), (near, -down), Style::Tool);
    d.rectangle((o, from), (o + jaw, -down), Style::Tool);
    if !folded {
        d.rectangle((-o, -1.25 * o), (r, -down), Style::Rod);
    }
    d.shape(&[upright(&section(&s))], true, Style::MetalA);
    d.circle((0.0, 0.0), r, Style::Rod);
    for k in 0..4 {
        let x = left + cell * f64::from(k);
        d.words((x, size.1 - TEXT / 2.0), "middle", &(k + 1).to_string());
    }
    let caption = t(if folded { "hinge.pic.fold" } else { "hinge.pic.roll" });
    Picture {
        svg: d.finish(&caption),
        caption,
    }
}

/// The milled leaf in its block, from the end.
fn block(s: &Sizes) -> Picture {
    let ((across, high), o) = (s.block(), s.eye_o());
    let scale = (125.0 / across).min(70.0 / high).min(6.0);
    let size = (across * scale + 30.0, high * scale + 14.0);
    let mut d = Drawing::new(size.0, size.1, scale, (3.0 + s.width.mm * scale, 3.0 + o * scale));
    d.rectangle((-s.width.mm, -o), (o, o), Style::Tool);
    d.shape(&[section(s)], true, Style::MetalA);
    d.circle((0.0, 0.0), s.r(), Style::Cut);
    d.dimension((-s.width.mm, -o), (o, -o), 4.0, &s.unit.show(across));
    d.dimension((o, -o), (o, o), 4.0, &s.unit.show(high));
    let caption = t("hinge.pic.block");
    Picture {
        svg: d.finish(&caption),
        caption,
    }
}

/// The pictures in the page's order; the first shows the words.
pub fn all(s: &Sizes) -> Vec<Picture> {
    let mut out = vec![from_above(s), from_the_end(s)];
    if s.way == Way::Milled {
        out.push(block(s));
    } else {
        out.extend([flat(s), bends(s)]);
    }
    out
}
