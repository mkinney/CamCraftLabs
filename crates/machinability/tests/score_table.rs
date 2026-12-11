//! The score table (CamCraftLabs#282): rule titles from rules.json, rows sorted by points off then
//! severity, whole-number points, a Total row with the cap, right-aligned numbers in the CLI text,
//! the same table in Markdown and in `render --page` (titles link to the first finding), and the
//! text report of the owner's mockup: grouped problems, `--all`, numbered fixes, sources as [n]
//! with `--sources`, colour on a terminal only.

mod common;

use common::{data, expected};
use findings::Severity;
use machinability::analysis::Deduction;
use machinability::table::{Paint, Total, points, short_id};
use machinability::textout::{self, Options};
use machinability::{Settings, analyze_file, analyze_with_brep, page, table};
use std::ffi::OsStr;
use std::process::Command;

fn cli(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_machinability"))
        .args(args)
        .env_remove("NO_COLOR")
        .output()
        .expect("run");
    assert!(
        out.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("utf-8")
}

fn d(rule: &str, severity: Severity, count: usize, points: f64) -> Deduction {
    Deduction {
        rule_id: rule.into(),
        title: rule.into(),
        severity,
        count,
        problems: 1,
        points,
    }
}

#[test]
fn points_are_whole_when_whole_and_else_one_decimal() {
    assert_eq!(points(8.0), "8");
    assert_eq!(points(50.0), "50");
    assert_eq!(points(0.0), "0");
    assert_eq!(points(31.25), "31.3", "half up at the tenth, as the page");
    assert_eq!(points(13.333), "13.3");
    assert_eq!(points(7.96), "8", "rounds to a whole number: no 8.0");
    assert_eq!(short_id("MACH-SHARP-CORNER"), "SHARP-CORNER");
    assert_eq!(short_id("OTHER"), "OTHER");
}

#[test]
fn the_total_says_when_the_cap_applied() {
    let many = [
        d("MACH-A", Severity::WillFail, 11, 50.0),
        d("MACH-B", Severity::WillFail, 8, 50.0),
        d("MACH-C", Severity::Costly, 10, 47.0),
    ];
    let t = Total::of(&many);
    assert_eq!((t.findings, t.capped()), (29, true));
    assert_eq!(t.points_text(), "147 (capped at 100)");
    let few = Total::of(&many[..1]);
    assert_eq!((few.capped(), few.points_text()), (false, "50".to_string()));
    let s = table::text(&many, Paint(false));
    assert!(s.contains("147 (capped at 100)"), "{s}");
    assert!(table::markdown(&many).contains("**147 (capped at 100)**"));
    assert!(table::html(&many, |_| None).contains("147 (capped at 100)"));
}

#[test]
fn colour_is_for_a_terminal_without_no_color_only() {
    assert!(Paint::wanted(true, None));
    assert!(!Paint::wanted(false, None), "piped: no colour");
    assert!(!Paint::wanted(true, Some(OsStr::new("1"))), "NO_COLOR set");
    assert!(
        Paint::wanted(true, Some(OsStr::new(""))),
        "an empty NO_COLOR does not count"
    );
    let rows = [d("MACH-A", Severity::WillFail, 1, 25.0)];
    assert!(table::text(&rows, Paint(true)).contains("\x1b[31m\u{25cf}\x1b[0m"));
    assert!(!table::text(&rows, Paint(false)).contains('\x1b'));
}

#[test]
fn every_part_has_sorted_rows_with_rule_titles() {
    let exp = expected();
    let rules: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(data("rules.json")).expect("rules.json"))
            .expect("rules parse");
    for name in exp["parts"].as_object().expect("parts").keys() {
        let a = analyze_file(
            &data(&format!("parts/{name}.brep.json")),
            &Settings::default(),
        )
        .expect("analysis");
        for x in &a.deductions {
            assert_eq!(x.title, rules["rules"][&x.rule_id]["title"], "{name}");
            let worst = a
                .report
                .findings
                .iter()
                .filter(|f| f.rule_id == x.rule_id)
                .map(|f| f.severity)
                .min();
            assert_eq!(
                Some(x.severity),
                worst,
                "{name} {}: worst severity",
                x.rule_id
            );
        }
        for w in a.deductions.windows(2) {
            let key = |x: &Deduction| (-x.points, x.severity, x.rule_id.clone());
            assert!(
                key(&w[0]).partial_cmp(&key(&w[1])) != Some(std::cmp::Ordering::Greater),
                "{name}: {} before {}",
                w[0].rule_id,
                w[1].rule_id
            );
        }
    }
}

