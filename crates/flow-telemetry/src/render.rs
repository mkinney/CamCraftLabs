//! Markdown output: one report as a table per section, or two reports side by
//! side with the change from the first range to the second. Original design.

use crate::metrics::{Measure, Report, Unit};
use crate::time::format_date;

/// One value in its unit; `—` when there is none.
pub fn format_value(value: Option<f64>, unit: Unit) -> String {
    let Some(v) = value else {
        return "—".to_string();
    };
    match unit {
        Unit::Count | Unit::Minutes => format!("{v:.0}"),
        Unit::Hours | Unit::PerPr => format!("{v:.1}"),
        Unit::Percent => format!("{v:.1}%"),
    }
}

/// The change from `a` to `b`, with its sign; percent changes in points.
pub fn format_change(a: Option<f64>, b: Option<f64>, unit: Unit) -> String {
    let (Some(a), Some(b)) = (a, b) else {
        return "—".to_string();
    };
    let d = b - a;
    let text = match unit {
        Unit::Count | Unit::Minutes => format!("{d:+.0}"),
        Unit::Hours | Unit::PerPr => format!("{d:+.1}"),
        Unit::Percent => format!("{d:+.1} pp"),
    };
    // `-0` and `-0.0` read as a change; write no change as 0.
    match text.as_str() {
        "-0" | "+0" => "0".to_string(),
        "-0.0" | "+0.0" => "0.0".to_string(),
        "-0.0 pp" | "+0.0 pp" => "0.0 pp".to_string(),
        _ => text,
    }
}

/// The sections in the order they first appear.
fn sections<'a>(lists: &[&'a [Measure]]) -> Vec<&'a str> {
    let mut out: Vec<&str> = Vec::new();
    for list in lists {
        for m in *list {
            if !out.contains(&m.section) {
                out.push(m.section);
            }
        }
    }
    out
}

fn header(out: &mut String, title: &str, fetched_at: i64) {
    out.push_str(&format!("# {title}\n\n"));
    out.push_str(&format!(
        "Read from public GitHub data on {}. Ranges are in UTC and their end is exclusive. \
People appear only as roles (GitHub author association), never by name. \
Percentiles are nearest-rank; the queue is weighted by time.\n",
        format_date(fetched_at)
    ));
}

fn notes(out: &mut String, notes: &[String]) {
    if notes.is_empty() {
        return;
    }
    out.push_str("\n## Notes\n\n");
    for n in notes {
        out.push_str(&format!("- {n}\n"));
    }
}

/// One report as Markdown.
pub fn markdown(r: &Report, fetched_at: i64) -> String {
    let mut out = String::new();
    header(
        &mut out,
        &format!("Flow telemetry: {}, {}", r.repo, r.range.label()),
        fetched_at,
    );
    for section in sections(&[&r.measures]) {
        out.push_str(&format!(
            "\n## {section}\n\n| Measure | Value |\n|---|---:|\n"
        ));
        for m in r.measures.iter().filter(|m| m.section == section) {
            out.push_str(&format!(
                "| {} | {} |\n",
                m.name,
                format_value(m.value, m.unit)
            ));
        }
    }
    notes(&mut out, &r.notes);
    out
}

/// Two reports side by side: the first range, the second and the change.
pub fn compare(a: &Report, b: &Report, fetched_at: i64) -> String {
    let mut out = String::new();
    header(
        &mut out,
        &format!(
            "Flow telemetry: {}, {} compared with {}",
            a.repo,
            a.range.label(),
            b.range.label()
        ),
        fetched_at,
    );
    let find = |list: &[Measure], section: &str, name: &str| {
        list.iter()
            .find(|m| m.section == section && m.name == name)
            .map(|m| (m.value, m.unit))
    };
    for section in sections(&[&a.measures, &b.measures]) {
        out.push_str(&format!(
            "\n## {section}\n\n| Measure | A: {} | B: {} | Change (B − A) |\n|---|---:|---:|---:|\n",
            a.range.label(),
            b.range.label()
        ));
        let mut names: Vec<&str> = Vec::new();
        for m in a.measures.iter().chain(&b.measures) {
            if m.section == section && !names.contains(&m.name.as_str()) {
                names.push(&m.name);
            }
        }
        for name in names {
            let va = find(&a.measures, section, name);
            let vb = find(&b.measures, section, name);
            let unit = va.or(vb).map_or(Unit::Count, |(_, u)| u);
            // A count row that only one range has (a reviewer role or a
            // review state seen in one range) is 0 in the other.
            let side = |v: Option<(Option<f64>, Unit)>| match v {
                Some((x, _)) => x,
                None if unit == Unit::Count => Some(0.0),
                None => None,
            };
            let (xa, xb) = (side(va), side(vb));
            out.push_str(&format!(
                "| {name} | {} | {} | {} |\n",
                format_value(xa, unit),
                format_value(xb, unit),
                format_change(xa, xb, unit)
            ));
        }
    }
    let mut all: Vec<String> = Vec::new();
    for (tag, r) in [("A", a), ("B", b)] {
        for n in &r.notes {
            all.push(format!("{tag}: {n}"));
        }
    }
    notes(&mut out, &all);
    out
}
