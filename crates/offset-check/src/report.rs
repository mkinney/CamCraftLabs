//! The Markdown report of a run. Source: our own design.

use crate::run::{Row, Status};

fn label(s: &Status) -> String {
    match s {
        Status::Agree => "agree".into(),
        Status::Triaged(_) => "differ, triaged".into(),
        Status::Differ => "**DIFFER**".into(),
        Status::Missed => "**MISSED**".into(),
        Status::Caught => "caught".into(),
        Status::NotOffset(_) => "not an offset".into(),
        Status::Error(_) => "**ERROR**".into(),
    }
}

pub fn markdown(rows: &[Row], label_text: &str, hausdorff: f64) -> String {
    let mut s = format!(
        "# offset-check report\n\n{label_text}\n\nTolerance: Hausdorff distance {hausdorff} mm. \
         A difference is a finding for review; nothing here is filed on CamCraft without its owner's OK.\n\n\
         | Case | Result | Worst Hausdorff (mm) | What |\n|---|---|---|---|\n"
    );
    for r in rows {
        s.push_str(&format!(
            "| {} | {} | {:.4} | {} |\n",
            r.name,
            label(&r.status),
            r.worst,
            r.what.replace('|', "/")
        ));
    }
    for r in rows
        .iter()
        .filter(|r| r.status != Status::Agree && r.status != Status::Caught)
    {
        s.push_str(&format!("\n## {}\n\n", r.name));
        match &r.status {
            Status::Triaged(t) => s.push_str(&format!("Triaged: {t}\n\n")),
            Status::NotOffset(t) => s.push_str(&format!("Not an offset path: {t}\n\n")),
            Status::Error(e) => s.push_str(&format!("Error: {e}\n\n")),
            _ => {}
        }
        for d in &r.details {
            s.push_str(&format!("- {d}\n"));
        }
        if let Some((file, _)) = &r.svg {
            s.push_str(&format!("\n![{}]({file})\n", r.name));
        }
    }
    let n = |f: fn(&Status) -> bool| rows.iter().filter(|r| f(&r.status)).count();
    s.push_str(&format!(
        "\n{} cases, {} agree, {} faults caught, {} failures.\n",
        rows.len(),
        n(|s| matches!(s, Status::Agree)),
        n(|s| matches!(s, Status::Caught)),
        n(Status::is_failure),
    ));
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(status: Status) -> Row {
        Row {
            name: "c".into(),
            what: "a|b".into(),
            status,
            worst: 0.5,
            details: vec!["d".into()],
            svg: Some(("c.svg".into(), String::new())),
        }
    }

    #[test]
    fn differences_get_numbers_and_a_picture() {
        let m = markdown(&[row(Status::Differ), row(Status::Agree)], "L", 0.01);
        assert!(m.contains("**DIFFER**") && m.contains("- d") && m.contains("![c](c.svg)"));
        assert!(m.contains("2 cases, 1 agree, 0 faults caught, 1 failures."));
        assert!(m.contains("a/b"));
    }
}
