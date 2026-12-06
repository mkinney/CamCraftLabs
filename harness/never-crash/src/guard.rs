//! Runs one target on one input and turns a panic or a hang into a `Failure`.
//! Provenance: our own harness code; `catch_unwind` and `mpsc::recv_timeout`
//! from the Rust standard library.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc;
use std::time::Duration;

/// Why a target broke the never-crash rule.
#[derive(Debug, Clone, PartialEq)]
pub enum Failure {
    /// The code under test panicked (the panic message).
    Panic(String),
    /// The target did not return inside the time limit.
    Hang(Duration),
    /// A property did not hold: a silent wrong result, or an error that does
    /// not name its cause.
    Property(String),
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Failure::Panic(m) => write!(f, "panic: {m}"),
            Failure::Hang(d) => write!(f, "no result after {d:?}"),
            Failure::Property(m) => write!(f, "property: {m}"),
        }
    }
}

/// A target: input bytes in; `Ok` when the code returned a clean error or a
/// valid result, `Err(text)` when a property failed.
pub type Target = fn(&[u8]) -> Result<(), String>;

/// The time limit of one input in the short lane. A nightly run can raise it
/// with `NEVER_CRASH_LIMIT_MS`.
pub fn default_limit() -> Duration {
    let ms = std::env::var("NEVER_CRASH_LIMIT_MS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(10_000);
    Duration::from_millis(ms)
}

fn message(p: Box<dyn std::any::Any + Send>) -> String {
    match p.downcast::<String>() {
        Ok(s) => *s,
        Err(p) => match p.downcast::<&'static str>() {
            Ok(s) => (*s).to_string(),
            Err(_) => "non-string panic payload".to_string(),
        },
    }
}

/// Run `target` on `data` in a thread with a large stack. A hung thread is
/// left behind: the caller gets `Failure::Hang` and goes on.
pub fn run(target: Target, data: &[u8], limit: Duration) -> Result<(), Failure> {
    let input = data.to_vec();
    let (tx, rx) = mpsc::channel();
    let spawned = std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(move || {
            let r = catch_unwind(AssertUnwindSafe(|| target(&input)));
            let _ = tx.send(r);
        });
    if let Err(e) = spawned {
        return Err(Failure::Property(format!(
            "cannot start the target thread: {e}"
        )));
    }
    match rx.recv_timeout(limit) {
        Ok(Ok(Ok(()))) => Ok(()),
        Ok(Ok(Err(text))) => Err(Failure::Property(text)),
        Ok(Err(p)) => Err(Failure::Panic(message(p))),
        Err(_) => Err(Failure::Hang(limit)),
    }
}
