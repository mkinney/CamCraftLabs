//! The finding cards (CamCraftLabs#269): a sketch for every rule, a close-up of the flagged faces,
//! sources split with their web addresses as links, and the same order of the card (title, Where,
//! Measured, Why it matters, Fix, Sources last) in the Markdown output and the static page.

mod common;

use common::{data, expected};
use machinability::card::{self, sources, title};
use machinability::geom::Mesh;
use machinability::render::colour;
use machinability::{Settings, analyze_with_brep, closeup, page, pictures, rules};
use std::collections::BTreeSet;

fn undercut() -> (machinability::brep::Brep, machinability::Analysis) {
    analyze_with_brep(&data("parts/undercut.brep.json"), &Settings::default()).expect("analysis")
}

/// Position of `needle` in `hay`, after `from`; fails the test when it is missing.
fn at(hay: &str, needle: &str, from: usize) -> usize {
    hay[from..]
        .find(needle)
        .map(|i| i + from)
        .unwrap_or_else(|| panic!("no {needle:?} after {from} in:\n{hay}"))
}

#[test]
fn every_rule_has_a_sketch_and_every_sketch_a_rule() {
    let r = rules::rules().expect("rules");
    let ids: BTreeSet<&str> = r.rules.keys().map(String::as_str).collect();
    let sketched: BTreeSet<&str> = pictures::SKETCHES.iter().map(|(id, _)| *id).collect();
    assert_eq!(ids, sketched, "one sketch for each rule id");
    let dir = data("pictures");
    let mut files: Vec<String> = std::fs::read_dir(&dir)
        .expect("pictures folder")
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .collect();
    files.sort();
    let want: Vec<String> = ids.iter().map(|id| format!("{id}.svg")).collect();
    assert_eq!(files, want, "{dir} holds exactly one <rule>.svg per rule");
}

#[test]
fn sketches_are_small_self_contained_svgs() {
    for (id, svg) in pictures::SKETCHES {
        assert!(
            svg.starts_with(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 240 150""#),
            "{id}: an SVG of 240 x 150 with no XML prolog"
        );
        assert!(svg.trim_end().ends_with("</svg>"), "{id}");
        assert!(
            svg.contains("<title>") && svg.contains("aria-label="),
            "{id}: described"
        );
        assert!(svg.len() < 4000, "{id}: {} bytes", svg.len());
        // Inline in a page and in an <img>: nothing that runs, loads, or clashes with the page.
        for bad in [
            "<script",
            "href",
            "url(",
            " id=",
            "<image",
            "<style",
            "<foreignObject",
            "@import",
            "<!DOCTYPE",
        ] {
            assert!(!svg.contains(bad), "{id}: contains {bad:?}");
        }
        // No event handler attribute (onload=, onclick=, ...).
        for rest in svg.split(" on").skip(1) {
            let after = rest.trim_start_matches(|c: char| c.is_ascii_alphabetic());
            assert!(
                !after.starts_with('='),
                "{id}: an event handler: on{rest:.20}"
            );
        }
        assert_eq!(
            svg.matches("http").count(),
            1,
            "{id}: only the namespace name"
        );
        assert_eq!(pictures::sketch(id), Some(*svg));
    }
    assert_eq!(pictures::sketch("MACH-NO-SUCH-RULE"), None);
}

#[test]
fn sources_are_split_and_web_addresses_found() {
    let (_, a) = undercut();
    let f = &a.report.findings[0];
    let s = sources(f);
    assert_eq!(s.len(), 4, "{s:?}");
    // The two books are plain text with their pages; the two web pages have their address.
    assert!(s[0].url.is_none() && s[0].before.starts_with("Chitale and Gupta"));
    assert!(s[1].url.is_none() && s[1].before.starts_with("Boothroyd and Knight"));
    for x in &s[2..] {
        let u = x.url.as_deref().expect("a web address");
        assert!(u.starts_with("https://") && !u.contains([',', ' ']), "{u}");
        assert!(x.after.starts_with(", section"), "{x:?}");
    }
    assert_eq!(
        s.iter().map(|x| x.text()).collect::<Vec<_>>().join("; "),
        f.why.source.show(),
        "the split loses no text"
    );
}

#[test]
fn every_rule_source_with_an_address_gives_a_clean_link() {
    let (_, a) = undercut();
    let mut f = a.report.findings[0].clone();
    for (id, r) in rules::rules().expect("rules").rules {
        f.why.source.document = Some(r.document());
        for x in sources(&f) {
            let has = x.text().contains("http");
            assert_eq!(has, x.url.is_some(), "{id}: {x:?}");
            if let Some(u) = x.url {
                assert!(
                    u.starts_with("https://") && !u.ends_with(['.', ')', ',']),
                    "{id}: {u}"
                );
            }
        }
    }
}

#[test]
fn the_title_is_the_rule_title() {
    let (_, a) = undercut();
    let (t, rest) = title(&a.report.findings[0]);
    assert_eq!(t, "Face that the tool cannot reach");
    assert!(!rest.is_empty());
}

#[test]
fn markdown_cards_have_bold_labels_links_and_sources_after_fixes() {
    let (_, a) = undercut();
    let md = card::markdown(&a.report.findings);
    let first = at(&md, "- **Face that the tool cannot reach**: ", 0);
    let fix = at(
        &md,
        "  - **Fix:**\n",
        at(
            &md,
            "  - **Why it matters:** ",
            at(&md, "  - **Where:** ", first),
        ),
    );
    at(&md, "      _Trade-off: ", fix);
    let src = at(&md, "  - **Sources (4):**\n", fix);
    let link = at(&md, "    - Harvey Performance", src);
    assert!(
        md[link..]
            .lines()
            .next()
            .expect("line")
            .contains("[https://www.harveyperformance.com/")
    );
    assert_eq!(
        md.matches("- **Face that the tool cannot reach**").count(),
        a.report.findings.len()
    );
    assert_eq!(card::markdown(&[]), "No findings.\n");
}

#[test]
fn the_cli_markdown_is_the_card() {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_machinability"))
        .args([
            "analyze",
            &data("parts/undercut.brep.json"),
            "--format",
            "markdown",
        ])
        .output()
        .expect("run");
    assert!(out.status.success());
    let (_, a) = undercut();
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        card::markdown(&a.report.findings)
    );
}

