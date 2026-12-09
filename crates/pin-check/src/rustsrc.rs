//! Reads Rust test files: which changed files are tests, which test functions
//! a change adds or alters, and the cargo test module path of a file. The
//! layout rules are CamCraft's (a `tests/` directory per package, `*_tests.rs`
//! modules in `src/`); the parsing is original design, no outside source.

use std::collections::BTreeMap;
use std::path::Path;

/// The package roots CamCraft's layout gives test files in.
pub const PACKAGE_ROOTS: &[&str] = &["crates", "xtask"];

/// True for a changed file that can hold tests:
/// - `<root>/.../tests/<anything>.rs` (an integration test file), or
/// - `<root>/.../src/` files whose stem is `tests`, `*_test` or `*_tests`
///   (a unit-test module).
pub fn is_test_file(path: &str) -> bool {
    if !path.ends_with(".rs") {
        return false;
    }
    let segs: Vec<&str> = Path::new(path)
        .components()
        .filter_map(|c| c.as_os_str().to_str())
        .collect();
    let rooted = segs.first().is_some_and(|s| PACKAGE_ROOTS.contains(s));
    if !rooted {
        return false;
    }
    if let Some(i) = segs.iter().position(|s| *s == "tests") {
        // A `tests` directory that is not the last segment: integration file.
        return i + 1 < segs.len();
    }
    let stem = Path::new(path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    segs.contains(&"src")
        && (stem == "tests" || stem.ends_with("_test") || stem.ends_with("_tests"))
}

/// True for any changed file under a package's `tests/` directory: the test
/// fixtures (golden programs, refusal records) belong to the PR's test
/// changes too, so they are applied with the test files.
pub fn is_test_data(path: &str) -> bool {
    let segs: Vec<&str> = Path::new(path)
        .components()
        .filter_map(|c| c.as_os_str().to_str())
        .collect();
    let rooted = segs.first().is_some_and(|s| PACKAGE_ROOTS.contains(s));
    rooted
        && segs
            .iter()
            .position(|s| *s == "tests")
            .is_some_and(|i| i + 1 < segs.len())
}

/// The test function names in one Rust source, in file order: a `fn` whose
/// preceding attribute block (up to six lines above) carries a test
/// attribute (`#[test]`, `#[tokio::test]`, ...). An attribute that merely
/// contains `test` (`#[cfg(test)]`) is not one: a `#[cfg(test)] fn helper()`
/// is no test.
pub fn test_fns(source: &str) -> Vec<String> {
    let lines: Vec<&str> = source.lines().collect();
    let mut names = Vec::new();
    let mut attr_seen = false;
    let mut since = 0usize;
    for line in lines.iter() {
        let t = line.trim();
        if t.starts_with("#[") && t.ends_with(']') && is_test_attribute(t) {
            attr_seen = true;
            since = 0;
            continue;
        }
        if attr_seen {
            since += 1;
            if let Some(name) = fn_name(t) {
                names.push(name.to_string());
                attr_seen = false;
                continue;
            }
            if since > 6 || (t.contains('{') && !t.contains("fn")) {
                attr_seen = false;
            }
        }
    }
    names
}

/// True for an attribute line that is a test attribute: its path (the part
/// before any argument or space) is `test` or ends with `::test`
/// (`#[test]`, `#[tokio::test]`). `#[cfg(test)]` is not one.
fn is_test_attribute(line: &str) -> bool {
    let inner = line.trim_start_matches("#[").trim_end_matches(']');
    let path = inner.split(['(', ' ']).next().unwrap_or("");
    path == "test" || path.ends_with("::test")
}

/// The function name of a `fn name(` line, if the line is one.
fn fn_name(trimmed: &str) -> Option<&str> {
    let rest = stripped_fn_prefix(trimmed)?;
    let end = rest.find(['(', ' ', '<']).unwrap_or(rest.len());
    let name = &rest[..end];
    if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '_') {
        None
    } else {
        Some(name)
    }
}

fn stripped_fn_prefix(t: &str) -> Option<&str> {
    let mut rest = t;
    for _ in 0..3 {
        rest = match rest {
            r if r.starts_with("pub ") => &r[4..],
            r if r.starts_with("async ") => &r[6..],
            r if r.starts_with("unsafe ") => &r[7..],
            r if r.starts_with("extern ") => &r[7..],
            r if r.starts_with("const ") => &r[6..],
            _ => break,
        };
    }
    rest.strip_prefix("fn ")
}

