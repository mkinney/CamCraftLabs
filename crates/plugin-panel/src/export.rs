//! Is the exported file the one that this run wrote? (CamCraftLabs#1631). A plugin has one work folder
//! and can delete nothing in it, so runs at the same time write their part to one file name, and what a
//! run reads back can be the part of another design. With `stamp`, SolidCraft writes the SHA-256 of the
//! design in the header of the file and gives it in its reply too: a file without it is not this run's.
//! Provenance: our own code against SolidCraft's documented command `file.export_step` (Apache-2.0),
//! v0.77.0.

use serde_json::{Value, json};

/// How often a run writes its file. Eight runs that start together write over each other again and again
/// when each one tries again at once: SolidCraft still syncs the folder after the file is in its place, and
/// that takes about as long as the export. So a run that lost waits first, longer each time ([`pause`]).
pub const TRIES: usize = 20;
/// The longest first wait, in steps of [`spin`]; it doubles [`DOUBLINGS`] times.
const FIRST_WAIT: u64 = 20_000_000;
const DOUBLINGS: u32 = 4;

/// The parameters `params` of `file.export_step` that ask for the stamp.
pub fn stamped(mut params: Value) -> Value {
    params["stamp"] = json!(true);
    params
}

/// Whether `file` is what the export with the reply `reply` wrote: its length, and the design's hash in
/// its header. A reply without a stamp says nothing, so its file counts as another one's.
pub fn is_own(reply: &Value, file: &[u8]) -> bool {
    let bytes = reply.get("bytes").and_then(Value::as_u64);
    let hash = reply
        .get("stamp")
        .and_then(|s| s.get("design_hash"))
        .and_then(Value::as_str)
        .filter(|h| !h.is_empty());
    let (Some(bytes), Some(hash)) = (bytes, hash) else {
        return false;
    };
    let header = header(file);
    bytes == file.len() as u64 && header.windows(hash.len()).any(|w| w == hash.as_bytes())
}

/// The header section, to its `ENDSEC;`: a body may have any name, so the data are not looked at.
fn header(file: &[u8]) -> &[u8] {
    const END: &[u8] = b"ENDSEC;";
    let end = file.windows(END.len()).position(|w| w == END);
    file.get(..end.unwrap_or_default()).unwrap_or_default()
}

/// How long the run whose last export gave `reply` waits after its try `n` (from 0): the time of a run on
/// another design is another one, so that the two do not meet again. A plugin has no random number and no
/// clock finer than a second; two runs on one design need no wait, for their files are the same.
pub fn pause(reply: &Value, n: usize) -> u64 {
    let hash = reply["stamp"]["design_hash"].as_str().unwrap_or_default();
    let most = FIRST_WAIT << DOUBLINGS.min(n as u32);
    let seed = hash
        .bytes()
        .chain(n.to_le_bytes())
        .fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
    // The low bits of this hash say little.
    (seed >> 20) % most
}

/// Waits `steps` steps, each about a nanosecond: SolidCraft gives a plugin nothing to sleep with.
pub fn spin(steps: u64) {
    for i in 0..steps {
        std::hint::black_box(i);
    }
}

/// The file of an export: `write` exports and gives the reply, `read` reads the file back. `None` when
/// other runs wrote over it [`TRIES`] times. `wait` is [`spin`].
pub fn own<E>(
    mut write: impl FnMut() -> Result<Value, E>,
    mut read: impl FnMut() -> Result<Vec<u8>, E>,
    mut wait: impl FnMut(u64),
) -> Result<Option<(Value, Vec<u8>)>, E> {
    for n in 0..TRIES {
        let reply = write()?;
        let file = read()?;
        if is_own(&reply, &file) {
            return Ok(Some((reply, file)));
        }
        wait(pause(&reply, n));
    }
    Ok(None)
}
