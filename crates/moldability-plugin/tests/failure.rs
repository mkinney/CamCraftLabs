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
            "Press Check part",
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
        (Failure::Cancelled, "Press Check part"),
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

/// After a check that failed, the say lists say what to do: pressing Check part again is not the
/// way out (CamCraftLabs#1498).
#[test]
fn a_failed_check_says_what_to_do_above_the_lists() {
    let cells = moldability_plugin::kept::failed_cells(
        "The design has no body to check.",
        "Make the design one solid body.",
    );
    for bind in ["say-fix", "say-all", "say-mold"] {
        let start = format!("/{bind}/");
        let rows: Vec<String> = cells
            .iter()
            .filter_map(|(p, c)| match c {
                plugin_panel::Cell::Text(t) if p.starts_with(&start) && !p.ends_with("/id") => {
                    Some(t.as_str())
                }
                _ => None,
            })
            .map(String::from)
            .collect();
        let joined = rows.join(" ");
        assert!(
            joined.contains("Make the design one solid body"),
            "{bind}: {joined}"
        );
        assert!(
            !joined.contains("Press Check part first"),
            "{bind}: {joined}"
        );
    }
}
