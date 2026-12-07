//! Line diff of two program texts (CamCraftLabs#31). Our own small LCS diff
//! (the textbook dynamic-programming algorithm, CLRS ch. 15.4); no GPL diff code.

/// One line of a diff.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Op<'a> {
    Keep(&'a str),
    Del(&'a str),
    Add(&'a str),
}

/// Largest table the LCS may fill; a bigger changed middle is shown as a
/// full replacement (still correct, only not minimal).
const MAX_CELLS: usize = 4_000_000;

/// The line operations that turn `old` into `new`.
pub fn diff<'a>(old: &'a str, new: &'a str) -> Vec<Op<'a>> {
    let a: Vec<&str> = old.lines().collect();
    let b: Vec<&str> = new.lines().collect();
    let pre = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let suf = a[pre..]
        .iter()
        .rev()
        .zip(b[pre..].iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    let (ma, mb) = (&a[pre..a.len() - suf], &b[pre..b.len() - suf]);
    let mut out: Vec<Op> = a[..pre].iter().map(|l| Op::Keep(l)).collect();
    out.extend(middle(ma, mb));
    out.extend(a[a.len() - suf..].iter().map(|l| Op::Keep(l)));
    out
}

fn middle<'a>(a: &[&'a str], b: &[&'a str]) -> Vec<Op<'a>> {
    if a.is_empty() || b.is_empty() || (a.len() + 1) * (b.len() + 1) > MAX_CELLS {
        let mut v: Vec<Op> = a.iter().map(|l| Op::Del(l)).collect();
        v.extend(b.iter().map(|l| Op::Add(l)));
        return v;
    }
    let w = b.len() + 1;
    let mut t = vec![0u32; (a.len() + 1) * w];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            t[i * w + j] = if a[i] == b[j] {
                t[(i + 1) * w + j + 1] + 1
            } else {
                t[(i + 1) * w + j].max(t[i * w + j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    let mut out = Vec::new();
    while i < a.len() && j < b.len() {
        if a[i] == b[j] {
            out.push(Op::Keep(a[i]));
            i += 1;
            j += 1;
        } else if t[(i + 1) * w + j] >= t[i * w + j + 1] {
            out.push(Op::Del(a[i]));
            i += 1;
        } else {
            out.push(Op::Add(b[j]));
            j += 1;
        }
    }
    out.extend(a[i..].iter().map(|l| Op::Del(l)));
    out.extend(b[j..].iter().map(|l| Op::Add(l)));
    out
}

/// Lines added and lines removed.
pub fn size(ops: &[Op]) -> (usize, usize) {
    let add = ops.iter().filter(|o| matches!(o, Op::Add(_))).count();
    let del = ops.iter().filter(|o| matches!(o, Op::Del(_))).count();
    (add, del)
}

/// A unified-style text with `context` lines around each change.
pub fn render(ops: &[Op], context: usize) -> String {
    let mut show = vec![false; ops.len()];
    for (i, o) in ops.iter().enumerate() {
        if !matches!(o, Op::Keep(_)) {
            let lo = i.saturating_sub(context);
            let hi = (i + context + 1).min(ops.len());
            show[lo..hi].iter_mut().for_each(|s| *s = true);
        }
    }
    let mut out = String::new();
    let mut gap = false;
    for (o, s) in ops.iter().zip(&show) {
        if !s {
            gap = true;
            continue;
        }
        if gap {
            out.push_str("@@\n");
            gap = false;
        }
        let (c, l) = match o {
            Op::Keep(l) => (' ', l),
            Op::Del(l) => ('-', l),
            Op::Add(l) => ('+', l),
        };
        out.push(c);
        out.push_str(l);
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_has_no_change() {
        let ops = diff("G0 X1\nG1 Y2\n", "G0 X1\nG1 Y2\n");
        assert_eq!(size(&ops), (0, 0));
    }

    #[test]
    fn one_line_changed_is_one_add_one_del() {
        let ops = diff("a\nb\nc\n", "a\nB\nc\n");
        assert_eq!(size(&ops), (1, 1));
        assert_eq!(render(&ops, 1), " a\n-b\n+B\n c\n");
    }

    #[test]
    fn insert_in_the_middle() {
        let ops = diff("a\nc\nd\n", "a\nb\nc\nd\n");
        assert_eq!(size(&ops), (1, 0));
    }

    #[test]
    fn distant_changes_get_a_hunk_marker() {
        let old = "1\n2\n3\n4\n5\n6\n7\n8\n";
        let new = "X\n2\n3\n4\n5\n6\n7\nY\n";
        let r = render(&diff(old, new), 1);
        assert!(r.contains("@@\n"), "{r}");
        assert_eq!(size(&diff(old, new)), (2, 2));
    }

    #[test]
    fn empty_old_is_all_added() {
        assert_eq!(size(&diff("", "a\nb\n")), (2, 0));
    }
}
