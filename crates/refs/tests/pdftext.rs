// Tests for the PDF content-stream text extractor: a lone sign or dot token is a broken number,
// and the extractor must skip it and end, never spin on it (CamCraftLabs#20 review B1). The
// content streams below are our own; no document text.
use std::collections::BTreeMap;

use refs::pdftext::text_of_stream;

#[test]
fn a_lone_sign_or_dot_token_terminates() {
    let fonts = BTreeMap::new();
    for content in [
        b"BT - Tj ET".as_slice(),
        b"BT + Tj ET",
        b"BT . Tj ET",
        b"BT .. Tj ET",
        b"BT - - - Tj ET",
        b"BT 1 . 2 Tj ET",
        b"BT [(x) - ] TJ ET",
        b"BT [(x) + ] TJ ET",
        b"BT [(x) . ] TJ ET",
        b"BT [(x) .. ] TJ ET",
        b"BT [(x) - - ] TJ ET",
    ] {
        let _ = text_of_stream(content, &fonts);
    }
}

#[test]
fn text_around_a_broken_token_is_still_shown() {
    let fonts = BTreeMap::new();
    assert_eq!(text_of_stream(b"BT (hi) - Tj ET", &fonts), "hi");
    assert_eq!(text_of_stream(b"BT (hi) + Tj ET", &fonts), "hi");
    assert_eq!(text_of_stream(b"BT [(hi) - ] TJ ET", &fonts), "hi");
    assert_eq!(text_of_stream(b"BT [(hi) . ] TJ ET", &fonts), "hi");
}
