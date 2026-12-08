//! A picture of one case: the boundary, the loops of each offset, and a ring
//! at the point where two loops are farthest apart. Source: our own design.

use crate::geom::{Loop, P2};

pub struct Layer<'a> {
    pub label: &'a str,
    pub colour: &'a str,
    pub dashed: bool,
    pub loops: &'a [Loop],
    /// A closed loop joins its last point to its first; an open path does not.
    pub closed: bool,
}

fn path(l: &[P2], flip_y: f64, closed: bool) -> String {
    let mut s = String::new();
    for (i, p) in l.iter().enumerate() {
        s.push_str(&format!(
            "{}{:.4},{:.4} ",
            if i == 0 { "M" } else { "L" },
            p[0],
            flip_y - p[1]
        ));
    }
    if closed {
        s.push('Z');
    }
    s
}

/// `mark` is a point to ring, with the distance written beside it. Y points up.
pub fn render(title: &str, layers: &[Layer], mark: Option<(P2, f64)>) -> String {
    let pts: Vec<P2> = layers
        .iter()
        .flat_map(|l| l.loops.iter().flatten().copied())
        .collect();
    let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
    for p in &pts {
        for k in 0..2 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    if pts.is_empty() {
        lo = [0.0; 2];
        hi = [1.0; 2];
    }
    let span = (hi[0] - lo[0]).max(hi[1] - lo[1]).max(1e-6);
    let pad = span * 0.08;
    let (w, h) = (hi[0] - lo[0] + 2.0 * pad, hi[1] - lo[1] + 2.0 * pad);
    let flip = hi[1] + lo[1];
    let sw = span / 400.0;
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{:.4} {:.4} {:.4} {:.4}\" width=\"640\">\n",
        lo[0] - pad,
        lo[1] - pad,
        w,
        h
    );
    s.push_str(&format!(
        "<title>{}</title>\n<rect x=\"{:.4}\" y=\"{:.4}\" width=\"{:.4}\" height=\"{:.4}\" fill=\"#fff\"/>\n",
        esc(title),
        lo[0] - pad,
        lo[1] - pad,
        w,
        h
    ));
    for l in layers {
        let dash = if l.dashed {
            format!(" stroke-dasharray=\"{:.4} {:.4}\"", sw * 5.0, sw * 3.0)
        } else {
            String::new()
        };
        for lp in l.loops {
            s.push_str(&format!(
                "<path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{:.4}\"{}><title>{}</title></path>\n",
                path(lp, flip, l.closed),
                l.colour,
                sw * 2.0,
                dash,
                esc(l.label)
            ));
        }
    }
    if let Some((p, d)) = mark {
        s.push_str(&format!(
            "<circle cx=\"{:.4}\" cy=\"{:.4}\" r=\"{:.4}\" fill=\"none\" stroke=\"#c00\" stroke-width=\"{:.4}\"/>\n<text x=\"{:.4}\" y=\"{:.4}\" font-size=\"{:.4}\" fill=\"#c00\">{:.4} mm</text>\n",
            p[0],
            flip - p[1],
            span * 0.03,
            sw * 2.0,
            p[0] + span * 0.04,
            flip - p[1],
            span * 0.035,
            d
        ));
    }
    let mut y = lo[1] - pad + span * 0.04;
    for l in layers {
        s.push_str(&format!(
            "<text x=\"{:.4}\" y=\"{:.4}\" font-size=\"{:.4}\" fill=\"{}\">{}</text>\n",
            lo[0] - pad + span * 0.01,
            y,
            span * 0.03,
            l.colour,
            esc(l.label)
        ));
        y += span * 0.04;
    }
    s.push_str("</svg>\n");
    s
}

fn esc(t: &str) -> String {
    t.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_loops_and_a_mark() {
        let sq = vec![vec![[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]]];
        let l = Layer {
            label: "a & b",
            colour: "#06c",
            dashed: true,
            loops: &sq,
            closed: true,
        };
        let s = render("t<1>", &[l], Some(([1.0, 1.0], 0.25)));
        assert!(s.starts_with("<svg") && s.contains("a &amp; b") && s.contains("t&lt;1&gt;"));
        assert!(s.contains("0.2500 mm") && s.contains("<circle"));
        assert!(s.contains("Z\""));
    }

    #[test]
    fn an_open_path_is_not_closed() {
        let p = vec![vec![[0.0, 0.0], [4.0, 0.0], [4.0, 4.0]]];
        let l = Layer {
            label: "p",
            colour: "#06c",
            dashed: false,
            loops: &p,
            closed: false,
        };
        assert!(!render("t", &[l], None).contains("Z\""));
    }

    #[test]
    fn empty_input_still_renders() {
        assert!(render("none", &[], None).contains("</svg>"));
    }
}