#[test]
fn cli_text_is_the_mockup_layout() {
    let part = data("parts/slot_plate.brep.json");
    // The six sides, as in expected.json: from the top only the thin wall is not found.
    let s = cli(&[
        "analyze",
        &part,
        "--directions",
        "6",
        "--material",
        "titanium-6al4v",
    ]);
    let lines: Vec<&str> = s.lines().collect();
    assert!(
        lines[0].starts_with("slot_plate.brep.json  -  score "),
        "{}",
        lines[0]
    );
    assert!(
        lines[1].starts_with("1 setup (from top) | 120.0 x 80.0 x 4.0 mm | "),
        "{}",
        lines[1]
    );
    assert!(
        lines[1].ends_with("| titanium-6al4v | tool radius 3 mm"),
        "{}",
        lines[1]
    );
    assert!(!s.contains('\x1b'), "piped: no colour");
    // The table: header, three rules sorted by points off, the line and the Total row.
    let head = lines
        .iter()
        .position(|l| l.trim_start().starts_with("Rule"))
        .expect("head");
    let end = head
        + lines[head..]
            .iter()
            .position(|l| l.trim_start().starts_with("Total"))
            .expect("total");
    // A long title wraps onto a line of its own ("or needs care", CamCraftLabs#289); the rows
    // are the lines that start with a heading, a dot, the rule line or Total.
    assert!(
        lines[head..end].iter().any(|l| l.trim() == "or needs care"),
        "the wrapped title"
    );
    let table: Vec<&str> = lines[head..=end]
        .iter()
        .copied()
        .filter(|l| {
            let t = l.trim_start();
            t.starts_with("Rule")
                || t.starts_with('\u{25cf}')
                || t.starts_with('\u{2500}')
                || t.starts_with("Total")
        })
        .collect();
    assert_eq!(table.len(), 6, "{table:?}");
    assert!(
        table[1].contains("\u{25cf} Sharp inside corner") && table[1].contains(" SHARP-CORNER ")
    );
    assert!(table[2].contains("Work material is slow to cut") && table[2].ends_with("19.2"));
    assert!(table[3].contains("Thin wall or floor") && table[3].ends_with(" 8"));
    assert!(table[5].trim_start().starts_with("Total") && table[5].ends_with("58.4"));
    assert!(
        !table.iter().any(|l| l.contains("MACH-")),
        "short ids in the table"
    );
    // Right-aligned: every number column ends where its heading ends.
    let right = table[0].chars().count();
    for l in &table[1..] {
        assert_eq!(l.chars().count(), right, "right-aligned: {l:?}");
    }
    // Grouped: one card for the 72 corners, its places cut short, fixes numbered.
    assert!(
        s.contains("CANNOT BE MADE  Sharp inside corner  (72 places)"),
        "{s}"
    );
    assert_eq!(s.matches("CANNOT BE MADE").count(), 1);
    // The Where line wraps; the hint may start a new line.
    let flat = s.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(flat.contains("; ... (--all to list)"), "{s}");
    assert!(s.contains("  Fix:      1. ") && s.contains("            2. "));
    assert!(s.contains("               - The mating part"));
    assert!(s.contains("  Sources:  [1] ") && s.contains("(--sources to print them)"));
    assert!(!s.contains("\nSources\n"));
}

#[test]
fn all_lists_every_place_and_sources_prints_them() {
    let part = data("parts/slot_plate.brep.json");
    let s = cli(&["analyze", &part, "--all", "--sources"]);
    assert!(!s.contains("--all to list") && !s.contains("--sources to print"));
    assert!(
        s.contains("  Where:    1. ") && s.contains("           72. "),
        "{s}"
    );
    let tail = s.split("\nSources\n").nth(1).expect("a Sources section");
    assert!(tail.starts_with("  [1] "), "{tail}");
    let n = tail.lines().count();
    assert!(s.contains(&format!("[{n}]")) && !s.contains(&format!("[{}]", n + 1)));
}

#[test]
fn markdown_all_lists_every_place_and_sources_prints_them() {
    let part = data("parts/slot_plate.brep.json");
    let short = cli(&["analyze", &part, "--format", "markdown"]);
    assert!(short.contains("; ... (--all to list)"), "{short}");
    assert!(!short.contains("### Sources"), "{short}");
    let s = cli(&[
        "analyze",
        &part,
        "--format",
        "markdown",
        "--all",
        "--sources",
    ]);
    assert!(!s.contains("--all to list"), "{s}");
    // The 72 corners as a numbered list under Where.
    assert!(s.contains("- **Where:**\n  1. edge between face "), "{s}");
    assert!(s.contains("\n  72. edge between face "), "{s}");
    assert!(!s.contains("\n  73. "), "{s}");
    let tail = s
        .split("\n### Sources\n\n")
        .nth(1)
        .expect("a Sources section");
    assert!(tail.starts_with("1. "), "{tail}");
    let n = tail.lines().count();
    assert!(s.contains(&format!("[{n}]")) && !s.contains(&format!("[{}]", n + 1)));
}

