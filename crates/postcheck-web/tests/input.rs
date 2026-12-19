//! The input area: it refuses more than the page's size limit before it takes memory, it splits the
//! three parts where the caller says, and the page's limit is the module's (CamCraftLabs#663).

use postcheck_web::abi;

/// The last answer, `len` bytes long.
fn output(len: usize) -> String {
    // SAFETY: output_ptr and len are the answer that the call before has just set.
    let out = unsafe { std::slice::from_raw_parts(abi::output_ptr(), len) };
    String::from_utf8(out.to_vec()).expect("UTF-8")
}

/// Writes `parts` one after the other and checks with their lengths, as web/glue.js does.
fn check(parts: [&[u8]; 3]) -> String {
    let all = parts.concat();
    let at = abi::input_buffer(all.len()).cast_mut();
    assert!(!at.is_null());
    // SAFETY: the area at `at` is `all.len()` bytes long, and nothing else holds it.
    unsafe { std::ptr::copy_nonoverlapping(all.as_ptr(), at, all.len()) };
    output(abi::check(parts[0].len(), parts[1].len(), parts[2].len()))
}

#[test]
fn an_input_over_the_limit_is_refused_before_memory_is_taken() {
    assert!(!abi::input_buffer(16).is_null());
    // usize::MAX cannot be allocated: without the check before the resize this call panics.
    for len in [abi::MAX_INPUT_BYTES + 1, usize::MAX] {
        assert!(abi::input_buffer(len).is_null(), "{len}");
        // The area is empty, so a caller that goes on gets an error, not the bytes from before.
        assert!(output(abi::check(0, 0, 16)).contains("not the size"));
    }
    assert!(!abi::input_buffer(abi::MAX_INPUT_BYTES).is_null());
}

#[test]
fn lengths_that_overflow_or_pass_the_end_are_refused() {
    assert!(!abi::input_buffer(8).is_null());
    for (c, l, p) in [
        (usize::MAX, 1, 0),
        (1, usize::MAX, 0),
        (1, 1, usize::MAX),
        (4, 4, 1),
    ] {
        assert!(output(abi::check(c, l, p)).contains("not the size"));
    }
}

#[test]
fn the_three_parts_reach_the_checker_apart() {
    let limits = br#"{"units":"in","source":"s","x":[-1,1]}"#;
    let program = b"G20 G17 G90 G54\nG0 X5\n";
    let with = check([b"linuxcnc", limits, program]);
    assert!(
        with.contains("\"ok\":true") && with.contains("soft limits"),
        "{with}"
    );
    let without = check([b"linuxcnc", b"", program]);
    assert!(
        without.contains("\"ok\":true") && !without.contains("soft limits"),
        "{without}"
    );
    assert!(check([b"linuxcnc", b"", b"G0 X1 (\xff)\n"]).contains("not UTF-8"));
}

#[test]
fn the_page_has_the_same_limit_as_the_module() {
    const MB: usize = 1024 * 1024;
    let want = format!(
        "export const MAX_FILE_MB = {};",
        abi::MAX_PROGRAM_BYTES / MB
    );
    assert_eq!(abi::MAX_PROGRAM_BYTES % MB, 0);
    assert!(include_str!("../web/files.js").contains(&want), "{want}");
}
