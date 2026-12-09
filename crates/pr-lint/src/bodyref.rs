//! The reading of issue numbers out of a pull request body: the `Fixes #N`
//! and `Refs #N` lines the repo's convention requires (CamCraftLabs#114).
//! Original design; the keywords are GitHub's own closing-issue words.

/// The issue numbers the body names after `Fixes` or `Refs` (in any case, with
/// any spaces between the word and the `#`), in order of appearance, without
/// repeats.
pub fn body_refs(body: &str) -> Vec<u64> {
    let b = body.as_bytes();
    let mut out: Vec<u64> = Vec::new();
    for (i, c) in b.iter().enumerate() {
        if *c != b'#' {
            continue;
        }
        let Some(n) = ref_before_hash(b, i) else {
            continue;
        };
        if !out.contains(&n) {
            out.push(n);
        }
    }
    out
}

/// The number after the `#` at `hash`, when the word before it (over spaces)
/// is `Fixes` or `Refs`, at a word boundary.
fn ref_before_hash(b: &[u8], hash: usize) -> Option<u64> {
    let mut j = hash;
    while j > 0 && b[j - 1].is_ascii_whitespace() {
        j -= 1;
    }
    let kw = if j >= 4 && b[j - 4..j].eq_ignore_ascii_case(b"refs") {
        4
    } else if j >= 5 && b[j - 5..j].eq_ignore_ascii_case(b"fixes") {
        5
    } else {
        return None;
    };
    let before = j - kw;
    if before > 0 && (b[before - 1].is_ascii_alphanumeric() || b[before - 1] == b'_') {
        return None;
    }
    let mut k = hash + 1;
    let mut num = 0u64;
    let mut any = false;
    while k < b.len() && b[k].is_ascii_digit() {
        num = num
            .saturating_mul(10)
            .saturating_add(u64::from(b[k] - b'0'));
        any = true;
        k += 1;
    }
    if any { Some(num) } else { None }
}
