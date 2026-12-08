//! The job queue: runs jobs, refuses when full, survives a panicking job. Ids are checked.

use std::sync::mpsc::{channel, sync_channel};
use std::time::Duration;

use crate::jobs::{Busy, Executor, Queue, ids_ok};

const WAIT: Duration = Duration::from_secs(10);

#[test]
fn queue_runs_jobs_and_refuses_when_full() {
    let q = Queue::start(1, 1).expect("start");
    let (gate_tx, gate_rx) = sync_channel::<()>(0);
    let (started_tx, started_rx) = channel();
    // The first job holds the only worker until the gate opens.
    q.submit(Box::new(move || {
        let _ = started_tx.send(());
        let _ = gate_rx.recv();
    }))
    .expect("first");
    started_rx.recv_timeout(WAIT).expect("first job started");
    let (done_tx, done_rx) = channel();
    q.submit(Box::new(move || {
        let _ = done_tx.send(7);
    }))
    .expect("second waits in the queue");
    assert_eq!(q.submit(Box::new(|| {})), Err(Busy), "third is refused");
    gate_tx.send(()).expect("open the gate");
    assert_eq!(done_rx.recv_timeout(WAIT).expect("second ran"), 7);
}

#[test]
fn a_panicking_job_does_not_stop_the_worker() {
    let q = Queue::start(1, 4).expect("start");
    q.submit(Box::new(|| {
        let r: Result<u8, &str> = Err("test panic");
        // The message goes to stderr; the worker must live on.
        assert!(r.is_ok(), "test panic");
    }))
    .expect("submit");
    let (tx, rx) = channel();
    q.submit(Box::new(move || {
        let _ = tx.send(1);
    }))
    .expect("submit");
    assert_eq!(rx.recv_timeout(WAIT).expect("worker alive"), 1);
}

#[test]
fn ids_are_checked_before_they_go_into_a_url() {
    assert!(ids_ok("1234567890", "aB3-_.x"));
    for (id, tok) in [
        ("", "t"),
        ("1", ""),
        ("12a", "t"),
        ("1/2", "t"),
        ("1", "a/b"),
        ("1", "a?b"),
        ("1", "a b"),
        ("1", "../x"),
        ("1", ".."),
        ("1", "a\nb"),
    ] {
        assert!(!ids_ok(id, tok), "{id:?} {tok:?}");
    }
    assert!(!ids_ok(&"1".repeat(26), "t"));
    assert!(!ids_ok("1", &"a".repeat(401)));
}
