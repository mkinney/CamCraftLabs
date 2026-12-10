//! Block-character toolpath plot (CamCraftLabs#31): the XY path of the feed
//! moves of a posted NC program, drawn with Unicode braille dots (2 x 4 dots
//! in one cell). Our own design. It reads the program text with the public
//! RS-274 / ISO 6983 word rules (G0 to G3, G90/G91, X Y I J, comments in
//! parentheses and after `;`). It is a picture for a human, not a simulation:
//! feed arcs are drawn from their I/J centre, an `R` arc is a straight line,
//! tool and work offsets are ignored, units are not converted.

/// One drawn segment in XY.
pub type Seg = ((f64, f64), (f64, f64));

/// The plot size in cells (width, height). A cell is 2 x 4 dots.
pub const CELLS: (usize, usize) = (48, 16);

fn strip(line: &str) -> String {
    let mut out = String::new();
    let mut depth = 0u32;
    for c in line.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ';' if depth == 0 => break,
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out
}

/// Splits a block into letter/number words: `G1X2.5` gives (G, 1), (X, 2.5).
fn words(block: &str) -> Vec<(char, f64)> {
    let b: Vec<char> = block.chars().filter(|c| !c.is_whitespace()).collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_alphabetic() {
            let letter = b[i].to_ascii_uppercase();
            let mut j = i + 1;
            while j < b.len() && (b[j].is_ascii_digit() || matches!(b[j], '.' | '-' | '+')) {
                j += 1;
            }
            let num: String = b[i + 1..j].iter().collect();
            if let Ok(v) = num.parse::<f64>() {
                out.push((letter, v));
            }
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

/// The feed segments of a program in XY. Rapids move the position but draw
/// nothing. Arcs are split into short chords.
pub fn segments(program: &str) -> Vec<Seg> {
    let (mut x, mut y) = (0.0f64, 0.0f64);
    let mut motion: Option<u32> = None;
    let mut absolute = true;
    let mut plane = 17u32;
    let mut segs = Vec::new();
    for raw in program.lines() {
        let line = strip(raw);
        let line = line.trim();
        if line.is_empty() || line.starts_with('%') {
            continue;
        }
        let (mut nx, mut ny) = (None, None);
        let (mut i, mut j) = (0.0, 0.0);
        let mut has_r = false;
        let mut skip = false;
        for (l, v) in words(line) {
            match l {
                'G' if (0.0..=3.0).contains(&v) && v.fract() == 0.0 => motion = Some(v as u32),
                // Other group-1 codes (G38.x probing, G73 to G76 and G80 to G89
                // cycles; G74 tapping and G76 boring are cycles on mills):
                // the position follows, nothing is drawn.
                'G' if v.trunc() == 38.0
                    || (73.0..77.0).contains(&v)
                    || (80.0..90.0).contains(&v) =>
                {
                    motion = None;
                }
                // Non-modal codes that take axis words but are not feed moves
                // (dwell, data, reference return, offsets, machine coordinates).
                'G' if matches!(v.trunc() as i64, 4 | 10 | 28 | 30 | 52 | 53 | 92) => skip = true,
                'G' if v == 17.0 => plane = 17,
                'G' if v == 18.0 || v == 19.0 => plane = v as u32,
                'G' if v == 90.0 => absolute = true,
                'G' if v == 91.0 => absolute = false,
                'X' => nx = Some(v),
                'Y' => ny = Some(v),
                'I' => i = v,
                'J' => j = v,
                'R' => has_r = true,
                _ => {}
            }
        }
        if skip || (nx.is_none() && ny.is_none()) {
            continue;
        }
        let tx = nx.map_or(x, |v| if absolute { v } else { x + v });
        let ty = ny.map_or(y, |v| if absolute { v } else { y + v });
        match motion {
            Some(1) => segs.push(((x, y), (tx, ty))),
            // Arcs are drawn in the XY plane (G17) only; G18/G19 get a chord.
            Some(m @ (2 | 3)) if plane == 17 && !has_r && (i != 0.0 || j != 0.0) => {
                arc(&mut segs, (x, y), (tx, ty), (x + i, y + j), m == 2);
            }
            Some(2 | 3) => segs.push(((x, y), (tx, ty))),
            _ => {}
        }
        (x, y) = (tx, ty);
    }
    segs
}

fn arc(segs: &mut Vec<Seg>, from: (f64, f64), to: (f64, f64), c: (f64, f64), cw: bool) {
    let a0 = (from.1 - c.1).atan2(from.0 - c.0);
    let a1 = (to.1 - c.1).atan2(to.0 - c.0);
    let tau = std::f64::consts::TAU;
    let mut sweep = if cw { a0 - a1 } else { a1 - a0 };
    // A full circle (same start and end) is a sweep of 2 pi.
    while sweep <= 1e-9 {
        sweep += tau;
    }
    let r = (from.0 - c.0).hypot(from.1 - c.1);
    let n = ((sweep * 12.0 / std::f64::consts::PI).ceil() as usize).clamp(2, 128);
    let mut prev = from;
    for k in 1..=n {
        let t = sweep * k as f64 / n as f64;
        let a = if cw { a0 - t } else { a0 + t };
        let p = if k == n {
            to
        } else {
            (c.0 + r * a.cos(), c.1 + r * a.sin())
        };
        segs.push((prev, p));
        prev = p;
    }
}

/// The bounding box of segments: (min x, min y, max x, max y).
pub fn bounds(sets: &[&[Seg]]) -> Option<(f64, f64, f64, f64)> {
    let mut b: Option<(f64, f64, f64, f64)> = None;
    for s in sets.iter().flat_map(|s| s.iter()) {
        for p in [s.0, s.1] {
            b = Some(match b {
                None => (p.0, p.1, p.0, p.1),
                Some((a, c, d, e)) => (a.min(p.0), c.min(p.1), d.max(p.0), e.max(p.1)),
            });
        }
    }
    b
}

/// Draws segments with braille dots into `CELLS` cells, in the given box (so
/// that a before and an after plot share one scale). Y grows upward.
pub fn render(segs: &[Seg], bx: (f64, f64, f64, f64)) -> Vec<String> {
    cells(&raster(segs, bx, (CELLS.0 * 2, CELLS.1 * 4)))
}

/// The segments as a grid of dots (`size` = width, height; row 0 is the
/// top), in the given box. Y grows upward. The braille plot and the PNG
/// images of `crate::image` draw from it.
pub fn raster(segs: &[Seg], bx: (f64, f64, f64, f64), size: (usize, usize)) -> Vec<Vec<bool>> {
    let (dw, dh) = size;
    let mut dots = vec![vec![false; dw]; dh];
    let (w, h) = ((bx.2 - bx.0).max(1e-9), (bx.3 - bx.1).max(1e-9));
    let scale = ((dw - 1) as f64 / w).min((dh - 1) as f64 / h);
    let to_dot = |p: (f64, f64)| -> (i64, i64) {
        (
            ((p.0 - bx.0) * scale).round() as i64,
            (dh as i64 - 1) - ((p.1 - bx.1) * scale).round() as i64,
        )
    };
    for s in segs {
        let (a, b) = (to_dot(s.0), to_dot(s.1));
        let steps = (a.0 - b.0).abs().max((a.1 - b.1).abs()).max(1);
        for k in 0..=steps {
            let px = a.0 + (b.0 - a.0) * k / steps;
            let py = a.1 + (b.1 - a.1) * k / steps;
            if (0..dw as i64).contains(&px) && (0..dh as i64).contains(&py) {
                dots[py as usize][px as usize] = true;
            }
        }
    }
    dots
}

/// The braille cells of [`render`].
fn cells(dots: &[Vec<bool>]) -> Vec<String> {
    let (cw, ch) = CELLS;
    // Braille dot bits: column 0 rows 0..3 = 0x01 0x02 0x04 0x40, column 1 = 0x08 0x10 0x20 0x80.
    const BITS: [[u32; 2]; 4] = [[0x01, 0x08], [0x02, 0x10], [0x04, 0x20], [0x40, 0x80]];
    (0..ch)
        .map(|cy| {
            (0..cw)
                .map(|cx| {
                    let mut v = 0u32;
                    for (r, row) in BITS.iter().enumerate() {
                        for (c, bit) in row.iter().enumerate() {
                            if dots[cy * 4 + r][cx * 2 + c] {
                                v |= bit;
                            }
                        }
                    }
                    char::from_u32(0x2800 + v).unwrap_or(' ')
                })
                .collect()
        })
        .collect()
}

/// The before and after plots of one output, on a shared scale. A missing
/// side (added or removed program) is a blank plot.
pub fn pair(before: Option<&str>, after: Option<&str>) -> (String, String) {
    let segs_before = before.map(segments).unwrap_or_default();
    let segs_after = after.map(segments).unwrap_or_default();
    let bx = bounds(&[&segs_before, &segs_after]).unwrap_or((0.0, 0.0, 1.0, 1.0));
    let join = |s: Vec<String>| s.join("\n") + "\n";
    (
        join(render(&segs_before, bx)),
        join(render(&segs_after, bx)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feed_moves_are_drawn_and_rapids_are_not() {
        let s = segments("G90 G0 X10 Y10\nG1 X20 Y10\nG1 Y20\nG0 X0 Y0\n");
        assert_eq!(
            s,
            vec![((10.0, 10.0), (20.0, 10.0)), ((20.0, 10.0), (20.0, 20.0))]
        );
    }

    #[test]
    fn comments_blocks_and_incremental_mode() {
        let s = segments("%\n(G1 X99)\nG91 G1 X5 ; G1 X77\nX5\nG90 G1 X0\n");
        assert_eq!(
            s,
            vec![
                ((0.0, 0.0), (5.0, 0.0)),
                ((5.0, 0.0), (10.0, 0.0)),
                ((10.0, 0.0), (0.0, 0.0))
            ]
        );
    }

    #[test]
    fn g01_and_attached_words_parse() {
        assert_eq!(segments("G01X1Y2\n").len(), 1);
        assert!(segments("G10 L2 X5\nG17\n").is_empty());
    }

    #[test]
    fn a_full_circle_returns_to_its_start_and_stays_on_the_radius() {
        let s = segments("G0 X10 Y0\nG3 X10 Y0 I-10 J0\n");
        assert!(s.len() >= 12);
        assert_eq!(s.last().map(|x| x.1), Some((10.0, 0.0)));
        // centre (0,0), radius 10
        assert!(s.iter().all(|x| (x.1.0.hypot(x.1.1) - 10.0).abs() < 1e-6));
    }

    #[test]
    fn a_clockwise_quarter_arc_goes_the_short_way() {
        // Centre (0,0), from (10,0) to (0,-10): clockwise is the quarter below the x axis.
        let s = segments("G0 X10 Y0\nG2 X0 Y-10 I-10 J0\n");
        assert!(s.iter().all(|x| x.1.1 <= 1e-9));
    }

    #[test]
    fn render_has_fixed_size_and_a_changed_path_differs() {
        let (a, b) = pair(
            Some("G0 X0 Y0\nG1 X10 Y0\nG1 Y10\n"),
            Some("G0 X0 Y0\nG1 X10 Y0\nG1 Y5\n"),
        );
        for p in [&a, &b] {
            assert_eq!(p.lines().count(), CELLS.1);
            assert!(p.lines().all(|l| l.chars().count() == CELLS.0));
        }
        assert_ne!(a, b);
        let (same, same2) = pair(Some("G1 X5 Y5\n"), Some("G1 X5 Y5\n"));
        assert_eq!(same, same2);
    }

    #[test]
    fn a_missing_side_is_blank() {
        let (a, b) = pair(None, Some("G1 X5 Y5\n"));
        assert!(a.chars().all(|c| c == '\u{2800}' || c == '\n'));
        assert!(b.chars().any(|c| c != '\u{2800}' && c != '\n'));
    }

    fn feed(p: &str) -> Vec<Seg> {
        segments(p)
    }

    #[test]
    fn canned_cycles_and_non_motion_blocks_draw_nothing() {
        let only_first = vec![((0.0, 0.0), (1.0, 1.0))];
        for tail in [
            "G81 X5 Y5 Z-1 R1\nX10 Y5\n",
            "G83 X5 Y5 Z-1 R1 Q1\n",
            "G74 X5 Y5 Z-1 R1\n",
            "G76 X5 Y5 Z-1 R1 Q0.1\n",
            "G38.2 X5 Y5\n",
            "G80 X5 Y5\n",
            "G10 L2 P1 X5 Y5\n",
            "G28 X0 Y0\n",
            "G30 X0 Y0\n",
            "G92 X0 Y0\n",
            "G53 X0 Y0\n",
            "G52 X3 Y3\n",
            "G4 X2\n",
        ] {
            let s = feed(&format!("G1 X1 Y1\n{tail}"));
            assert_eq!(s.len(), 1, "{tail}: {s:?}");
            assert_eq!(s, only_first, "{tail}");
        }
    }

    #[test]
    fn a_feed_move_works_again_after_a_cycle_is_cancelled() {
        let s = feed("G81 X5 Y5 Z-1 R1\nG80\nG1 X7 Y5\n");
        assert_eq!(s, vec![((5.0, 5.0), (7.0, 5.0))]);
    }

    #[test]
    fn arcs_outside_the_xy_plane_are_a_chord() {
        let s = feed("G0 X0 Y0\nG18 G2 X10 Y0 I5 K0\n");
        assert_eq!(s, vec![((0.0, 0.0), (10.0, 0.0))]);
        let s = feed("G18\nG17\nG0 X0 Y0\nG2 X10 Y0 I5 J0\n");
        assert!(s.len() > 1);
    }

    fn dot_cells(p: &str) -> Vec<(usize, usize)> {
        let mut v = Vec::new();
        for (y, l) in p.lines().enumerate() {
            for (x, c) in l.chars().enumerate() {
                if c != '\u{2800}' {
                    v.push((x, y));
                }
            }
        }
        v
    }

    #[test]
    fn y_grows_upward_so_a_path_to_y10_is_in_the_top_row() {
        let (_, p) = pair(None, Some("G0 X0 Y0\nG1 X0 Y10\n"));
        let cells = dot_cells(&p);
        assert!(cells.iter().any(|c| c.1 == 0), "{p}");
        assert!(cells.iter().any(|c| c.1 == CELLS.1 - 1), "{p}");
        let (_, p) = pair(None, Some("G0 X0 Y0\nG1 X10 Y0\nG1 X10 Y10\n"));
        // the top row holds only the right-hand end of the path
        let cells = dot_cells(&p);
        let right = cells.iter().map(|c| c.0).max().unwrap();
        assert!(cells.iter().filter(|c| c.1 == 0).all(|c| c.0 >= right - 1));
        assert!(cells.iter().any(|c| c.1 == CELLS.1 - 1 && c.0 < right - 4));
    }

    #[test]
    fn both_sides_share_one_scale_so_a_moved_path_looks_moved() {
        // The after side is the before side shifted by +10 in X. On a shared
        // scale the box is 0..20 wide, so the two plots sit in different halves.
        let (a, b) = pair(
            Some("G0 X0 Y0\nG1 X10 Y0\n"),
            Some("G0 X10 Y0\nG1 X20 Y0\n"),
        );
        let ma = dot_cells(&a).iter().map(|c| c.0).max().unwrap();
        let mb = dot_cells(&b).iter().map(|c| c.0).min().unwrap();
        assert!(
            ma <= CELLS.0 / 2,
            "before should sit in the left half: {ma}"
        );
        assert!(
            mb >= CELLS.0 / 2 - 1,
            "after should sit in the right half: {mb}"
        );
        assert_ne!(a, b);
    }
}
