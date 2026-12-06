//! Path patterns for the lane's family table: `*` matches within one path
//! segment, `**` matches any number of whole segments (the common glob
//! convention, as in POSIX shell globs plus the `**` extension). Own code.

/// Does a `/`-separated relative path match the pattern?
pub fn matches(pattern: &str, path: &str) -> bool {
    let pat: Vec<&str> = pattern.split('/').collect();
    let segs: Vec<&str> = path.split('/').collect();
    match_segments(&pat, &segs)
}

fn match_segments(pat: &[&str], segs: &[&str]) -> bool {
    match pat.split_first() {
        None => segs.is_empty(),
        Some((&"**", rest)) => (0..=segs.len()).any(|i| match_segments(rest, &segs[i..])),
        Some((p, rest)) => match segs.split_first() {
            Some((s, srest)) => {
                match_segment(p.as_bytes(), s.as_bytes()) && match_segments(rest, srest)
            }
            None => false,
        },
    }
}

fn match_segment(p: &[u8], s: &[u8]) -> bool {
    match p.split_first() {
        None => s.is_empty(),
        Some((b'*', rest)) => (0..=s.len()).any(|i| match_segment(rest, &s[i..])),
        Some((c, rest)) => s.first() == Some(c) && match_segment(rest, &s[1..]),
    }
}

#[cfg(test)]
mod tests {
    use super::matches;

    #[test]
    fn star_stays_in_one_segment() {
        assert!(matches("a/*.nc", "a/x.nc"));
        assert!(matches("a/*/haas_*.nc", "a/inverted/haas_x.nc"));
        assert!(!matches("a/*.nc", "a/b/x.nc"));
        assert!(!matches("a/*.nc", "a/x.ncx"));
        assert!(matches("a/synth_haas.nc", "a/synth_haas.nc"));
        assert!(!matches("a/synth_haas.nc", "a/synth_haas_2.nc"));
    }

    #[test]
    fn double_star_spans_segments() {
        assert!(matches("a/**", "a/x.nc"));
        assert!(matches("a/**", "a/b/c/x.nc"));
        assert!(matches("a/**/x.nc", "a/x.nc"));
        assert!(matches("**/*.nc", "a/b/x.nc"));
        assert!(!matches("a/**", "b/x.nc"));
        assert!(!matches("a/**/y.nc", "a/b/x.nc"));
    }
}
