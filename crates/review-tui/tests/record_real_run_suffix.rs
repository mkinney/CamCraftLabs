//! scripts/record-real-run.sh (CamCraftLabs#184): REAL_RUN_SUFFIX, a set of
//! cl-check containers of the run's own beside another run's, and the copy of
//! the cards into the fixture folder. Against the stubs of `stub_run`. Our own
//! tests.

mod stub_run;
use stub_run::{HEAD_A, Run, calls};

const HARNESS: &str = "[harness]\nocl_container = \"labs-clcheck-ocl\"\ncam_container = \"labs-clcheck-cam\"\ncamcraft_dir = \"/w/cc\"\n";

#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn a_suffix_runs_beside_another_runs_containers_with_its_own() {
    let t = Run::new("sfx");
    let cases = t.root.join("cases.toml");
    std::fs::write(&cases, HARNESS).unwrap();
    let cases = cases.display().to_string();
    let (code, out, log) = t.run(
        "-",
        &["6381"],
        &[
            ("REAL_RUN_SUFFIX", "-r184"),
            ("RECORD_CLCHECK_CASES", &cases),
            // Another run's unsuffixed set is up: it does not stop this one.
            ("STUB_DOCKER_NAMES", "labs-clcheck-ocl\nlabs-clcheck-cam"),
        ],
    );
    assert_eq!(code, 0, "{out}");
    // containers.sh gets the suffix for both up and down.
    assert_eq!(
        calls(&log, "suffix "),
        ["suffix up -r184", "suffix down -r184"],
        "{log:?}"
    );
    // record-set.sh gets a copied cases file that names this run's set.
    let c = calls(&log, "cases ");
    assert_eq!(c.len(), 1, "{log:?}");
    let copied = c[0].trim_start_matches("cases ");
    assert!(copied.ends_with("/work/cases-r184.toml"), "{copied}");
    let text = std::fs::read_to_string(copied).unwrap();
    assert!(
        text.contains("ocl_container = \"labs-clcheck-ocl-r184\"\n"),
        "{text}"
    );
    assert!(
        text.contains("cam_container = \"labs-clcheck-cam-r184\"\n"),
        "{text}"
    );
    assert!(text.contains("camcraft_dir = \"/w/cc\""), "{text}");
    // The original file is untouched.
    assert_eq!(std::fs::read_to_string(&cases).unwrap(), HARNESS);
    assert_eq!(t.fixture_cards(), 1);
}

#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn a_suffixed_set_that_is_already_up_stops_the_run() {
    let t = Run::new("sfx-busy");
    let cases = t.root.join("cases.toml");
    std::fs::write(&cases, HARNESS).unwrap();
    let cases = cases.display().to_string();
    let (code, out, log) = t.run(
        "-",
        &["6381"],
        &[
            ("REAL_RUN_SUFFIX", "-r184"),
            ("RECORD_CLCHECK_CASES", &cases),
            ("STUB_DOCKER_NAMES", "labs-clcheck-ocl-r184"),
        ],
    );
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("labs-clcheck-ocl-r184 is already on"), "{out}");
    assert!(calls(&log, "containers ").is_empty(), "{log:?}");
}

#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn a_bad_suffix_or_a_cases_file_without_the_names_is_refused() {
    let t = Run::new("sfx-bad");
    for bad in ["A", "x y", ";id", "$(id)"] {
        let (code, out, log) = t.run("-", &["6381"], &[("REAL_RUN_SUFFIX", bad)]);
        assert_eq!(code, 2, "{bad}: {out}");
        assert!(out.contains("REAL_RUN_SUFFIX may only"), "{out}");
        assert!(log.is_empty(), "{log:?}");
    }
    // A cases file whose [harness] names other containers cannot be pointed
    // at this run's set: the run stops before anything starts.
    let cases = t.root.join("other.toml");
    std::fs::write(&cases, "[harness]\nocl_container = \"mine\"\n").unwrap();
    let cases = cases.display().to_string();
    let (code, out, log) = t.run(
        "-",
        &["6381"],
        &[
            ("REAL_RUN_SUFFIX", "-r184"),
            ("RECORD_CLCHECK_CASES", &cases),
        ],
    );
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("does not name the containers"), "{out}");
    assert!(calls(&log, "containers ").is_empty(), "{log:?}");
}

#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn a_card_copied_before_at_the_same_head_is_replaced_not_merged() {
    let t = Run::new("replace");
    let old = t.root.join(format!("fixtures/pr-6381/{HEAD_A}"));
    std::fs::create_dir_all(old.join("images")).unwrap();
    std::fs::write(old.join("images/old.png"), "x").unwrap();
    let (code, out, _) = t.run("-", &["6381"], &[]);
    assert_eq!(code, 0, "{out}");
    assert!(old.join("card.json").is_file());
    assert!(!old.join("images/old.png").exists());
}

#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn the_same_pr_named_twice_is_one_card() {
    let t = Run::new("twice");
    let (code, out, _) = t.run("-", &["6381", "6381"], &[]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("1 card(s) copied"), "{out}");
    assert_eq!(t.fixture_cards(), 1);
}
