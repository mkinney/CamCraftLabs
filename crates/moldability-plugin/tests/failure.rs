//! A failed check in plain words with what to do, for the panel.

use moldability_plugin::failure::{Failure, plain};
use moldability_plugin::text::{t, tf};

#[test]
fn each_failure_says_what_went_wrong_and_what_to_do() {
    let cases = [
        (
            Failure::PermissionDenied("files".into()),
            "Install the plugin again",
        ),
        (
            Failure::CommandFailed {
                command: "file.export_step".into(),
                reason: "disk full".into(),
            },
            "work folder",
        ),
        (
            Failure::CommandFailed {
                command: "model.faces".into(),
                reason: "x".into(),
            },
            "Press Check again",
        ),
        (
            Failure::LimitExceeded("memory".into()),
            t("failure.limit.todo"),
        ),
        (
            Failure::InvalidInput {
                field: "row".into(),
                reason: "bad row".into(),
            },
            "click the finding",
        ),
        (
            Failure::InvalidInput {
                field: "params".into(),
                reason: "pull: x".into(),
            },
            "Open Settings",
        ),
        (Failure::Trap("oops".into()), "report it"),
        (Failure::Cancelled, "Press Check again"),
        (
            Failure::Unsupported("the design has no body to check".into()),
            "solid body",
        ),
        (
            Failure::Unsupported(tf("error.too_large", &[("most", &5)])),
            t("failure.limit.todo"),
        ),
        (
            Failure::Unsupported(tf(
                "error.memory",
                &[("need", &700), ("free", &400), ("limit", &512)],
            )),
            t("failure.limit.todo"),
        ),
        (
            Failure::Unsupported("material 'x': use one of pp".into()),
            "Change the design or the settings",
        ),
    ];
    for (f, todo) in cases {
        let p = plain(&f);
        assert!(p.todo.contains(todo), "{f:?}: {}", p.todo);
        assert!(p.problem.ends_with('.'), "{f:?}: {}", p.problem);
        assert!(
            p.problem.chars().next().unwrap().is_uppercase(),
            "{}",
            p.problem
        );
        assert!(!p.todo.contains("Rate"), "machinability's word: {}", p.todo);
    }
}
