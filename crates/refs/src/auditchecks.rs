// The clean-room and private-data checks of the refs audit: the vendor terms, the probing macro
// patterns and the private-data patterns of the ncfacts audit, written out as plain scanners
// (no regex engine); CamCraftLabs#20. Our own patterns, from the AGENTS.md rules. No code copied.

/// Clean-room terms and patterns, from the AGENTS.md rules: no vendor CAM product, no probing
/// macro code, no post-processor files.
const CLEANROOM_TERMS: &[(&str, &str)] = &[
    ("renishaw", "the probing vendor Renishaw"),
    ("inspection plus", "the Renishaw inspection macro package"),
    ("inspection-plus", "the Renishaw inspection macro package"),
    ("probe macro", "a probing macro"),
    ("probe macros", "a probing macro"),
    ("probing macro", "a probing macro"),
    ("probing macros", "a probing macro"),
    ("probe-macro", "a probing macro"),
    ("probing-macro", "a probing macro"),
    ("macro probe", "a probing macro"),
    ("macro probing", "a probing macro"),
    ("macro-probe", "a probing macro"),
    ("macro-probing", "a probing macro"),
    ("autodesk", "an Autodesk CAM product"),
    ("fusion 360", "an Autodesk CAM product"),
    ("fusion360", "an Autodesk CAM product"),
    ("fusion-360", "an Autodesk CAM product"),
    ("fusion_360", "an Autodesk CAM product"),
    ("hsm works", "an Autodesk CAM product"),
    ("hsmworks", "an Autodesk CAM product"),
    ("hsm-works", "an Autodesk CAM product"),
    ("inventor cam", "an Autodesk CAM product"),
    ("feature cam", "an Autodesk CAM product"),
    ("power mill", "an Autodesk CAM product"),
    ("powermill", "an Autodesk CAM product"),
    ("master cam", "another vendor's CAM product"),
    ("mastercam", "another vendor's CAM product"),
    ("solid cam", "another vendor's CAM product"),
    ("solidcam", "another vendor's CAM product"),
    ("gibbs cam", "another vendor's CAM product"),
    ("gibbscam", "another vendor's CAM product"),
    ("hyper mill", "another vendor's CAM product"),
    ("hypermill", "another vendor's CAM product"),
    ("esprit", "another vendor's CAM product"),
    ("nx cam", "another vendor's CAM product"),
];

pub(crate) fn cleanroom_reasons(line: &str) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    // The text forms a PDF extraction leaves are folded first, so a soft hyphen or a zero-width
    // character cannot hide a term; full NFKC stays a recorded gap
    // (docs/decisions/20-pdf-import-and-audit.md).
    let line = fold_pdf_text(line);
    for (term, why) in CLEANROOM_TERMS {
        if contains_term_ci(&line, term) && !out.contains(why) {
            out.push(why);
        }
    }
    if has_vendor_macro_call(&line)
        && !out.contains(&"a call to a vendor macro program number (O9000-O9999)")
    {
        out.push("a call to a vendor macro program number (O9000-O9999)");
    }
    if has_post_file(&line) && !out.contains(&"a CAM post-processor file") {
        out.push("a CAM post-processor file");
    }
    out
}

/// The text forms a PDF extraction leaves where the terms are plain ASCII: soft hyphens and
/// zero-width characters out, curly quotes and Unicode hyphens folded to their ASCII forms,
/// the forms the ncfacts audit folds for its word checks.
fn fold_pdf_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\u{ad}' | '\u{200b}' | '\u{200c}' | '\u{200d}' | '\u{2060}' | '\u{feff}' => {}
            '\u{2018}' | '\u{2019}' | '\u{201b}' | '\u{2032}' | '\u{bc}' => out.push('\''),
            '\u{2010}' | '\u{2011}' => out.push('-'),
            _ => out.push(c),
        }
    }
    out
}

/// A term at a word boundary, in any case: the neighbouring characters are not letters or digits.
/// A hyphen counts as a space on both sides, and a run of spaces is one space, so
/// `probe  macro` matches as `probe macro` does (the ncfacts audit's `[ -]+`).
fn contains_term_ci(haystack: &str, term: &str) -> bool {
    let h = fold_ci(haystack);
    let t = fold_ci(term);
    if t.is_empty() || t.len() > h.len() {
        return false;
    }
    h.windows(t.len()).enumerate().any(|(i, w)| {
        w == t.as_slice()
            && (i == 0 || !h[i - 1].is_alphanumeric())
            && (i + t.len() >= h.len() || !h[i + t.len()].is_alphanumeric())
    })
}