/// A title longer than the title column wraps: the rest goes on the next line, four spaces in,
/// as "    reach" in the mockup; the numbers stay on the first line.
#[test]
fn a_long_title_wraps_onto_the_next_line() {
    let a = analyze_file(&data("parts/odd_hole.brep.json"), &Settings::default()).expect("a");
    let long = a
        .deductions
        .iter()
        .find(|x| x.rule_id == "MACH-HOLE-SIZE")
        .expect("the hole size row");
    assert!(long.title.chars().count() > 29, "{}", long.title);
    let s = table::text(&a.deductions, Paint(false));
    let lines: Vec<&str> = s.lines().collect();
    let id = format!(" {} ", short_id(&long.rule_id));
    let i = lines.iter().position(|l| l.contains(&id)).expect("row");
    let first = lines[i]
        .split(&id)
        .next()
        .and_then(|t| t.trim().strip_prefix("\u{25cf} "))
        .expect("dot and title");
    let next = lines[i + 1];
    assert!(
        next.starts_with("    ") && !next.starts_with("     "),
        "{next:?}"
    );
    assert_eq!(format!("{} {}", first.trim(), next.trim()), long.title);
    assert!(lines[i].ends_with(&format!(" {}", points(long.points))));
    assert_eq!(lines[i].chars().count(), lines[0].chars().count());
}

#[test]
fn colour_text_marks_headings_and_dots() {
    let a = analyze_file(&data("parts/deep_hole.brep.json"), &Settings::default()).expect("a");
    let o = Options {
        paint: Paint(true),
        ..Options::default()
    };
    let s = textout::text(&a, o);
    assert!(s.contains("\x1b[1;33mCOSTLY\x1b[0m"), "{s}");
    assert!(
        s.contains("\x1b[34m\u{25cf}\x1b[0m"),
        "the note dot is blue"
    );
    assert!(!textout::text(&a, Options::default()).contains('\x1b'));
}

#[test]
fn cli_markdown_has_the_same_layout() {
    let part = data("parts/deep_hole.brep.json");
    let s = cli(&["analyze", &part, "--format", "markdown"]);
    assert!(s.starts_with("## deep_hole.brep.json  -  score "), "{s}");
    assert!(s.contains("| Rule | Id | Findings | Points off |\n|:--|:--|--:|--:|\n"));
    assert!(
        s.contains("| \u{25cf} Deep hole | `HOLE-DEEP` | 1 | 8 |"),
        "{s}"
    );
    assert!(s.contains("| **Total** | | **2** | **10** |"), "{s}");
    assert!(s.contains("### COSTLY Deep hole  "));
    assert!(s.contains("- **Fix:**\n  1. "));
    assert!(s.contains("- **Sources:** [1]"));
    let json = cli(&["analyze", &part, "--format", "json"]);
    let v: serde_json::Value = serde_json::from_str(&json).expect("json");
    assert_eq!(v["deductions"][0]["title"], "Deep hole");
    assert_eq!(v["deductions"][0]["severity"], "costly");
    assert!(
        v["report"]["findings"]
            .as_array()
            .is_some_and(|f| f.len() == 2)
    );
}

#[test]
fn the_page_table_links_each_title_to_its_first_finding() {
    let exp = expected();
    for name in exp["parts"].as_object().expect("parts").keys() {
        let (b, a) = analyze_with_brep(
            &data(&format!("parts/{name}.brep.json")),
            &Settings::default(),
        )
        .expect("analysis");
        let p = page::html(&b, &a);
        if a.deductions.is_empty() {
            assert!(!p.contains("class=\"deductions\""), "{name}");
            continue;
        }
        assert!(
            p.contains("<th class=\"num\">Problems</th><th class=\"num\">Places</th><th class=\"num\">Points off</th>"),
            "{name}"
        );
        assert!(p.contains("<tfoot><tr><th>Total</th>"), "{name}");
        for x in &a.deductions {
            // The card of the rule's first problem (CamCraftLabs#263), numbered as on the page.
            let g = a
                .groups
                .iter()
                .find(|g| g.rule_id == x.rule_id)
                .expect("problem");
            let link = format!("<a href=\"#f{}\">{}</a>", g.id + 1, x.title);
            assert!(p.contains(&link), "{name}: {link}");
            assert!(
                p.contains(&format!(
                    "<li class=\"f {}\" id=\"f{}\">",
                    page::class(g.severity),
                    g.id + 1
                )),
                "{name}: target"
            );
            assert!(p.contains(&format!("<td class=\"num\">{}</td>", points(x.points))));
        }
    }
}