/// The body span of each test function: the lines from its `fn` line to the
/// line that closes the function (brace counting). Used to tell an altered
/// test from an untouched one.
pub fn test_spans(source: &str) -> BTreeMap<String, String> {
    let lines: Vec<&str> = source.lines().collect();
    let mut spans = BTreeMap::new();
    for name in test_fns(source) {
        let Some(start) = lines.iter().position(|l| {
            let t = l.trim();
            fn_name(t) == Some(name.as_str())
        }) else {
            continue;
        };
        let mut depth = 0i32;
        let mut opened = false;
        let mut end = lines.len();
        for (i, l) in lines.iter().enumerate().skip(start) {
            for c in l.chars() {
                match c {
                    '{' => {
                        depth += 1;
                        opened = true;
                    }
                    '}' => depth -= 1,
                    _ => {}
                }
            }
            if opened && depth <= 0 {
                end = i + 1;
                break;
            }
        }
        let body: Vec<String> = lines[start..end]
            .iter()
            .map(|l| l.trim_end().to_string())
            .collect();
        spans.insert(name, body.join("\n"));
    }
    spans
}

/// The test functions a change to one file names: the ones the head adds and
/// the ones present in both versions but with a different body. `base` is
/// `None` for a file the change adds (then every test it holds is named).
pub fn named_tests(base: Option<&str>, head: &str) -> Vec<String> {
    let head_names = test_fns(head);
    let Some(base_src) = base else {
        return head_names;
    };
    let base_names: std::collections::BTreeSet<String> = test_fns(base_src).into_iter().collect();
    let base_spans = test_spans(base_src);
    let head_spans = test_spans(head);
    head_names
        .into_iter()
        .filter(|n| {
            !base_names.contains(n)
                || base_spans
                    .get(n)
                    .is_some_and(|b| head_spans.get(n) != Some(b))
        })
        .collect()
}

