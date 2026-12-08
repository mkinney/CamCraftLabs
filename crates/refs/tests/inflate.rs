// The zlib/deflate decoder of the PDF reader, against streams produced by a public zlib
// implementation (CamCraftLabs#20). The vectors below are test data written by hand with
// `zlib.compress(text, 9)`; no code or data copied from any implementation.
use refs::inflate::{inflate_deflate, inflate_zlib};

/// Streams produced by a public zlib at compression level 9: a short text, a repeated
/// sentence, the bytes 0..255 three times in a row, and a long repeated line.
fn cases() -> Vec<(Vec<u8>, Vec<u8>)> {
    vec![
        (
            b"Hello, PDF world! This is a test of the inflate decoder.".to_vec(),
            unhex(
                "78daf348cdc9c9d7510870715328cf2fca49515408c9c82c5600a2448592d4e21285fc3485928c5485ccbcb49cc492548594d4e4fc94d4223d0010a91316",
            ),
        ),
        (
            "The quick brown fox jumps over the lazy dog. "
                .repeat(40)
                .into_bytes(),
            unhex(
                "78da0bc94855282ccd4cce56482aca2fcf5348cbaf50c82acd2d2856c82f4b2d5228014ae72456552aa4e4a7eb29848c2a1e553caa7854f1a8e251c5c34b3100880a8637",
            ),
        ),
        (
            vec![(0u8..=255).collect::<Vec<u8>>(); 3].concat(),
            unhex(
                "78da6360646266616563e7e0e4e2e6e1e5e3171014121611151397909492969195935750545256515553d7d0d4d2d6d1d5d33730343236313533b7b0b4b2b6b1b5b37770747276717573f7f0f4f2f6f1f5f30f080c0a0e090d0b8f888c8a8e898d8b4f484c4a4e494d4bcfc8cccacec9cdcb2f282c2a2e292d2bafa8acaaaea9adab6f686c6a6e696d6befe8eceaeee9edeb9f3071d2e42953a74d9f3173d6ec3973e7cd5fb070d1e2254b972d5fb172d5ea356bd7addfb071d3e62d5bb76ddfb173d7ee3d7bf7ed3f70f0d0e123478f1d3f71f2d4e93367cf9dbf70f1d2e52b57af5dbf71f3d6ed3b77efdd7ff0f0d1e3274f9f3d7ff1f2d5eb376fdfbdfff0f1d3e72f5fbf7dfff1f3d7ef3f7ffffd6718f5ff88f63f00a0627e90",
            ),
        ),
        (
            "Section 3.2.3 of RFC 1951 describes the decoding algorithm. "
                .repeat(60)
                .into_bytes(),
            unhex(
                "78daedcb410a80201005d0abfc1308262d5a071d204f503ae94029a8f7a7ae11fce55b3c2f61682d7066320ef5c2beadb0cb6c11a587a6a7748c2c9f428d5a128e3bd5a6233f069e979797979797979797979797f7b7f705547e95fd",
            ),
        ),
    ]
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len() / 2)
        .map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).expect("hex digits"))
        .collect()
}

#[test]
fn the_vectors_round_trip() {
    for (want, compressed) in cases() {
        let got = inflate_zlib(&compressed).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(got, want, "wrong output");
    }
}

#[test]
fn a_bad_adler_check_is_refused() {
    let mut stream = cases()[0].1.clone();
    let last = stream.len() - 1;
    stream[last] ^= 0xFF;
    let e = inflate_zlib(&stream).expect_err("a wrong check digit is refused");
    assert!(e.contains("Adler"), "{e}");
}

#[test]
fn a_truncated_stream_is_refused() {
    let stream = cases()[1].1.clone();
    let cut = &stream[..stream.len() / 2];
    assert!(inflate_zlib(cut).is_err(), "a truncated stream is refused");
}

#[test]
fn a_bad_header_is_refused() {
    // Not a deflate method.
    let e = inflate_zlib(&[0x79, 0xda]).expect_err("method 9 is refused");
    assert!(e.contains("compression method"), "{e}");
    // Header check digits do not match.
    let e = inflate_zlib(&[0x78, 0xd9]).expect_err("a broken header is refused");
    assert!(e.contains("check digits"), "{e}");
    // A preset dictionary is not supported (0x78 0x20 is a valid header with FDICT set).
    let e = inflate_zlib(&[0x78, 0x20]).expect_err("a dictionary is refused");
    assert!(e.contains("dictionary"), "{e}");
    // Too short to be a zlib stream at all.
    assert!(inflate_zlib(&[0x78]).is_err());
}

#[test]
fn raw_deflate_without_the_zlib_wrapper() {
    let stream = cases()[0].1.clone();
    let bare = &stream[2..stream.len() - 4];
    let got = inflate_deflate(bare).expect("bare deflate decodes");
    assert_eq!(got, cases()[0].0);
}
