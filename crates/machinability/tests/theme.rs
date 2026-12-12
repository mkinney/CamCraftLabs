//! Light and dark theme of the static page and the picture (CamCraftLabs#270): the page follows
//! `prefers-color-scheme` and the `data-theme` attribute the site's top bar sets
//! (CamCraftLabs#427), it has no script and no toggle of its own, every colour of its style is a variable or a
//! severity colour, its text pairs keep 4.5:1 in both sets, the picture background and dot rings
//! carry the theme classes, and each dot number keeps 4.5:1 against its dot. The browser half (the
//! page drawn light and dark in headless Chrome) is crates/machinability-web/web/theme-test.mjs.

mod common;

use common::data;
use findings::Severity;
use machinability::render::{View, colour, number_colour, svg};
use machinability::{Settings, analyze_with_brep, page, pictures};

/// Contrast ratio of two sRGB colours: (L1 + 0.05) / (L2 + 0.05) of the relative luminances.
fn ratio(a: (u8, u8, u8), b: (u8, u8, u8)) -> f64 {
    let lin = |c: u8| {
        let c = f64::from(c) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let lum = |(r, g, b): (u8, u8, u8)| 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

fn rgb(hex: &str) -> (u8, u8, u8) {
    let h = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).expect("hex");
    (h(1), h(3), h(5))
}

/// The value of `--name` in the first `{...}` block of `css` that starts at `from`.
fn var(css: &str, from: &str, name: &str) -> String {
    let block = &css[css.find(from).expect(from)..];
    let block = &block[..block.find('}').expect("block end")];
    let at = block.find(&format!("--{name}:")).expect(name) + name.len() + 3;
    block[at..at + 7].to_string()
}

const ALL: [Severity; 4] = [
    Severity::Unsafe,
    Severity::WillFail,
    Severity::Costly,
    Severity::Note,
];

#[test]
fn dot_numbers_keep_4_5_to_1_against_their_dot() {
    for s in ALL {
        let r = ratio(number_colour(s), colour(s));
        assert!(r >= 4.5, "{s:?}: {r:.2}");
    }
}

#[test]
fn the_page_text_keeps_4_5_to_1_in_the_light_and_the_dark_set() {
    let css = page::css();
    for (set, from) in [
        ("light", ":root{"),
        (
            "dark",
            "(prefers-color-scheme:dark){:root:not([data-theme=\"light\"]){",
        ),
    ] {
        let bg = rgb(&var(&css, from, "bg"));
        for name in ["text", "muted", "link"] {
            let r = ratio(rgb(&var(&css, from, name)), bg);
            assert!(r >= 4.5, "{set}: --{name} on --bg is {r:.2}");
        }
    }
    // The finding badges: the number on its severity colour, the same in both sets.
    for s in ALL {
        assert!(css.contains(&format!(
            "background:{};color:{}",
            machinability::render::hex(colour(s)),
            machinability::render::hex(number_colour(s))
        )));
    }
}

/// The finding cards (CamCraftLabs#269) after the merge with the theme: the sources box text and
/// links keep 4.5:1 on its own background in both sets, and outside the two variable sets and the
/// severity rules the style has no fixed colour.
#[test]
fn the_finding_cards_follow_the_theme() {
    let css = page::css();
    for (set, from) in [
        ("light", ":root{"),
        (
            "dark",
            "(prefers-color-scheme:dark){:root:not([data-theme=\"light\"]){",
        ),
    ] {
        let panel = rgb(&var(&css, from, "panel"));
        for name in ["muted", "link"] {
            let r = ratio(rgb(&var(&css, from, name)), panel);
            assert!(r >= 4.5, "{set}: --{name} on --panel is {r:.2}");
        }
    }
    let end = css.find("li.f.s-").expect("severity rules");
    let mut rest = css[..end].to_string();
    for from in [
        ":root{",
        "@media (prefers-color-scheme:dark){:root:not([data-theme=\"light\"]){",
        ":root[data-theme=\"dark\"]{",
    ] {
        let at = rest.find(from).expect(from);
        let close = at + rest[at..].find('}').expect("set end") + 1;
        let close = if from.starts_with("@media") {
            close + 1
        } else {
            close
        };
        rest.replace_range(at..close, "");
    }
    assert!(!rest.contains('#') && !rest.contains("rgb"), "{rest}");
    for rule in [
        ".to{display:block;color:var(--muted)",
        "background:var(--panel)",
    ] {
        assert!(rest.contains(rule), "{rule}");
    }
}

#[test]
fn the_page_follows_the_system_setting_and_the_theme_choice() {
    let (b, a) = analyze_with_brep(&data("parts/undercut.brep.json"), &Settings::default())
        .expect("analysis");
    let p = page::html(&b, &a);
    assert!(p.contains("@media (prefers-color-scheme:dark)"));
    // The shared top bar of the Labs site (CamCraftLabs#427) sets data-theme on <html> from the
    // visitor's saved choice; the page follows it, and the system setting shows through when the
    // visitor has not chosen (the media query excludes an explicit Light).
    assert!(p.contains(":root:not([data-theme=\"light\"])"));
    assert!(p.contains(":root[data-theme=\"dark\"]"));
    assert!(p.contains(":root[data-theme=\"light\"]{color-scheme:light}"));
    assert!(p.contains(r#"<meta name="color-scheme" content="light dark">"#));
    // The page itself adds no script and keeps no choice.
    assert!(!p.contains("<script") && !p.contains("localStorage"));
    // No colour in a style attribute: every colour comes from the style sheet.
    assert!(!p.contains("style=\""), "a style attribute is left");
    // Body, text, borders and the picture background are variables.
    for rule in [
        "color:var(--text);background:var(--bg)",
        ".mv-bg{fill:var(--pic-bg)}",
        ".mv-ring{stroke:var(--pic-bg)}",
    ] {
        assert!(p.contains(rule), "{rule}");
    }
}

/// The colours `fill="#rrggbb"` and `stroke="#rrggbb"` of an SVG, with the tag of each.
fn drawn_colours(svg: &str) -> Vec<(String, &'static str, String)> {
    let mut out = Vec::new();
    for tag in svg.split('<').skip(1) {
        let name: String = tag
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect();
        for attr in ["fill", "stroke"] {
            let key = format!(" {attr}=\"#");
            if let Some(at) = tag.find(&key) {
                let hex = &tag[at + key.len() - 1..at + key.len() + 6];
                out.push((name.clone(), attr, hex.to_string()));
            }
        }
    }
    out
}

fn mapped(drawn: &str, dark: bool) -> Option<&'static str> {
    pictures::PICTURE_COLOURS
        .iter()
        .find(|c| c.drawn == drawn)
        .map(|c| if dark { c.dark } else { c.light })
}

/// CamCraftLabs#270 item 4 for the pictures of CamCraftLabs#269: every colour that a sketch or the
/// close-up paper draws with has a variable, so no part of them stays light in the dark theme.
#[test]
fn every_colour_of_the_sketches_and_the_close_up_paper_follows_the_theme() {
    for (id, svg) in pictures::SKETCHES {
        for (tag, attr, hex) in drawn_colours(svg) {
            assert!(
                mapped(&hex, true).is_some(),
                "{id}: <{tag} {attr}={hex}> has no theme variable"
            );
        }
    }
    let (b, a) = analyze_with_brep(&data("parts/undercut.brep.json"), &Settings::default())
        .expect("analysis");
    let mesh = machinability::geom::Mesh::from_brep(&b);
    let c = machinability::closeup::svg(&mesh, &a, 0);
    let paper = drawn_colours(&c);
    assert_eq!(
        paper[0],
        ("rect".to_string(), "fill", "#ffffff".to_string())
    );
    assert_eq!(mapped("#ffffff", true), Some("#1f1f1f"));
}

/// Each label of a sketch keeps 4.5:1 on the paper in both themes (WCAG AA, as #270 asks).
#[test]
fn the_sketch_labels_keep_4_5_to_1_on_the_paper_in_both_themes() {
    let mut texts = 0;
    for dark in [false, true] {
        let paper = rgb(mapped("#ffffff", dark).expect("paper"));
        assert_eq!(dark, paper.0 < 0x80, "the paper is dark in the dark theme");
        for (id, svg) in pictures::SKETCHES {
            for (tag, attr, hex) in drawn_colours(svg) {
                if tag != "text" || attr != "fill" {
                    continue;
                }
                texts += 1;
                let ink = rgb(mapped(&hex, dark).expect("mapped"));
                let r = ratio(ink, paper);
                assert!(
                    r >= 4.5,
                    "{id} (dark {dark}): label {hex} on the paper is {r:.2}"
                );
            }
        }
    }
    assert!(texts > 100, "{texts} labels");
}

/// The static page maps the close-up and sketch colours in its `.cp` box, light and dark.
#[test]
fn the_static_page_themes_the_close_up_and_the_sketch() {
    let css = page::css();
    for c in pictures::PICTURE_COLOURS {
        for attr in ["fill", "stroke"] {
            let rule = format!(
                ".cp svg [{attr}=\"{}\"]{{{attr}:var(--{})}}",
                c.drawn, c.var
            );
            assert!(css.contains(&rule), "{rule}");
        }
        let light = format!("--{}:{};", c.var, c.light);
        let dark = format!(
            "@media (prefers-color-scheme:dark){{:root:not([data-theme=\"light\"]){{{}}}",
            pictures::picture_vars(true)
        );
        assert!(css.contains(&light), "{light}");
        assert!(css.contains(&dark) && dark.contains(&format!("--{}:{};", c.var, c.dark)));
        // The theme choice of the site's top bar (CamCraftLabs#427) carries the same dark set.
        assert!(css.contains(&format!(
            ":root[data-theme=\"dark\"]{{{}}}",
            pictures::picture_vars(true)
        )));
    }
    let (b, a) = analyze_with_brep(&data("parts/undercut.brep.json"), &Settings::default())
        .expect("analysis");
    let p = page::html(&b, &a);
    assert!(
        p.contains("<div class=\"cp\"><svg"),
        "the close-up is in the .cp box"
    );
}

#[test]
fn the_picture_carries_the_theme_classes() {
    let (b, a) = analyze_with_brep(&data("parts/undercut.brep.json"), &Settings::default())
        .expect("analysis");
    let s = svg(&b, &a, View::Iso);
    assert_eq!(s.matches(r#"<rect class="mv-bg""#).count(), 1);
    let n = a.report.findings.len();
    assert_eq!(s.matches(r#"class="mv-ring""#).count(), n);
    assert_eq!(s.matches(r#"<text class="mv-num""#).count(), n);
    // Alone (no page style), the picture is still on white.
    assert!(s.contains(r##"class="mv-bg" width="640" height="440" fill="#ffffff""##));
}

/// The `data-theme` attribute the site's top bar sets (CamCraftLabs#427) gives the page the same
/// colours as the system setting: the dark sets of the media query and of the attribute carry the
/// same variables and values, for the page and for the pictures, so the colours inside the report
/// pictures follow the bar's button in both themes.
#[test]
fn the_theme_choice_gives_the_same_colours_as_the_system_setting() {
    let css = page::css();
    let media = "(prefers-color-scheme:dark){:root:not([data-theme=\"light\"]){";
    for name in ["bg", "text", "muted", "link", "border", "pic-bg", "panel"] {
        assert_eq!(
            var(&css, media, name),
            var(&css, ":root[data-theme=\"dark\"]{", name),
            "--{name}: the dark set of the media query and of the attribute differ"
        );
    }
    let light = pictures::picture_vars(false);
    let dark = pictures::picture_vars(true);
    assert!(
        css.contains(&format!(":root{{{light}}}")),
        "the light picture set"
    );
    assert!(
        css.contains(&format!(
            "@media (prefers-color-scheme:dark){{:root:not([data-theme=\"light\"]){{{dark}}}"
        )),
        "the dark picture set under the media query"
    );
    assert!(
        css.contains(&format!(":root[data-theme=\"dark\"]{{{dark}}}")),
        "the dark picture set under the attribute"
    );
}