/// The cargo test module path a test file sits at: the name the test binary
/// prints before the test function. For an integration file it is the path
/// relative to its target root (`tests/script_cycles/bore_cycle.rs` is module
/// `bore_cycle`); for a `src/` test module it is the module path in the lib
/// (`src/verify/reach_tests.rs` is module `verify::reach_tests`,
/// `src/x/tests.rs` is `x::tests`, `src/x/mod.rs` is `x`). A file that is its
/// target's root (`tests/<t>.rs`, `tests/<t>/main.rs`) is None, and so are
/// the crate root files (`src/lib.rs`, `src/main.rs`): their tests carry the
/// bare name (review N3).
pub fn module_path(file: &str) -> Option<String> {
    let segs: Vec<&str> = Path::new(file)
        .components()
        .filter_map(|c| c.as_os_str().to_str())
        .collect();
    if let Some(i) = segs.iter().position(|s| *s == "tests") {
        let rel = &segs[i + 1..];
        if rel.len() < 2 {
            return None; // tests/<t>.rs is the target root itself
        }
        let last = *rel.last()?;
        if last == "main.rs" {
            return None;
        }
        // The path is relative to the target root (the `tests/<target>/` dir).
        let mut parts: Vec<String> = rel[1..rel.len() - 1]
            .iter()
            .map(|s| s.to_string())
            .collect();
        parts.push(last.trim_end_matches(".rs").to_string());
        return Some(parts.join("::"));
    }
    // A `src/` test module: the directories under `src/`, then the file stem.
    let src_at = segs.iter().position(|s| *s == "src")?;
    let rel = &segs[src_at + 1..];
    let last = *rel.last()?;
    // The crate root files carry no module prefix (review N3).
    if last == "lib.rs" || last == "main.rs" {
        return None;
    }
    let mut parts: Vec<String> = rel[..rel.len() - 1].iter().map(|s| s.to_string()).collect();
    // A `mod.rs` takes the name of its directory, not `mod` (review N3).
    let stem = if last == "mod.rs" {
        parts.pop()?
    } else {
        last.trim_end_matches(".rs").to_string()
    };
    parts.push(stem);
    Some(parts.join("::"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_data_under_tests_dirs() {
        assert!(is_test_data("crates/post/tests/golden/bore/tormach.nc"));
        assert!(is_test_data("crates/app/tests/golden/nc/drill_peck.nc"));
        assert!(!is_test_data("crates/post/src/post.rs"));
        assert!(!is_test_data("docs/x/y.nc"));
        assert!(!is_test_data("crates/post/tests"));
    }

    #[test]
    fn test_file_layout_rules() {
        assert!(is_test_file(
            "crates/post/tests/script_cycles/bore_cycle.rs"
        ));
        assert!(is_test_file("crates/post/tests/mach4_feed_decimals.rs"));
        assert!(is_test_file("xtask/tests/docs_images.rs"));
        assert!(is_test_file("crates/sim/src/verify/reach_tests.rs"));
        assert!(is_test_file("crates/ui/src/egui_app/tests.rs"));
        assert!(!is_test_file("crates/app/tests/golden/nc/drill_peck.nc"));
        assert!(!is_test_file("crates/post/src/post.rs"));
        assert!(!is_test_file("docs/tests/thing.rs"));
        assert!(!is_test_file("crates/post/tests/golden"));
    }

    #[test]
    fn finds_test_functions_with_attributes() {
        let src = "\
#[test]
fn one() {
    assert!(true);
}

#[test]
#[should_panic]
fn two_panics() {
    panic!();
}

fn helper() {}

#[tokio::test]
async fn three() {}
";
        assert_eq!(test_fns(src), vec!["one", "two_panics", "three"]);
    }

    #[test]
    fn a_cfg_test_attribute_names_no_test() {
        // `#[cfg(test)]` is no test attribute: a helper under it is not named
        // (it would be reported not-found, a human look, for nothing).
        let src = "#[cfg(test)]\nfn helper() {}\n#[test]\nfn real_test() {}\n";
        assert_eq!(test_fns(src), vec!["real_test"]);
        // A real test still counts when `#[cfg(test)]` sits above `#[test]`.
        let src = "#[cfg(test)]\n#[test]\nfn gated_test() {}\n";
        assert_eq!(test_fns(src), vec!["gated_test"]);
    }

    #[test]
    fn spans_cover_the_whole_function() {
        let src = "#[test]\nfn a() {\n    let x = 1;\n}\n#[test]\nfn b() {\n    if true {\n        x();\n    }\n}\n";
        let spans = test_spans(src);
        assert_eq!(spans.get("a").unwrap(), "fn a() {\n    let x = 1;\n}");
        assert!(spans.get("b").unwrap().ends_with("    }\n}"));
    }

    #[test]
    fn named_tests_are_added_and_altered() {
        let base = "#[test]\nfn kept() {\n    same();\n}\n#[test]\nfn changed() {\n    old();\n}\n";
        let head = "#[test]\nfn kept() {\n    same();\n}\n#[test]\nfn changed() {\n    new();\n}\n#[test]\nfn added() {\n    x();\n}\n";
        assert_eq!(named_tests(Some(base), head), vec!["changed", "added"]);
        assert_eq!(named_tests(None, head), vec!["kept", "changed", "added"]);
        assert!(named_tests(Some(head), head).is_empty());
    }

    #[test]
    fn module_paths_from_target_layout() {
        assert_eq!(
            module_path("crates/post/tests/script_cycles/bore_cycle.rs").as_deref(),
            Some("bore_cycle")
        );
        assert_eq!(module_path("crates/post/tests/script_cycles/main.rs"), None);
        assert_eq!(
            module_path("crates/post/tests/mach4_feed_decimals.rs"),
            None
        );
        assert_eq!(
            module_path("crates/motion/tests/contour2d/sub/deep.rs").as_deref(),
            Some("sub::deep")
        );
        // A `src/` test module carries its module path, so two modules with
        // the same test function name stay apart (the B1 false PIN-02).
        assert_eq!(
            module_path("crates/sim/src/verify/reach_tests.rs").as_deref(),
            Some("verify::reach_tests")
        );
        assert_eq!(
            module_path("crates/ui/src/egui_app/tests.rs").as_deref(),
            Some("egui_app::tests")
        );
        assert_eq!(
            module_path("crates/post/src/tests.rs").as_deref(),
            Some("tests")
        );
        // Review N3: the crate root files carry no prefix; a `mod.rs` takes
        // its directory's name.
        assert_eq!(module_path("crates/demo/src/lib.rs"), None);
        assert_eq!(module_path("crates/demo/src/main.rs"), None);
        assert_eq!(
            module_path("crates/demo/src/x/mod.rs").as_deref(),
            Some("x")
        );
        assert_eq!(
            module_path("crates/demo/src/x/deep/mod.rs").as_deref(),
            Some("x::deep")
        );
    }
}
