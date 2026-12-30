//! `mold render` and its page (CamCraftLabs#237): the picture marks each finding, the page lists
//! every problem with the findings marked on the part and the mold pieces drawn, and it has no
//! script and makes no outside request, as machinability's page.

mod common;
mod make_common;

use common::{data, expected, file_of, names, settings};
use machinability::render::{View, colour, esc, hex};
use mold::page::{html, numbers};
use mold::picture::{KINDS, kind, part_svg};
use std::process::Command;

fn mold(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_mold"))
        .args(args)
        .output()
        .expect("run mold");
    (
        o.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

/// The page above its findings: the pictures of the part and of the mold. The cards below have
/// their own pictures (CamCraftLabs#428).
fn above_findings(p: &str) -> &str {
    p.split("<h2>Findings").next().unwrap_or("")
}

/// The pictures of the cards: a close-up of the part for each problem of the part check, and a
/// sketch for each rule that has one.
fn card_pictures(groups: &[machinability::groups::Group], part: usize) -> usize {
    groups
        .iter()
        .map(|g| {
            usize::from(g.findings[0] < part)
                + usize::from(mold::cards::sketch(&g.rule_id).is_some())
        })
        .sum()
}

/// No script, and no address outside a source link but the SVG namespace name (not a request).
fn assert_static(name: &str, p: &str) {
    // CamCraftLabs#1106: each text can get the marks of a right-to-left page.
    assert!(findings::bidi::unmarked(p).is_empty(), "{name}: an entity");
    assert!(
        p.contains(
            "Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'\""
        ),
        "{name}: policy"
    );
    assert!(!p.contains("<script") && !p.contains("<img") && !p.contains("<link"));
    assert!(
        !p.contains("url(") && !p.contains("@import"),
        "{name}: css request"
    );
    let mut rest = p;
    let mut outside = String::new();
    while let Some(i) = rest.find("<a href=") {
        outside.push_str(&rest[..i]);
        rest = rest[i..].split_once("</a>").map_or("", |(_, r)| r);
    }
    outside.push_str(rest);
    assert_eq!(
        outside.matches("://").count(),
        outside.matches("http://www.w3.org/2000/svg").count(),
        "{name}: an address outside a link"
    );
}

#[test]
fn every_test_part_gives_a_static_page_with_its_findings_marked() {
    let exp = expected();
    for name in names() {
        let want = &exp["parts"][&name];
        let path = data(&format!("parts/{}.brep.json", file_of(&name, want)));
        let b = machinability::reader::load(&path).expect("part");
        let c = mold::check(&path, &b, &settings(want)).expect("check");
        let p = html(&b, &c, None);
        assert_static(&name, &p);
        let n = c.report.findings.len();
        // Two pictures of the part, a dot for each finding in each.
        let top = above_findings(&p);
        assert_eq!(top.matches("<svg").count(), 2, "{name}: pictures");
        assert_eq!(top.matches("<circle").count(), 2 * n, "{name}: dots");
        let (groups, _) = machinability::groups::group(&c.report.findings);
        // Every rule of the part check has its close-up and its sketch.
        assert_eq!(card_pictures(&groups, n), 2 * groups.len(), "{name}");
        assert_eq!(p.matches("<svg").count(), 2 + 2 * groups.len(), "{name}");
        assert_eq!(
            p.matches(r#"<li class="f "#).count(),
            groups.len(),
            "{name}: cards"
        );
        for f in &c.report.findings {
            assert!(p.contains(&esc(&f.rule_id)), "{name}: {}", f.rule_id);
            for g in &f.suggestions {
                assert!(p.contains(&esc(&g.fix)), "{name}: {}", g.fix);
            }
        }
        assert_eq!(
            p.contains("No machine was given"),
            c.cast.is_none(),
            "{name}"
        );
        assert_eq!(p.contains("<p>Injection molding along"), c.cast.is_none());
        // The page names the file, never its folder.
        assert!(
            !p.contains(env!("CARGO_MANIFEST_DIR")),
            "{name}: local folder"
        );
    }
}

#[test]
fn the_page_draws_the_mold_pieces_of_each_stored_case() {
    for (case, part, machine, material, _) in make_common::CASES {
        let m = make_common::made(part, machine, material, false);
        let b = make_common::part(part);
        let p = html(&b, &m.check, Some(&m));
        assert_static(case, &p);
        // Two pictures of the part, then the open mold and the mold from the top.
        let top = above_findings(&p);
        assert_eq!(top.matches("<svg").count(), 4, "{case}");
        assert!(p.contains("the moving half lifted off"), "{case}");
        assert_eq!(
            p.matches("<line class=\"mv-line\"").count(),
            2 * 24,
            "{case}: block edges"
        );
        for k in KINDS {
            assert!(
                p.contains(&format!("class=\"sw k-{}\"", k.key)),
                "{case}: legend"
            );
        }
        for c in &m.plan.cuts {
            assert!(
                p.contains(&format!("<td>{}</td>", esc(&c.piece))),
                "{case}: {}",
                c.piece
            );
        }
        for n in &m.plan.notes {
            assert!(p.contains(&esc(n)), "{case}: note");
        }
        // Every finding of the mold (check, shot, clamp, flow, size) has its card.
        for f in &m.report.findings {
            assert!(p.contains(&esc(&f.rule_id)), "{case}: {}", f.rule_id);
        }
        let (groups, _) = machinability::groups::group(&m.report.findings);
        assert_eq!(
            p.matches(r#"<li class="f "#).count(),
            groups.len(),
            "{case}"
        );
        let own = card_pictures(&groups, m.check.report.findings.len());
        assert_eq!(p.matches("<svg").count(), 4 + own, "{case}: card pictures");
        // Each kind of piece is drawn in its own colour (shaded, so look for the hue's ratio). A
        // gravity mold has no ejector pins (CamCraftLabs#235), so none are drawn.
        for (i, k) in KINDS.iter().enumerate().skip(1) {
            let c = k.colour.expect("colour");
            let want = !(i == kind("MOLD-EJECT") && m.plan.pins.is_empty());
            assert_eq!(has_shade(top, c), want, "{case}: {} drawn: {want}", k.key);
        }
        assert!(!p.contains("No machine was given"));
    }
}

/// True when some polygon fill is `c` scaled by the picture's shading (0.65 to 1).
fn has_shade(svg: &str, c: (u8, u8, u8)) -> bool {
    svg.split("fill=\"#").skip(1).any(|f| {
        let h = |i: usize| {
            f.get(i..i + 2)
                .and_then(|x| u8::from_str_radix(x, 16).ok())
                .map(f64::from)
        };
        let (Some(r), Some(g), Some(b)) = (h(0), h(2), h(4)) else {
            return false;
        };
        let (cr, cg, cb) = (f64::from(c.0), f64::from(c.1), f64::from(c.2));
        let k = if cr > 0.0 { r / cr } else { g / cg };
        (0.62..=1.0).contains(&k)
            && (r - cr * k).abs() <= 2.0
            && (g - cg * k).abs() <= 2.0
            && (b - cb * k).abs() <= 2.0
    })
}

#[test]
fn dots_carry_the_card_numbers_and_marked_faces_their_severity() {
    let path = data("parts/boss.brep.json");
    let b = machinability::reader::load(&path).expect("part");
    let m = make_common::made("boss", "pim-150a", "ps", false);
    let nums = numbers(&m.report.findings, &m.check);
    assert_eq!(nums.len(), m.check.report.findings.len());
    let s = part_svg(&b, &m.check, &nums, View::Iso, "boss.brep.json");
    assert_eq!(s.matches("<circle").count(), nums.len());
    for (f, n) in m.check.report.findings.iter().zip(&nums) {
        assert!(
            s.contains(&format!("<title>{n} {}: ", f.rule_id)),
            "dot {n} {}",
            f.rule_id
        );
        assert!(has_shade(&s, colour(f.severity)), "{}", f.rule_id);
        assert!(s.contains(&format!(r##"r="10" fill="{}""##, hex(colour(f.severity)))));
    }
    let p = html(&b, &m.check, Some(&m));
    for n in &nums {
        assert!(p.contains(&format!("\">{n}</span><strong>")), "card {n}");
    }
}

#[test]
fn render_prints_the_picture_or_the_page() {
    let part = data("parts/undercut.brep.json");
    let (code, out, err) = mold(&["render", &part]);
    assert_eq!(code, 0, "{err}");
    assert!(out.starts_with("<svg") && out.contains("<circle"), "{out}");
    let (code, top, _) = mold(&["render", &part, "--view", "top", "--material", "abs"]);
    assert_eq!(code, 0);
    assert!(top.contains("Top view") && top != out);
    let (code, page, err) = mold(&["render", &part, "--page"]);
    assert_eq!(code, 0, "{err}");
    assert!(page.starts_with("<!DOCTYPE html>") && page.contains("No machine was given"));
    let clean = data("parts/clean.brep.json");
    let args = [
        "render",
        &clean,
        "--page",
        "--machine",
        "morgan-g100t",
        "--shrink",
        "1.5",
    ];
    let (code, page, err) = mold(&args);
    assert_eq!(code, 0, "{err}");
    assert_static("clean", &page);
    assert!(page.contains("1.50 % shrinkage") && page.contains("morgan-g100t"));
    let (code, page, err) = mold(&[
        "render",
        &clean,
        "--page",
        "--process",
        "gravity-permanent",
        "--material",
        "bronze",
    ]);
    assert_eq!(code, 0, "{err}");
    assert!(page.contains("<p>Gravity, permanent metal mold") && page.contains("CAST-DRAFT"));
}

#[test]
fn render_refuses_bad_options() {
    let part = data("parts/clean.brep.json");
    let bad: [(&[&str], &str); 9] = [
        (&["--page", "--view", "top"], "--view does not apply"),
        (&["--machine", "tormach"], "apply with --page"),
        (&["--shrink", "1"], "apply with --page"),
        (&["--page", "--machine", "lathe"], "use one of"),
        (
            &["--page", "--machine", "tormach", "--shrink", "x"],
            "--shrink",
        ),
        (&["--view", "sideways"], "view 'sideways'"),
        (&["--page", "--process", "gravity-sand"], "give the metal"),
        (
            &[
                "--page",
                "--process",
                "gravity-sand",
                "--material",
                "bronze",
                "--machine",
                "tormach",
            ],
            "does not apply with --process",
        ),
        (
            &["--page", "--machine", "tormach", "--pull", "+x"],
            "+Z only",
        ),
    ];
    for (extra, msg) in bad {
        let mut a = vec!["render", part.as_str()];
        a.extend_from_slice(extra);
        let (code, out, err) = mold(&a);
        assert_eq!(code, 2, "{extra:?}");
        assert!(
            err.starts_with("mold: ") && err.contains(msg),
            "{extra:?}: {err}"
        );
        assert!(out.is_empty(), "{extra:?}");
    }
    let (code, _, err) = mold(&["render"]);
    assert_eq!((code, err.contains("mold render")), (2, true), "{err}");
}
