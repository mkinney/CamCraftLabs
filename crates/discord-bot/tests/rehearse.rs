//! The local rehearsal of the test-server run: every registered command answers over HTTP,
//! the heavy ones through the queue and the follow-up, the three refusals hold, and the
//! temporary folder is the same before and after. The STEP reader is the shell stand-in of
//! tests/attachments.rs.

mod common;

use std::path::Path;

use discord_bot::part_check::LIMIT;
use discord_bot::{commands, rehearse};

fn line<'a>(record: &'a [String], start: &str) -> &'a str {
    record
        .iter()
        .find(|l| l.starts_with(start))
        .map(String::as_str)
        .unwrap_or_else(|| panic!("no line `{start}` in {record:#?}"))
}

#[test]
#[cfg_attr(windows, ignore = "needs sh: the bot runs on Linux only")]
fn the_rehearsal_runs_every_command_and_leaves_no_file() {
    let scratch =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("rehearse-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scratch);
    std::fs::create_dir_all(&scratch).expect("scratch");
    let reader = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fake_reader.sh");
    // SAFETY: this is the only test of this binary and no thread exists yet.
    unsafe {
        std::env::set_var("TMPDIR", &scratch);
        std::env::set_var("MACHINABILITY_READER", format!("sh {}", reader.display()));
    }
    assert!(
        rehearse::uncovered().is_empty(),
        "{:?}",
        rehearse::uncovered()
    );

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let record = rehearse::run(&root, common::part_check(LIMIT)).expect("rehearsal");
    let text = record.join("\n");

    assert!(text.contains("not the test-server run"), "{text}");
    assert!(line(&record, "preflight: 2 ok lines | signed ping: answered").contains("not tried"));
    let n = commands().as_array().map_or(0, Vec::len);
    assert!(
        line(&record, "commands registered:").starts_with(&format!("commands registered: {n} ("))
    );
    // Every registered command has its own line, and every answer stays with the caller.
    for c in commands().as_array().expect("list") {
        let name = c["name"].as_str().expect("name");
        let l = line(&record, &format!("/{name}"));
        assert!(l.ends_with("ephemeral yes"), "{l}");
    }
    assert!(line(&record, "/ncfact").contains("G01"), "{text}");
    assert!(line(&record, "/nclint").contains("1 finding(s)"), "{text}");
    assert!(line(&record, "/ican-help").contains("<link>"), "{text}");
    assert!(!text.contains("://"), "the record holds no URL: {text}");
    let audit = line(&record, "/audit");
    assert!(
        audit.contains("working, then `job.camproj`: 2 finding(s)"),
        "{audit}"
    );
    let mach = line(&record, "/machinability");
    assert!(
        mach.contains("working, then `thin_wall.step`: score"),
        "{mach}"
    );
    let refusals = line(&record, "refusals:");
    assert!(
        refusals.contains("other host: I only read attachments that Discord itself hosts"),
        "{refusals}"
    );
    assert!(
        refusals.contains("too big: The file is too large"),
        "{refusals}"
    );
    assert!(
        refusals.contains("wrong kind:") && refusals.contains(".camproj"),
        "{refusals}"
    );
    assert_eq!(line(&record, "$TMPDIR"), "$TMPDIR before and after: same");

    let left: Vec<_> = std::fs::read_dir(&scratch)
        .expect("scratch")
        .flatten()
        .collect();
    assert!(left.is_empty(), "temporary files left behind: {left:?}");
    let _ = std::fs::remove_dir_all(&scratch);
}