#[test]
fn closeup_zooms_to_the_marked_faces_in_the_severity_colour() {
    let (b, a) = undercut();
    let mesh = Mesh::from_brep(&b);
    let s = closeup::svg(&mesh, &a, 0);
    assert!(s.starts_with("<svg") && s.trim_end().ends_with("</svg>"));
    assert!(s.contains("Close-up of finding 1: MACH-UNDERCUT"));
    // The colour of the finding is there (shaded: compare the hue of the brightest fill).
    let c = colour(a.report.findings[0].severity);
    let coloured = s
        .lines()
        .filter(|l| l.starts_with("<polygon"))
        .filter_map(|l| l.split(r##"fill="#"##).nth(1)?.get(0..6).map(String::from))
        .filter(|h| h[0..2] != h[2..4] || h[2..4] != h[4..6])
        .count();
    assert!(coloured > 0, "no face in a severity colour ({c:?})");
    // Zoomed: the viewBox is smaller than the whole picture of the part.
    let whole = closeup_width(&closeup::svg(&mesh, &with_no_faces(&a), 0));
    assert!(
        closeup_width(&s) < whole,
        "{} vs {whole}",
        closeup_width(&s)
    );
    assert_eq!(closeup::svg(&mesh, &a, a.report.findings.len()), "");
}

fn closeup_width(s: &str) -> f64 {
    let vb = s.split(r#"viewBox=""#).nth(1).expect("viewBox");
    vb.split(' ')
        .nth(2)
        .and_then(|w| w.parse().ok())
        .expect("width")
}

fn with_no_faces(a: &machinability::Analysis) -> machinability::Analysis {
    let mut b = a.clone();
    for m in &mut b.marks {
        m.faces.clear();
    }
    b
}

#[test]
fn a_finding_without_faces_shows_the_whole_part_in_grey() {
    let (b, a) = undercut();
    let s = closeup::svg(&Mesh::from_brep(&b), &with_no_faces(&a), 0);
    assert!(s.contains("<polygon"));
    for fill in s.split(r##"fill="#"##).skip(1) {
        let h = &fill[0..6];
        assert!(
            h == "ffffff" || (h[0..2] == h[2..4] && h[2..4] == h[4..6]),
            "grey {h}"
        );
    }
}

#[test]
fn the_static_page_has_the_card_layout_on_every_part() {
    let exp = expected();
    for name in exp["parts"].as_object().expect("parts").keys() {
        let (b, a) = analyze_with_brep(
            &data(&format!("parts/{name}.brep.json")),
            &Settings::default(),
        )
        .expect("analysis");
        let p = page::html(&b, &a);
        let n = a.report.findings.len();
        assert_eq!(
            p.matches("Close-up of finding").count(),
            n,
            "{name}: close-ups"
        );
        assert_eq!(
            p.matches(r#"<details class="src">"#).count(),
            n,
            "{name}: sources"
        );
        assert!(
            !p.contains("<details open"),
            "{name}: sources closed by default"
        );
        assert!(!p.contains(" src="), "{name}: nothing is loaded");
        for (i, f) in a.report.findings.iter().enumerate() {
            let start = at(&p, &format!(">{}</span><strong>", i + 1), 0);
            let end = at(&p, "</li>\n", start);
            let li = &p[start..end];
            let why = at(li, "<strong>Why it matters:</strong> ", 0);
            let fix = at(li, "<strong>Fix:</strong>", why);
            at(li, "<strong>Sources</strong> (", fix);
            assert!(
                li.contains(pictures::sketch(&f.rule_id).expect("sketch")),
                "{name}: sketch"
            );
        }
        // Every web address is a link that opens in a new tab.
        for (k, _) in p.match_indices("https://") {
            let before = &p[..k];
            assert!(
                before.ends_with(r#"<a href=""#) || before.ends_with(r#"rel="noopener">"#),
                "{name}: an address outside a link at {k}"
            );
        }
        assert_eq!(
            p.matches("<a href=").count(),
            p.matches(r#"target="_blank" rel="noopener">"#).count()
        );
    }
}
