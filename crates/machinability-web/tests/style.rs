//! The close-up and the sketch of a finding card follow the theme on the web page too
//! (CamCraftLabs#270 item 4, for the pictures of CamCraftLabs#269): web/style.css maps every colour
//! of `machinability::pictures::PICTURE_COLOURS` to its variable, and the light set and both copies
//! of the dark set give each variable the table's value.

use machinability::pictures::PICTURE_COLOURS;

const CSS: &str = include_str!("../web/style.css");

/// The body of the first `{...}` block after `from`.
fn block<'a>(from: &str) -> &'a str {
    let at = CSS.find(from).unwrap_or_else(|| panic!("{from}")) + from.len();
    let open = at + CSS[at..].find('{').expect("block start") + 1;
    let close = open + CSS[open..].find('}').expect("block end");
    &CSS[open..close]
}

#[test]
fn every_picture_colour_is_mapped_in_the_finding_cards() {
    for c in PICTURE_COLOURS {
        for attr in ["fill", "stroke"] {
            let rule = format!(
                ".finding .pics svg [{attr}=\"{}\"] {{ {attr}: var(--{}); }}",
                c.drawn, c.var
            );
            assert!(CSS.contains(&rule), "style.css lacks: {rule}");
        }
    }
}

#[test]
fn the_picture_variables_have_the_table_values_in_both_themes() {
    let sets = [
        ("light", block("\n:root"), false),
        (
            "dark (system)",
            block(":root:not([data-theme=\"light\"])"),
            true,
        ),
        ("dark (chosen)", block(":root[data-theme=\"dark\"]"), true),
    ];
    for (name, body, dark) in sets {
        for c in PICTURE_COLOURS {
            let want = format!("--{}: {};", c.var, if dark { c.dark } else { c.light });
            assert!(body.contains(&want), "{name} set lacks {want}");
        }
    }
}

#[test]
fn the_pictures_are_inline_svg_not_images() {
    let js = include_str!("../web/findings.js");
    assert!(
        !js.contains("data:image/svg+xml"),
        "a picture as <img> cannot follow the theme"
    );
    assert!(
        js.contains("DOMParser"),
        "the picture is parsed into the page"
    );
    assert!(
        !CSS.contains(".pics img"),
        "no style left for picture images"
    );
}
