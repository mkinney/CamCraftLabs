//! The bot keeps no attachment: no source file of the crate may create a file, a directory or
//! a temporary path. A change that adds one fails here and must say why in its decision file.
//! The behaviour test (a clean temporary directory after real commands) is in
//! `tests/attachments.rs`.

const FORBIDDEN: [&str; 9] = [
    "fs::write",
    "File::create",
    "File::options",
    "OpenOptions",
    "create_dir",
    "temp_dir",
    "tempfile",
    "fs::copy",
    "fs::rename",
];

#[test]
fn no_source_file_writes_to_disk() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut checked = 0;
    for entry in std::fs::read_dir(&dir).expect("src dir") {
        let path = entry.expect("entry").path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        // Test files may write; the product code may not.
        if !name.ends_with(".rs") || name.ends_with("tests.rs") || name == "tests.rs" {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("read");
        for word in FORBIDDEN {
            assert!(
                !text.contains(word),
                "{name} uses `{word}`: the bot keeps no file"
            );
        }
        checked += 1;
    }
    assert!(checked >= 10, "the scan found only {checked} source files");
}
