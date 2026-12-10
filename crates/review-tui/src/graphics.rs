//! Inline images in the terminal (CamCraftLabs#182): which image protocol the
//! terminal speaks, and the escape sequences that show a PNG file in a box of
//! character cells. Our own code. The two escapes are those of the public
//! protocols that the terminals publish: the kitty graphics protocol (also
//! spoken by WezTerm) and the iTerm2 inline images protocol. The pages, and
//! what was and was not checked against them, are in
//! docs/decisions/182-inline-images.md.

/// An image protocol of the terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protocol {
    /// The kitty graphics protocol (kitty, WezTerm).
    Kitty,
    /// The iTerm2 inline images protocol (`OSC 1337 ; File=`).
    Iterm2,
}

/// The variable that overrides detection: `kitty`, `iterm2` or `off`.
pub const OVERRIDE: &str = "REVIEW_TUI_IMAGES";

/// The protocol of the terminal from its environment, or none (the view
/// then shows the block plot). `env` reads one variable. Inside tmux or
/// screen no protocol is assumed: they do not pass the escapes through.
pub fn detect(env: impl Fn(&str) -> Option<String>) -> Option<Protocol> {
    if let Some(v) = env(OVERRIDE) {
        return match v.as_str() {
            "kitty" => Some(Protocol::Kitty),
            "iterm2" => Some(Protocol::Iterm2),
            _ => None,
        };
    }
    let is = |k: &str, v: &str| env(k).is_some_and(|x| x == v);
    let term = env("TERM").unwrap_or_default();
    if env("TMUX").is_some() || term.starts_with("screen") || term.starts_with("tmux") {
        return None;
    }
    if env("KITTY_WINDOW_ID").is_some() || term == "xterm-kitty" || is("TERM_PROGRAM", "WezTerm") {
        return Some(Protocol::Kitty);
    }
    if is("TERM_PROGRAM", "iTerm.app") || is("LC_TERMINAL", "iTerm2") {
        return Some(Protocol::Iterm2);
    }
    None
}

/// Standard base64 (RFC 4648, section 4) with `=` padding.
pub fn base64(data: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (u32::from(c[0]) << 16)
            | (u32::from(*c.get(1).unwrap_or(&0)) << 8)
            | u32::from(*c.get(2).unwrap_or(&0));
        for i in 0..4 {
            if i <= c.len() {
                out.push(char::from(ABC[(n >> (18 - 6 * i)) as usize & 63]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Base64 bytes per kitty escape: the protocol's limit for one chunk.
pub const KITTY_CHUNK: usize = 4096;

/// The escape that shows `png` at the cursor, scaled into `cols` x `rows`
/// cells. Kitty: transmit and display (`a=T`), PNG data (`f=100`), the cell
/// box (`c`, `r`), the cursor stays (`C=1`), no reply (`q=2`, which would
/// otherwise reach the key input); the data in chunks of [`KITTY_CHUNK`],
/// `m=1` on every chunk but the last. iTerm2: an inline file with its size
/// in bytes and the cell box, aspect ratio kept.
pub fn escape(p: Protocol, png: &[u8], cols: u16, rows: u16) -> Vec<u8> {
    let data = base64(png);
    match p {
        Protocol::Kitty => {
            let head = format!("a=T,f=100,c={cols},r={rows},C=1,q=2");
            let chunks: Vec<&[u8]> = data.as_bytes().chunks(KITTY_CHUNK).collect();
            let mut out = Vec::new();
            for (i, c) in chunks.iter().enumerate() {
                let last = i + 1 == chunks.len();
                let keys = match (i == 0, last) {
                    (true, true) => head.clone(),
                    (true, false) => format!("{head},m=1"),
                    (false, false) => "m=1,q=2".to_string(),
                    (false, true) => "m=0,q=2".to_string(),
                };
                out.extend_from_slice(b"\x1b_G");
                out.extend_from_slice(keys.as_bytes());
                out.push(b';');
                out.extend_from_slice(c);
                out.extend_from_slice(b"\x1b\\");
            }
            out
        }
        Protocol::Iterm2 => format!(
            "\x1b]1337;File=inline=1;size={};width={cols};height={rows};preserveAspectRatio=1:{data}\x07",
            png.len()
        )
        .into_bytes(),
    }
}

/// The escape that removes every shown image before the screen is drawn
/// again. Kitty keeps images above the text, so they are deleted (`a=d`,
/// `d=A`: all placements, their data freed). iTerm2 images are cell
/// content, so the redraw of the cells removes them: no escape.
pub fn clear(p: Protocol) -> &'static [u8] {
    match p {
        Protocol::Kitty => b"\x1b_Ga=d,d=A,q=2\x1b\\",
        Protocol::Iterm2 => b"",
    }
}

/// The bytes that put each image at its cell (0-based column, row): a
/// cursor move (`CSI row ; col H`, 1-based, ECMA-48) and the image escape.
pub fn place(p: Protocol, images: &[(u16, u16, u16, u16, Vec<u8>)]) -> Vec<u8> {
    let mut out = Vec::new();
    for (x, y, cols, rows, png) in images {
        out.extend_from_slice(format!("\x1b[{};{}H", y + 1, x + 1).as_bytes());
        out.extend_from_slice(&escape(p, png, *cols, *rows));
    }
    out
}
