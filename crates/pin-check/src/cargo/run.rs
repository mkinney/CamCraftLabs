//! The mechanics of one cargo run: the timeout stop, the pipe drain, and the
//! two readers that tell a compilation error of the test code from a cargo
//! misuse or a killed run. Original design; no outside source.

use std::process::Command;

/// Stops a run. On Unix the child leads its own process group (set at spawn),
/// so the whole group is stopped — the cargo process and the test binary it
/// started, which would otherwise keep running and hold the output pipes open
/// (review SF2). The shell's own `kill` builtin needs no dependency; its
/// errors are silenced (the group may be gone by the time the signal lands)
/// and if it cannot run, the cargo process is killed alone.
pub(super) fn stop(child: &mut std::process::Child) {
    #[cfg(unix)]
    {
        let _ = Command::new("sh")
            .arg("-c")
            .arg(format!("kill -9 -{} 2>/dev/null", child.id()))
            .status();
    }
    let _ = child.kill();
}

/// Reads a pipe to the end on its own thread, so a full pipe cannot deadlock.
pub(super) fn drain<T>(mut pipe: T, tx: std::sync::mpsc::Sender<String>)
where
    T: std::io::Read + Send + 'static,
{
    std::thread::spawn(move || {
        let mut text = String::new();
        let _ = std::io::Read::read_to_string(&mut pipe, &mut text);
        let _ = tx.send(text);
    });
}

/// True when the text carries a compilation error of the test code (rustc's
/// `error[..]` lines or cargo's "could not compile"): a cargo misuse, a
/// manifest error or a killed run is not one.
pub(super) fn looks_compiled(text: &str) -> bool {
    text.lines().any(|l| {
        let t = l.trim();
        t.starts_with("error[") || t.contains("could not compile")
    })
}

/// The first lines that say why a build failed, for the report note.
pub(super) fn first_errors(text: &str) -> String {
    let picked: Vec<&str> = text
        .lines()
        .filter(|l| {
            let t = l.trim();
            t.starts_with("error")
                || t.starts_with("could not compile")
                || t.starts_with("warning: unused")
        })
        .take(4)
        .collect();
    if picked.is_empty() {
        text.lines().rev().take(4).collect::<Vec<_>>().join(" | ")
    } else {
        picked.join(" | ")
    }
}
