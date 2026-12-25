//! Line drawings for the page, in millimetres on paper: a drawing made at scale 1 prints at its
//! true size. No script, no outside font or file. Provenance: our own code against SVG 1.1.

use std::fmt::Write as _;

/// `s` as text of XML or HTML.
pub fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// How a shape is drawn. The colours are told apart by lightness too, for a print in grey.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    /// Cut metal: the first part, and the second one, darker.
    MetalA,
    MetalB,
    /// The pin or the rod.
    Rod,
    /// A tool: vise jaws, spacer.
    Tool,
    /// An outline to cut along.
    Cut,
    /// A line to bend at.
    Bend,
    /// Another place of the same part.
    Ghost,
    /// A dimension line.
    Dim,
}

impl Style {
    fn attributes(self) -> &'static str {
        match self {
            Style::MetalA => r##"fill="#b9ddf8" stroke="#1d2b3a" stroke-width="0.3""##,
            Style::MetalB => r##"fill="#6f9cc0" stroke="#1d2b3a" stroke-width="0.3""##,
            Style::Rod => r##"fill="#f0c987" stroke="#1d2b3a" stroke-width="0.3""##,
            Style::Tool => r##"fill="#dedede" stroke="#666" stroke-width="0.25""##,
            Style::Cut => r##"fill="#fff" stroke="#000" stroke-width="0.35""##,
            Style::Bend => {
                r##"fill="none" stroke="#b03a00" stroke-width="0.35" stroke-dasharray="2.4 1.2""##
            }
            Style::Ghost => {
                r##"fill="none" stroke="#777" stroke-width="0.25" stroke-dasharray="1 1""##
            }
            Style::Dim => r##"fill="none" stroke="#444" stroke-width="0.2""##,
        }
    }
}

/// A point of the part, mm: x to the right, y up.
pub type Point = (f64, f64);

/// A drawing of `width` by `height` mm. `scale` is paper mm per part mm; the part's origin is at
/// (`ox`, `oy`) on the paper, from the top left corner.
#[derive(Debug, Clone)]
pub struct Drawing {
    width: f64,
    height: f64,
    pub scale: f64,
    pub ox: f64,
    pub oy: f64,
    body: String,
}

/// The height of the words on a drawing, mm.
pub const TEXT: f64 = 3.0;

impl Drawing {
    pub fn new(width: f64, height: f64, scale: f64, origin: Point) -> Self {
        Drawing {
            width,
            height,
            scale,
            ox: origin.0,
            oy: origin.1,
            body: String::new(),
        }
    }

    fn at(&self, p: Point) -> Point {
        (self.ox + p.0 * self.scale, self.oy - p.1 * self.scale)
    }

    /// Outlines as one shape: an outline inside another is a hole in it.
    pub fn shape(&mut self, outlines: &[Vec<Point>], closed: bool, style: Style) {
        let mut d = String::new();
        for outline in outlines {
            for (k, p) in outline.iter().enumerate() {
                let (x, y) = self.at(*p);
                let _ = write!(d, "{}{x:.3} {y:.3}", if k == 0 { "M" } else { "L" });
            }
            if closed {
                d.push('Z');
            }
        }
        let _ = writeln!(
            self.body,
            r#"<path d="{d}" fill-rule="evenodd" stroke-linejoin="round" {}/>"#,
            style.attributes()
        );
    }

    pub fn rectangle(&mut self, a: Point, b: Point, style: Style) {
        self.shape(&[vec![a, (b.0, a.1), b, (a.0, b.1)]], true, style);
    }

    pub fn line(&mut self, a: Point, b: Point, style: Style) {
        self.shape(&[vec![a, b]], false, style);
    }

    pub fn circle(&mut self, c: Point, radius: f64, style: Style) {
        let (x, y) = self.at(c);
        let _ = writeln!(
            self.body,
            r#"<circle cx="{x:.3}" cy="{y:.3}" r="{:.3}" {}/>"#,
            radius * self.scale,
            style.attributes()
        );
    }

    /// Words at a point of the paper, mm; `anchor` is `start`, `middle` or `end`.
    pub fn words(&mut self, paper: Point, anchor: &str, words: &str) {
        let _ = writeln!(
            self.body,
            r##"<text x="{:.3}" y="{:.3}" text-anchor="{anchor}" font-size="{TEXT}" font-family="Helvetica, Arial, sans-serif" fill="#111">{}</text>"##,
            paper.0,
            paper.1,
            escape(words)
        );
    }

    /// Words beside a point of the part, moved by `by` mm on the paper.
    pub fn label(&mut self, p: Point, by: Point, anchor: &str, words: &str) {
        let (x, y) = self.at(p);
        self.words((x + by.0, y + by.1), anchor, words);
    }

    /// A dimension from `a` to `b` (both on one level or one upright), `off` mm of paper away from
    /// them: down for a level one, to the right for an upright one (to the left when negative).
    pub fn dimension(&mut self, a: Point, b: Point, off: f64, words: &str) {
        let (pa, pb) = (self.at(a), self.at(b));
        let level = (pa.1 - pb.1).abs() < (pa.0 - pb.0).abs();
        let move_by = |p: Point, d: f64| {
            if level {
                (p.0, p.1 + d)
            } else {
                (p.0 + d, p.1)
            }
        };
        let (qa, qb) = (move_by(pa, off), move_by(pb, off));
        let tick = 0.9;
        let mut d = String::new();
        for (p, q) in [(pa, qa), (pb, qb)] {
            let end = move_by(q, off.signum() * tick);
            let _ = write!(d, "M{:.3} {:.3}L{:.3} {:.3}", p.0, p.1, end.0, end.1);
            let _ = write!(
                d,
                "M{:.3} {:.3}L{:.3} {:.3}",
                q.0 - tick,
                q.1 + tick,
                q.0 + tick,
                q.1 - tick
            );
        }
        let _ = write!(d, "M{:.3} {:.3}L{:.3} {:.3}", qa.0, qa.1, qb.0, qb.1);
        let _ = writeln!(self.body, r#"<path d="{d}" {}/>"#, Style::Dim.attributes());
        let mid = ((qa.0 + qb.0) / 2.0, (qa.1 + qb.1) / 2.0);
        // About 0.6 of the height for a letter: words wider than their line stand on its left, where
        // the lines of the next sizes do not run through them.
        let wide = words.chars().count() as f64 * TEXT * 0.6;
        if level && wide > (qa.0 - qb.0).abs() {
            let x = qa.0.min(qb.0) - 1.4;
            self.words((x, mid.1 + TEXT / 3.0), "end", words);
        } else if level {
            let down = if off > 0.0 { TEXT + 0.6 } else { -1.0 };
            self.words((mid.0, mid.1 + down), "middle", words);
        } else {
            let anchor = if off > 0.0 { "start" } else { "end" };
            let x = mid.0 + off.signum() * 1.4;
            self.words((x, mid.1 + TEXT / 3.0), anchor, words);
        }
    }

    /// The whole drawing, with `about` for a reader that cannot see it.
    pub fn finish(self, about: &str) -> String {
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}mm\" height=\"{h}mm\" viewBox=\"0 0 {w} {h}\" role=\"img\" aria-label=\"{}\">\n{}</svg>\n",
            escape(about),
            self.body,
            w = crate::length::number(self.width, 2),
            h = crate::length::number(self.height, 2),
        )
    }
}
