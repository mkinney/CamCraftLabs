//! The input area refuses more than the page's size limit before it takes memory, and the page's
//! limit is the reader's (CamCraftLabs#379).

use machinability_web::{abi, step};

/// The last answer, `len` bytes long.
fn output(len: usize) -> String {
    // SAFETY: output_ptr and len are the answer that the call before has just set.
    let out = unsafe { std::slice::from_raw_parts(abi::output_ptr(), len) };
    String::from_utf8(out.to_vec()).expect("UTF-8")
}

#[test]
fn an_input_over_the_limit_is_refused_before_memory_is_taken() {
    assert!(!abi::input_buffer(16).is_null());
    // usize::MAX cannot be allocated: without the check before the resize this call panics.
    for len in [abi::MAX_INPUT_BYTES + 1, usize::MAX] {
        assert!(abi::input_buffer(len).is_null(), "{len}");
        // The area is empty, so a caller that goes on gets an error, not the bytes from before.
        let n = abi::analyze(0, 0, 16);
        assert!(output(n).contains("not the size"));
    }
    // A file of exactly the limit has room with its name and options, and the area works again.
    assert!(!abi::input_buffer(step::MAX_STEP_BYTES + 1024).is_null());
    assert!(!abi::input_buffer(abi::MAX_INPUT_BYTES).is_null());
}

#[test]
fn the_page_has_the_same_limit_as_the_reader() {
    let want = format!(
        "export const MAX_FILE_MB = {};",
        step::MAX_STEP_BYTES / (1024 * 1024)
    );
    assert_eq!(step::MAX_STEP_BYTES % (1024 * 1024), 0);
    assert!(include_str!("../web/files.js").contains(&want), "{want}");
}
