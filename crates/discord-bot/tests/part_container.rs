//! The time limit of a STEP check with the real container (CamCraftLabs#378, audit S5): killing
//! `docker run` does not stop its container, so the bot removes it by name.
//! Runs only when MACHINABILITY_DOCKER_TESTS=1 (the CI lane builds the reader image first:
//! `docker build -t camcraftlabs-step-reader tools/step-reader`).
//! One test only: it sets process-wide environment variables.

mod common;

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use common::part_check;
use discord_bot::part_check::{LIMIT, Stopped};

/// The containers of this test process, with `docker ps` and `args`.
fn containers(args: &[&str]) -> String {
    let filter = format!("name=labs-bot-step-{}-", std::process::id());
    let out = Command::new("docker")
        .arg("ps")
        .args(args)
        .args(["--filter", &filter, "--format", "{{.Names}} {{.State}}"])
        .output()
        .expect("docker ps");
    assert!(out.status.success(), "{out:?}");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

#[test]
fn the_container_of_a_stopped_check_is_removed() {
    if !std::env::var("MACHINABILITY_DOCKER_TESTS").is_ok_and(|v| v == "1") {
        eprintln!("skipped: MACHINABILITY_DOCKER_TESTS is not 1");
        return;
    }
    // The real reader works under the name that the bot gives to its container.
    let part =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/machinability/parts/thin_wall.step");
    let step = std::fs::read(part).expect("part");
    let said = part_check(LIMIT).run("thin_wall.step", step).expect("text");
    assert!(
        said.contains("score") && said.contains("MACH-THIN-WALL"),
        "{said}"
    );
    assert_eq!(containers(&["-a"]), "", "after a good part");

    // The same image with a reader that only sleeps, as one held by a hostile part.
    let image = format!("labs-bot-sleeper-{}", std::process::id());
    let mut build = Command::new("docker")
        .args(["build", "-q", "-t", &image, "-"])
        .stdin(Stdio::piped())
        .spawn()
        .expect("docker build");
    build
        .stdin
        .take()
        .expect("stdin")
        .write_all(b"FROM camcraftlabs-step-reader\nENTRYPOINT [\"sh\", \"-c\", \"sleep 600\"]\n")
        .expect("Dockerfile");
    assert!(build.wait().expect("build").success());
    // SAFETY: the only test of this binary; the pipe threads of the first check do not read
    // the environment.
    unsafe { std::env::set_var("MACHINABILITY_IMAGE", &image) };

    let check = part_check(Duration::from_secs(15));
    let job = std::thread::spawn(move || check.run("hold.step", b"x".to_vec()));
    let end = Instant::now() + Duration::from_secs(14);
    while !containers(&[]).contains("running") {
        assert!(Instant::now() < end, "the container never ran");
        std::thread::sleep(Duration::from_millis(100));
    }
    assert_eq!(job.join().expect("no panic"), Err(Stopped::Time));
    let left = containers(&["-a"]);
    let _ = Command::new("docker").args(["rmi", "-f", &image]).status();
    assert_eq!(left, "", "the container is gone");
}
