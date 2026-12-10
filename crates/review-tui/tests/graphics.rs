//! Inline images (CamCraftLabs#182): the escape bytes of each protocol for a
//! small synthetic PNG, and the detection from the environment.

use review_card::image::encode_gray;
use review_tui::graphics::{KITTY_CHUNK, Protocol, base64, clear, detect, escape, place};

/// A 2 x 1 greyscale PNG (one black, one white pixel): 71 bytes. Its base64
/// was computed apart from this code, with Python's zlib, struct and base64.
const PNG_B64: &str = "iVBORw0KGgoAAAANSUhEUgAAAAIAAAABCAAAAADRSSBWAAAADklEQVR4AQEDAPz/AAD/AQIBALcBLvcAAAAASUVORK5CYII=";

fn png() -> Vec<u8> {
    encode_gray(2, 1, &[0x00, 0xff]).expect("png")
}

#[test]
fn base64_matches_the_rfc_4648_test_vectors() {
    let v = [
        ("", ""),
        ("f", "Zg=="),
        ("fo", "Zm8="),
        ("foo", "Zm9v"),
        ("foob", "Zm9vYg=="),
        ("fooba", "Zm9vYmE="),
        ("foobar", "Zm9vYmFy"),
    ];
    for (i, o) in v {
        assert_eq!(base64(i.as_bytes()), o, "{i}");
    }
    assert_eq!(png().len(), 71);
    assert_eq!(base64(&png()), PNG_B64);
}

#[test]
fn kitty_escape_bytes_of_the_synthetic_png() {
    let got = escape(Protocol::Kitty, &png(), 48, 16);
    let want = format!("\x1b_Ga=T,f=100,c=48,r=16,C=1,q=2;{PNG_B64}\x1b\\");
    assert_eq!(got, want.as_bytes());
}

#[test]
fn iterm2_escape_bytes_of_the_synthetic_png() {
    let got = escape(Protocol::Iterm2, &png(), 48, 16);
    let want = format!(
        "\x1b]1337;File=inline=1;size=71;width=48;height=16;preserveAspectRatio=1:{PNG_B64}\x07"
    );
    assert_eq!(got, want.as_bytes());
}

#[test]
fn kitty_sends_a_large_png_in_chunks_of_4096() {
    // 7000 bytes give 9336 base64 bytes: chunks of 4096, 4096 and 1144.
    let data = vec![0x5au8; 7000];
    let b64 = base64(&data);
    let got = String::from_utf8(escape(Protocol::Kitty, &data, 4, 2)).expect("ascii");
    let want = format!(
        "\x1b_Ga=T,f=100,c=4,r=2,C=1,q=2,m=1;{}\x1b\\\x1b_Gm=1,q=2;{}\x1b\\\x1b_Gm=0,q=2;{}\x1b\\",
        &b64[..KITTY_CHUNK],
        &b64[KITTY_CHUNK..2 * KITTY_CHUNK],
        &b64[2 * KITTY_CHUNK..]
    );
    assert_eq!(got, want);
}

#[test]
fn clearing_and_placing() {
    assert_eq!(clear(Protocol::Kitty), b"\x1b_Ga=d,d=A,q=2\x1b\\");
    assert!(clear(Protocol::Iterm2).is_empty());
    let got = place(Protocol::Iterm2, &[(3, 5, 48, 16, png())]);
    let mut want = b"\x1b[6;4H".to_vec();
    want.extend(escape(Protocol::Iterm2, &png(), 48, 16));
    assert_eq!(got, want);
}

fn env<'a>(vars: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
    move |k| {
        vars.iter()
            .find(|(n, _)| *n == k)
            .map(|(_, v)| v.to_string())
    }
}

#[test]
fn the_protocol_is_found_from_the_environment() {
    type Vars<'a> = &'a [(&'a str, &'a str)];
    let cases: [(Vars, Option<Protocol>); 10] = [
        (&[("TERM", "xterm-kitty")], Some(Protocol::Kitty)),
        (&[("KITTY_WINDOW_ID", "1")], Some(Protocol::Kitty)),
        (&[("TERM_PROGRAM", "WezTerm")], Some(Protocol::Kitty)),
        (&[("TERM_PROGRAM", "iTerm.app")], Some(Protocol::Iterm2)),
        (&[("LC_TERMINAL", "iTerm2")], Some(Protocol::Iterm2)),
        (&[("TERM", "xterm-256color")], None),
        (&[], None),
        // tmux does not pass the escapes through
        (&[("TERM_PROGRAM", "iTerm.app"), ("TMUX", "/t,1,0")], None),
        // the override wins both ways
        (
            &[("TERM", "xterm"), ("REVIEW_TUI_IMAGES", "iterm2")],
            Some(Protocol::Iterm2),
        ),
        (
            &[("TERM", "xterm-kitty"), ("REVIEW_TUI_IMAGES", "off")],
            None,
        ),
    ];
    for (vars, want) in cases {
        assert_eq!(detect(env(vars)), want, "{vars:?}");
    }
}
