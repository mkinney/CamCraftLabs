//! scripts/record-real-run.sh (CamCraftLabs#184), the one command for the
//! real run, against stubs of gh, docker, ssh, cargo, the containers script
//! and record-set.sh. No containers, no CamCraft code. Our own tests.

mod stub_run;
use stub_run::{HEAD_A, HEAD_B, Run, calls};

#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn one_pr_is_recorded_between_up_and_down_and_the_cards_are_tested() {
    let t = Run::new("ok");
    let (code, out, log) = t.run("-", &["6381"], &[]);
    assert_eq!(code, 0, "{out}");
    let order: Vec<&str> = log
        .iter()
        .filter(|l| !l.starts_with("gh ") && !l.starts_with("docker "))
        .map(String::as_str)
        .collect();
    assert_eq!(order.len(), 4, "{log:?}");
    assert_eq!(order[0], format!("containers up - {HEAD_A}"));
    assert!(order[1].starts_with("record "), "{log:?}");
    assert!(order[1].contains(" origin origin/main "), "{log:?}");
    assert!(order[1].ends_with(" 6381 host=local"), "{log:?}");
    assert_eq!(order[2], "containers down -");
    assert!(order[3].starts_with("cargo test"), "{log:?}");
    assert!(order[3].contains("--test real_run"), "{log:?}");
    // The test must fail on an empty set, not only print its count.
    assert!(order[3].ends_with(" require=1"), "{log:?}");
    assert_eq!(t.fixture_cards(), 1);
    assert!(
        t.root
            .join(format!("fixtures/pr-6381/{HEAD_A}/card.json"))
            .is_file()
    );
    assert!(out.contains("1 card(s) copied"), "{out}");
}

#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn each_pr_gets_containers_at_its_own_head() {
    let t = Run::new("two");
    let (code, out, log) = t.run("-", &["6381", "6184"], &[]);
    assert_eq!(code, 0, "{out}");
    let c = calls(&log, "containers ");
    assert_eq!(
        c,
        [
            format!("containers up - {HEAD_A}").as_str(),
            "containers down -",
            format!("containers up - {HEAD_B}").as_str(),
            "containers down -",
        ]
    );
    assert_eq!(t.fixture_cards(), 2);
}

#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn another_runs_containers_stop_it_before_it_starts() {
    let t = Run::new("busy");
    let (code, out, log) = t.run(
        "-",
        &["6381"],
        &[("STUB_DOCKER_NAMES", "x\nlabs-clcheck-cam\ny")],
    );
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("labs-clcheck-cam is already on"), "{out}");
    // Never up, and never down: down would remove the other run's containers.
    assert!(calls(&log, "containers ").is_empty(), "{log:?}");
    assert!(calls(&log, "record ").is_empty(), "{log:?}");
    // A name that only starts the same is another container.
    let (code, out, _) = t.run(
        "-",
        &["6381"],
        &[("STUB_DOCKER_NAMES", "labs-clcheck-ocl-q129")],
    );
    assert_eq!(code, 0, "{out}");
}

#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn docker_that_does_not_answer_stops_it() {
    let t = Run::new("nodocker");
    let (code, out, log) = t.run("-", &["6381"], &[("STUB_DOCKER_FAIL", "1")]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("did not answer"), "{out}");
    assert!(calls(&log, "containers ").is_empty(), "{log:?}");
}

#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn a_pr_that_is_not_open_is_refused_before_anything_starts() {
    let t = Run::new("merged");
    let (code, out, log) = t.run("-", &["6381"], &[("STUB_GH_6381", "MERGED abc")]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("PR 6381 is MERGED, not OPEN"), "{out}");
    assert!(calls(&log, "containers ").is_empty(), "{log:?}");
}

#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn a_failed_record_still_takes_the_containers_down() {
    let t = Run::new("fail");
    let (code, out, log) = t.run("-", &["6381"], &[("STUB_RECORD_FAIL", "1")]);
    assert_ne!(code, 0, "{out}");
    assert_eq!(calls(&log, "containers down").len(), 1, "{log:?}");
    assert!(calls(&log, "cargo ").is_empty(), "{log:?}");
    assert_eq!(t.fixture_cards(), 0);
}