/// Lower-cased, with every hyphen a space and every run of spaces one space.
fn fold_ci(s: &str) -> Vec<char> {
    let mut out: Vec<char> = Vec::with_capacity(s.len());
    for c in s.chars().flat_map(char::to_lowercase) {
        let c = if c == '-' { ' ' } else { c };
        if c == ' ' && out.last() == Some(&' ') {
            continue;
        }
        out.push(c);
    }
    out
}

/// `G65` then `P`, then optional zeros, a 9 and three more digits: a vendor macro program call.
fn has_vendor_macro_call(line: &str) -> bool {
    let chars: Vec<char> = line.chars().collect();
    for i in 0..chars.len().saturating_sub(2) {
        if !matches!(chars[i], 'G' | 'g') || chars[i + 1] != '6' || chars[i + 2] != '5' {
            continue;
        }
        if i > 0 && chars[i - 1].is_alphanumeric() {
            continue;
        }
        let mut j = i + 3;
        while j < chars.len() && chars[j].is_whitespace() {
            j += 1;
        }
        if j >= chars.len() || !matches!(chars[j], 'P' | 'p') {
            continue;
        }
        j += 1;
        while j < chars.len() && chars[j] == '0' {
            j += 1;
        }
        if j < chars.len() && chars[j] == '9' {
            j += 1;
            let mut digits = 0;
            while j < chars.len() && chars[j].is_ascii_digit() {
                j += 1;
                digits += 1;
            }
            if digits == 3 && (j >= chars.len() || !chars[j].is_alphanumeric()) {
                return true;
            }
        }
    }
    false
}

/// A `.cps` or `.pst` file name: a CAM post-processor file.
fn has_post_file(line: &str) -> bool {
    let lower = line.to_lowercase();
    for ext in [".cps", ".pst"] {
        let mut from = 0;
        while let Some(p) = lower[from..].find(ext) {
            let p = from + p;
            if p + ext.len() >= lower.len()
                || !lower.as_bytes()[p + ext.len()].is_ascii_alphanumeric()
            {
                return true;
            }
            from = p + 1;
        }
    }
    false
}

/// Private data: e-mail addresses, home directory paths, private addresses and hosts, and
/// key-like tokens, as in the ncfacts audit.
pub(crate) fn private_reasons(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(e) = find_email(line) {
        out.push(format!("an e-mail address ({e})"));
    }
    if let Some(p) = find_home_path(line) {
        out.push(format!("a home directory path ({p})"));
    }
    if let Some(ip) = find_private_ip(line) {
        out.push(format!("a private IP address ({ip})"));
    }
    if let Some(h) = find_private_host(line) {
        out.push(format!("a private host name ({h})"));
    }
    if let Some(k) = find_key_token(line) {
        out.push(format!("a key or token ({k})"));
    }
    out
}

fn find_email(line: &str) -> Option<String> {
    let chars: Vec<char> = line.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        if c != '@' {
            continue;
        }
        let mut l = i;
        while l > 0 && is_local_char(chars[l - 1]) {
            l -= 1;
        }
        let mut r = i + 1;
        let mut dots = 0;
        while r < chars.len() && is_domain_char(chars[r]) {
            if chars[r] == '.' {
                dots += 1;
            }
            r += 1;
        }
        if dots >= 1 {
            let email: String = chars[l..r].iter().collect();
            if email.len() >= 5 {
                return Some(email);
            }
        }
    }
    None
}

fn is_local_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '%' | '+' | '-')
}

fn is_domain_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '.' || c == '-'
}

fn find_home_path(line: &str) -> Option<String> {
    for prefix in ["/Users/", "/home/"] {
        if let Some(p) = line.find(prefix) {
            let rest: String = line[p..]
                .chars()
                .take_while(|c| !c.is_whitespace() && *c != '"')
                .collect();
            if rest.len() > prefix.len() {
                return Some(rest);
            }
        }
    }
    if let Some(p) = line.find("~/") {
        let rest: String = line[p..]
            .chars()
            .take_while(|c| !c.is_whitespace() && *c != '"')
            .collect();
        return Some(rest);
    }
    if let Some(p) = line.find("file://") {
        let rest: String = line[p..]
            .chars()
            .take_while(|c| !c.is_whitespace() && *c != '"')
            .collect();
        return Some(rest);
    }
    let chars: Vec<char> = line.chars().collect();
    for i in 0..chars.len().saturating_sub(7) {
        if chars[i].is_ascii_alphabetic()
            && chars[i + 1] == ':'
            && (chars[i + 2] == '\\' || chars[i + 2] == '/')
            // The index is a char index: compare chars, not a byte slice of the line.
            && chars[i + 3..]
                .iter()
                .take(5)
                .map(char::to_ascii_lowercase)
                .eq("users".chars())
        {
            return Some(chars[i..(i + 12).min(chars.len())].iter().collect());
        }
    }
    None
}

