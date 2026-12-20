//! CamCraftLabs#337: the HTML page of a part with no findings says just "No problems found.",
//! has one plain picture of the part and no numbered-dot legend, and lists the checks that ran in
//! a closed disclosure; the page of a part with findings is unchanged.

mod common;

use common::data;
use machinability::page::html;
use machinability::summary::{checks_label, no_problems};
use machinability::{Analysis, Settings, analyze_with_brep};

const CLEAN: &str = "parts/clean.brep.json";
const SLOT: &str = "parts/deep_slot.brep.json";
const LEGEND: &str = "A numbered dot is a place of the problem below";

fn page(part: &str) -> (Analysis, String) {
    let (brep, a) = analyze_with_brep(&data(part), &Settings::default()).expect("analysis");
    let p = html(&brep, &a);
    (a, p)
}

/// The text between `from` and the next `to` after it.
fn between<'a>(s: &'a str, from: &str, to: &str) -> &'a str {
    let i = s.find(from).map_or(s.len(), |i| i + from.len());
    let rest = &s[i..];
    &rest[..rest.find(to).unwrap_or(rest.len())]
}

#[test]
fn a_clean_page_has_a_one_line_headline_one_plain_picture_and_a_closed_checks_list() {
    let (a, p) = page(CLEAN);
    assert!(a.report.findings.is_empty());
    // The headline is the one sentence, alone in its paragraph, right under "Findings".
    assert!(
        p.contains(&format!(
            "<h2>Findings</h2>\n<p class=\"clean\"><strong>{}</strong></p>\n",
            no_problems()
        )),
        "{p}"
    );
    assert!(
        !p.contains("Checked: "),
        "the checks are not in the headline"
    );
    assert!(
        !p.contains("all faces reachable"),
        "the setups line is above, not repeated"
    );
    // No dots, so no dot legend and no "second picture" text; one picture, labelled "The part".
    assert!(!p.contains(LEGEND));
    assert!(!p.contains("second picture"));
    assert!(!p.contains("<h2>Pictures</h2>"));
    assert!(p.contains("<h2>The part</h2>"));
    assert_eq!(p.matches("<svg").count(), 1);
    assert!(!p.contains("class=\"mv-num\""), "no numbered dot");
    // The checks: a closed disclosure (no `open`), one check per line, as many as ran.
    let label = checks_label(a.checks.len());
    assert!(
        p.contains(&format!(
            "<details class=\"checks\"><summary>{label}</summary><ul>"
        )),
        "{p}"
    );
    assert!(!p.contains("<details class=\"checks\" open"));
    let list = between(&p, "<details class=\"checks\">", "</details>");
    assert_eq!(list.matches("<li>").count(), a.checks.len());
    assert!(list.contains("<li>Sharp inside corner</li>"), "{list}");
    assert!(list.contains("<li>Deep hole</li>"), "{list}");
    // "Not checked" links to the notes at the end of the page.
    assert!(p.contains("<p>Not checked: see the <a href=\"#notes\">notes below</a>.</p>"));
    assert!(p.contains("id=\"notes\""));
    // No empty findings list.
    assert!(!p.contains("class=\"flist\""));
}

#[test]
fn a_page_with_findings_is_unchanged() {
    let (a, p) = page(SLOT);
    assert!(!a.report.findings.is_empty());
    assert!(p.contains("<h2>Pictures</h2>"));
    assert!(p.contains(LEGEND));
    assert!(p.contains("The second picture is the other corner"));
    assert!(p.contains(&format!("<h2>Findings: {}</h2>", a.problems)));
    assert!(p.contains("<ol class=\"flist\">"));
    assert!(p.contains("class=\"mv-num\""), "numbered dots");
    assert!(!p.contains(no_problems()));
    assert!(!p.contains("<details class=\"checks\">"));
    assert!(!p.contains("<h2>The part</h2>"));
}
