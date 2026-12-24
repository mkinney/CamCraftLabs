//! Tests of the command line of a variable. Provenance: our own tests.

use super::words;

#[test]
fn a_program_path_with_spaces_is_one_word() {
    let exe = r"C:\Program Files\SolidCraft\solidcraft-cli.exe";
    assert_eq!(words(&format!(" {exe} "), |p| p == exe), [exe]);
    assert_eq!(
        words(&format!(r#""{exe}" --quiet"#), |_| false),
        [exe, "--quiet"]
    );
    assert_eq!(
        words(
            r#"python "C:\Users\First Last\read_step.py" --x="a b""#,
            |_| false
        ),
        ["python", r"C:\Users\First Last\read_step.py", "--x=a b"]
    );
}

#[test]
fn a_line_without_quotes_is_split_on_spaces_as_before() {
    assert_eq!(
        words("sh /a/stub.sh  /b/it's.step", |_| false),
        ["sh", "/a/stub.sh", "/b/it's.step"]
    );
    assert_eq!(words(r#"p """#, |_| false), ["p", ""]);
    assert!(words("  ", |_| false).is_empty());
}