fn find_private_ip(line: &str) -> Option<String> {
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].is_ascii_digit() || (i > 0 && chars[i - 1].is_ascii_alphanumeric()) {
            i += 1;
            continue;
        }
        let mut octets = Vec::new();
        let mut j = i;
        let mut ok = true;
        for _ in 0..4 {
            let mut v = 0u32;
            let mut n = 0;
            while j < chars.len() && chars[j].is_ascii_digit() {
                if n == 3 {
                    ok = false;
                    break;
                }
                v = v * 10 + chars[j].to_digit(10).unwrap_or(0);
                n += 1;
                j += 1;
            }
            if !ok || n == 0 || v > 255 {
                ok = false;
                break;
            }
            octets.push(v);
            if j < chars.len() && chars[j] == '.' {
                j += 1;
            } else {
                break;
            }
        }
        if ok
            && octets.len() == 4
            && (octets[0] == 10
                || (octets[0] == 192 && octets[1] == 168)
                || (octets[0] == 172 && (16..=31).contains(&octets[1])))
            && (j >= chars.len() || !chars[j].is_ascii_alphanumeric())
        {
            return Some(
                octets
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join("."),
            );
        }
        i += 1;
    }
    None
}

fn find_private_host(line: &str) -> Option<String> {
    // Char indices, so non-ASCII text before the host name cannot shift the finding.
    let chars: Vec<char> = line.chars().collect();
    for suffix in [".local", ".lan", ".internal", ".home.arpa"] {
        let suf: Vec<char> = suffix.chars().collect();
        let mut from = 0;
        while let Some(k) = chars[from..].windows(suf.len()).position(|w| {
            w.iter()
                .zip(&suf)
                .all(|(a, b)| a.to_ascii_lowercase() == *b)
        }) {
            let p = from + k;
            let end = p + suf.len();
            let tail_ok = end >= chars.len() || !chars[end].is_ascii_alphanumeric();
            let mut start = p;
            while start > 0
                && (chars[start - 1].is_ascii_alphanumeric()
                    || chars[start - 1] == '.'
                    || chars[start - 1] == '-')
            {
                start -= 1;
            }
            if tail_ok && start < p {
                let host: String = chars[start..end].iter().collect();
                return Some(host);
            }
            from = p + 1;
        }
    }
    None
}

fn find_key_token(line: &str) -> Option<String> {
    let chars: Vec<char> = line.chars().collect();
    for i in 0..chars.len() {
        if i > 0 && chars[i - 1].is_ascii_alphanumeric() {
            continue;
        }
        if at(&chars, i, "sk-") && run_of(&chars, i + 3, 16, is_key_char) {
            return Some(take(&chars, i, 19));
        }
        for prefix in ["ghp_", "gho_", "ghu_", "ghs_", "ghr_"] {
            if at(&chars, i, prefix) && run_of(&chars, i + 4, 20, is_token_char) {
                return Some(take(&chars, i, 24));
            }
        }
        if at(&chars, i, "github_pat_") && run_of(&chars, i + 11, 20, is_token_char) {
            return Some(take(&chars, i, 31));
        }
        if at(&chars, i, "AKIA") && run_of(&chars, i + 4, 16, is_upper_char) {
            return Some(take(&chars, i, 20));
        }
        if at(&chars, i, "xox")
            && chars
                .get(i + 3)
                .is_some_and(|c| matches!(c, 'a' | 'b' | 'p' | 'r' | 's'))
            && chars.get(i + 4) == Some(&'-')
            && run_of(&chars, i + 5, 10, is_token_char)
        {
            return Some(take(&chars, i, 15));
        }
        if contains_chars(&chars, i, "PRIVATE KEY-----") {
            return Some("a private key block".into());
        }
    }
    None
}

/// True when the characters at `i` on spell `s`.
fn at(chars: &[char], i: usize, s: &str) -> bool {
    s.chars()
        .enumerate()
        .all(|(k, c)| chars.get(i + k) == Some(&c))
}

/// True when `s` occurs in the characters at `i` on.
fn contains_chars(chars: &[char], i: usize, s: &str) -> bool {
    (i..chars.len()).any(|k| at(chars, k, s))
}

/// Up to `n` characters from `i` on, as a string.
fn take(chars: &[char], i: usize, n: usize) -> String {
    chars[i..(i + n).min(chars.len())].iter().collect()
}

fn is_key_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

fn is_token_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn is_upper_char(c: char) -> bool {
    c.is_ascii_uppercase() || c.is_ascii_digit()
}

/// True when at least `n` characters from `start` on are in the set.
fn run_of(chars: &[char], start: usize, n: usize, set: fn(char) -> bool) -> bool {
    (start..start + n).all(|k| chars.get(k).is_some_and(|&c| set(c)))
}
