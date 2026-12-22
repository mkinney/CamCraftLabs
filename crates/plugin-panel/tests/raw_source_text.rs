//! Provenance: our own regression for Rust raw byte/C literal boundaries in catalog checks.
#[allow(dead_code)]
#[path = "code_text/mod.rs"]
mod code_text;

#[test]
fn raw_prefixes_keep_embedded_quotes_and_following_text() {
    for prefix in ["r", "br", "cr"] {
        for hashes in ["", "#", "###"] {
            let content = if hashes.is_empty() {
                "Visible words\nmore words"
            } else {
                "Visible \"quoted\" words\nmore words"
            };
            let source = format!(
                "let a = {prefix}{hashes}\"{content}\"{hashes};\nlet b = \"Next message\";"
            );
            assert_eq!(
                code_text::literals(&source),
                vec![(1, content.to_owned()), (3, "Next message".to_owned())],
                "{source}"
            );
        }
    }
}
