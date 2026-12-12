//! The queue for heavy commands (`/machinability`, `/audit`): the endpoint answers "working"
//! at once (Discord wants an answer within 3 seconds), a worker runs the job, and the result
//! goes out as an edit of the first answer. Rules from CamCraftLabs#44 (long jobs answer
//! "working" first, heavy tools run through a queue). Our own code; the interaction webhook
//! is described in Discord's public documentation.

use std::sync::mpsc::{Receiver, SyncSender, TrySendError, sync_channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::Value;

use crate::part_check::PartCheck;

/// One unit of work. It owns everything it needs.
pub type Job = Box<dyn FnOnce() + Send + 'static>;

/// The queue is full or has stopped. The caller tells the user to try later.
#[derive(Debug, PartialEq)]
pub struct Busy;

/// Runs jobs away from the request thread.
pub trait Executor: Send + Sync {
    fn submit(&self, job: Job) -> Result<(), Busy>;
}

/// Sends the result of a job: an edit of the "working" message of an interaction.
pub trait Followup: Send + Sync {
    fn edit_original(&self, application_id: &str, token: &str, body: &Value) -> Result<(), String>;
}

/// A job that waited longer than this is answered "try again" and not run. An interaction token
/// is valid for 15 minutes: this wait, one download, one part check and the answer fit in it.
pub const MAX_WAIT: Duration = Duration::from_secs(5 * 60);

/// The queue and the way back to Discord, held by the app.
#[derive(Clone)]
pub struct Jobs {
    pub exec: Arc<dyn Executor>,
    pub followup: Arc<dyn Followup>,
    /// Checks a STEP part outside this process.
    pub part_check: PartCheck,
    /// Longest wait in the queue, normally `MAX_WAIT`.
    pub max_wait: Duration,
}

/// A fixed number of worker threads on a queue of fixed depth.
pub struct Queue {
    tx: SyncSender<Job>,
}

impl Queue {
    /// Starts `workers` threads. At most `depth` jobs wait; more are refused with `Busy`.
    pub fn start(workers: usize, depth: usize) -> Result<Self, String> {
        let (tx, rx) = sync_channel::<Job>(depth.max(1));
        let rx: Arc<Mutex<Receiver<Job>>> = Arc::new(Mutex::new(rx));
        for n in 0..workers.max(1) {
            let rx = rx.clone();
            std::thread::Builder::new()
                .name(format!("job-{n}"))
                .spawn(move || {
                    loop {
                        // The lock is held only while waiting for the next job.
                        let job = match rx.lock() {
                            Ok(guard) => guard.recv(),
                            Err(_) => return,
                        };
                        match job {
                            // A job that panics must not take the worker down.
                            Ok(job) => {
                                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(job));
                            }
                            Err(_) => return,
                        }
                    }
                })
                .map_err(|e| format!("cannot start a worker thread: {e}"))?;
        }
        Ok(Self { tx })
    }
}

impl Executor for Queue {
    fn submit(&self, job: Job) -> Result<(), Busy> {
        match self.tx.try_send(job) {
            Ok(()) => Ok(()),
            Err(TrySendError::Full(_) | TrySendError::Disconnected(_)) => Err(Busy),
        }
    }
}

/// Runs each job at once on the calling thread. For tests and for hosts that give each
/// request its own long-lived thread.
pub struct Inline;

impl Executor for Inline {
    fn submit(&self, job: Job) -> Result<(), Busy> {
        job();
        Ok(())
    }
}

/// True when the interaction's application id and token are safe to put in a URL path: an id
/// is digits, a token is letters, digits, `.`, `_` and `-` (never `..`). Anything else is refused, so a
/// forged request cannot steer the follow-up to another path.
pub fn ids_ok(application_id: &str, token: &str) -> bool {
    !application_id.is_empty()
        && application_id.len() <= 25
        && application_id.bytes().all(|b| b.is_ascii_digit())
        && !token.is_empty()
        && token.len() <= 400
        && !token.contains("..")
        && token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}
