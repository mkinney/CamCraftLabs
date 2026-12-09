//! Tests of the forbidden-pattern scan and of the test-region reader.
//! Original design.

use super::*;

#[test]
fn tokens_match_only_the_forbidden_calls() {
    assert_eq!(tokens_in("let x = v.unwrap();"), ["unwrap() call"]);
    assert_eq!(tokens_in("v.expect(\"m\")"), ["expect() call"]);
    assert_eq!(tokens_in("panic!(\"x\")"), ["panic macro call"]);
    assert_eq!(tokens_in("#[allow(clippy::x)]"), ["allow attribute"]);
    assert_eq!(tokens_in("#![allow(clippy::x)]"), ["inner allow attribute"]);
    assert_eq!(tokens_in("core::panic!(\"x\")"), ["panic macro call"]);
    // Not the forbidden calls.
    assert!(tokens_in("v.unwrap_or(0)").is_empty());
    assert!(tokens_in("v.unwrap_or_default()").is_empty());
    assert!(tokens_in("v.unwrap_or_else(|e| e)").is_empty());
    assert!(tokens_in("let e = expecting(v);").is_empty());
    assert!(tokens_in("v.expect_err()").is_empty());
    assert!(tokens_in("panicky(v)").is_empty());
    assert!(tokens_in("let s = \"unwrap()\";").is_empty());
    assert!(tokens_in("plain words only").is_empty());
}

#[test]
fn names_are_the_patterns_as_written() {
    assert_eq!(
        names(),
        [
            "unwrap() call",
            "expect() call",
            "panic macro call",
            "allow attribute",
            "inner allow attribute"
        ]
    );
}

const SRC: &str = "\
pub fn code() -> i32 {
    1
}

/* a block comment
   #[cfg(test)]
*/
// #[cfg(test)]
/// #[test]
pub fn real() -> i32 {
    2
}

#[cfg(test)]
mod tests {
    #[test]
    fn t() {
        let s = \"{ #[cfg(test)] }\";
        let r = r#\"{ \"a\": 1 }\"#;
        assert_eq!(s.len() + r.len(), 2);
    }
}
";

#[test]
fn test_spans_cover_only_the_test_items() {
    let spans = test_spans(SRC);
    // The `#[cfg(test)] mod tests` runs from its attribute (line 14) to its
    // closing brace (line 22) of SRC.
    assert!(spans.contains(&(14, 22)), "{spans:?}");
    // The inner `#[test]` fn is covered too.
    assert!(spans.iter().any(|(s, e)| *s >= 16 && *e <= 21), "{spans:?}");
    // Code above the module is not a test region.
    assert!(!spans.iter().any(|(s, _)| *s <= 8), "{spans:?}");
}

#[test]
fn attributes_in_comments_and_strings_are_not_test_markers() {
    let content = "\
// #[cfg(test)]
/* #[test] */
let s = \"#[cfg(test)]\";
pub fn a() {}
";
    assert!(test_spans(content).is_empty());
}

#[test]
fn attribute_and_item_on_one_line_is_a_span() {
    let content = "\
#[cfg(test)] mod inline {
    #[test]
    fn t() {}
}
";
    let spans = test_spans(content);
    assert!(spans.contains(&(1, 4)), "{spans:?}");
    assert!(spans.contains(&(2, 3)), "{spans:?}");
}

#[test]
fn module_declaration_without_a_body_spans_its_line_only() {
    let content = "\
#[cfg(test)]
mod tests;
pub fn a() {}
";
    // The body sits in tests.rs, which the path rule skips; the span here is
    // only the declaration, and it must not swallow the code below.
    assert_eq!(test_spans(content), vec![(1, 2)]);
}

#[test]
fn raw_strings_and_block_comments_cannot_fake_braces() {
    let content = "\
#[cfg(test)]
mod tests {
    #[test]
    fn t() {
        let r = r#\"}\"#;
        /* } */
        assert!(true || r.len() > 0);
    }
}
pub fn after() {}
";
    let spans = test_spans(content);
    // The module runs from its attribute (line 1) to its closing brace
    // (line 9); the inner test fn is (3, 8).
    assert_eq!(spans, vec![(1, 9), (3, 8)]);
    // The line after the module is not inside it.
    assert!(!spans.iter().any(|(s, e)| *s <= 10 && 10 <= *e));
}

/// A test module that holds a plain string over several lines, with a brace
/// inside it, followed by non-test code (the finrev144-1 BLOCKER seed).
const MULTILINE_IN_TEST: &str = "\
#[cfg(test)]
mod tests {
    const S: &str = \"
{
\";
}
pub fn after() -> i32 {
    v.unwrap()
}
";

#[test]
fn a_brace_in_a_multi_line_string_does_not_stretch_the_test_span() {
    // The module runs from line 1 to its closing brace on line 6; the code
    // after it (lines 7 to 9) is not test code.
    assert_eq!(test_spans(MULTILINE_IN_TEST), vec![(1, 6)]);
}

#[test]
fn a_test_attribute_in_a_multi_line_string_is_not_a_test_marker() {
    let content = "\
pub const S: &str = \"
#[test]
\";
pub fn after() -> i32 {
    v.unwrap()
}
";
    assert!(test_spans(content).is_empty(), "{:?}", test_spans(content));
}

#[test]
fn a_string_line_ending_in_a_backslash_closes_on_the_next_line() {
    // A backslash at the end of a line escapes the line break, not the quote
    // that starts the next line.
    let content = concat!(
        "#[cfg(test)]\n",
        "mod tests {\n",
        "    const S: &str = \"a\\\n",
        "\";\n",
        "}\n",
        "pub fn after() {}\n",
    );
    assert_eq!(test_spans(content), vec![(1, 5)]);
}

#[test]
fn forbidden_call_after_a_multi_line_string_in_tests_is_found() {
    use crate::diff::AddedLine;
    use crate::file_checks::forbidden_api;
    use crate::{FileChange, Status};

    let f = FileChange {
        status: Status::Added,
        old_path: None,
        new_path: Some("src/a.rs".to_string()),
        added: MULTILINE_IN_TEST
            .lines()
            .enumerate()
            .map(|(i, t)| AddedLine {
                line: i + 1,
                text: t.to_string(),
            })
            .collect(),
        max_new_line: MULTILINE_IN_TEST.lines().count(),
        content: Some(MULTILINE_IN_TEST.to_string()),
    };
    let (found, skipped) = forbidden_api(&[f]);
    assert_eq!(skipped, 0);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].location.line, Some(8));
}