#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn a_failed_up_still_takes_the_containers_down() {
    let t = Run::new("upfail");
    let (code, out, log) = t.run("-", &["6381"], &[("STUB_UP_FAIL", "1")]);
    assert_ne!(code, 0, "{out}");
    assert_eq!(calls(&log, "containers down").len(), 1, "{log:?}");
    assert!(calls(&log, "record ").is_empty(), "{log:?}");
}

#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn a_card_without_a_cl_check_report_stops_the_run() {
    let t = Run::new("noreport");
    let (code, out, log) = t.run("-", &["6381"], &[("STUB_NO_REPORT", "1")]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("cl-check wrote no report"), "{out}");
    assert_eq!(calls(&log, "containers down").len(), 1, "{log:?}");
    assert_eq!(t.fixture_cards(), 0);
}

#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn a_card_at_another_head_than_the_containers_stops_the_run() {
    let t = Run::new("moved");
    let (code, out, log) = t.run("-", &["6381"], &[("STUB_RECORD_HEAD", HEAD_B)]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains(&format!(
            "no card at {HEAD_A}, the head the containers used"
        )),
        "{out}"
    );
    assert_eq!(calls(&log, "containers down").len(), 1, "{log:?}");
    assert!(calls(&log, "cargo ").is_empty(), "{log:?}");
    assert_eq!(t.fixture_cards(), 0);
}

/// Puts a card from an earlier run under `<out-dir>/cards`.
fn stale(t: &Run, rel: &str) {
    let d = t.root.join("out/cards").join(rel);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("card.json"), "{}").unwrap();
}

#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn an_earlier_runs_card_is_neither_copied_nor_taken_for_this_runs() {
    // Another PR's card in the same out-dir stays out of the fixtures.
    let t = Run::new("stale");
    stale(&t, &format!("pr-6184/{HEAD_B}"));
    let (code, out, _) = t.run("-", &["6381"], &[]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(t.fixture_cards(), 1);
    assert!(t.root.join("fixtures/pr-6381").is_dir());
    assert!(out.contains("1 card(s) copied"), "{out}");
    // The same PR's old card at the same head does not stand in for a card
    // this run did not write.
    let t = Run::new("stale-same");
    stale(&t, &format!("pr-6381/{HEAD_A}"));
    let (code, out, log) = t.run("-", &["6381"], &[("STUB_NO_CARD", "1")]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("no card at"), "{out}");
    assert!(calls(&log, "cargo ").is_empty(), "{log:?}");
    assert_eq!(t.fixture_cards(), 0);
}

#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn an_ssh_docker_host_is_used_for_the_check_and_the_cl_check() {
    let t = Run::new("ssh");
    let (code, out, log) = t.run("sandbox", &["6381"], &[]);
    assert_eq!(code, 0, "{out}");
    let ssh = calls(&log, "ssh ");
    assert_eq!(ssh.len(), 1, "{log:?}");
    assert!(
        ssh[0].contains("BatchMode=yes sandbox docker ps -a"),
        "{log:?}"
    );
    assert_eq!(
        calls(&log, "containers up")[0],
        format!("containers up sandbox {HEAD_A}")
    );
    assert!(
        calls(&log, "record ")[0].ends_with("host=sandbox"),
        "{log:?}"
    );
}

#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn bad_arguments_are_usage_errors() {
    let t = Run::new("usage");
    let (code, out, log) = t.run("-", &[], &[]);
    assert_eq!(code, 2, "{out}");
    assert!(out.contains("usage:"), "{out}");
    assert!(log.is_empty(), "{log:?}");
    let (code, out, log) = t.run("-", &["6381", "12x"], &[]);
    assert_eq!(code, 2, "{out}");
    assert!(out.contains("12x is not a PR number"), "{out}");
    assert!(log.is_empty(), "{log:?}");
}
