//! The card pictures of the part check (CamCraftLabs#428): a sketch for each rule, drawn in the
//! colours that the pages map to light and dark.

use machinability::pictures::PICTURE_COLOURS;
use mold::cards::{SKETCHES, sketch};

#[test]
fn every_rule_of_the_part_check_has_its_sketch() {
    let r = mold::rules::rules().expect("rules");
    let mut want: Vec<&str> = r
        .part_check()
        .map(|(id, _)| id)
        .chain(mold::cast::PART_RULES)
        .collect();
    want.sort_unstable();
    let have: Vec<&str> = SKETCHES.iter().map(|(id, _)| *id).collect();
    assert_eq!(have, want, "sorted, one for each rule");
    assert!(sketch("MOLD-SHOT").is_none());
}

#[test]
fn sketches_use_only_the_picture_colours_and_make_no_request() {
    for (id, svg) in SKETCHES {
        assert!(
            svg.starts_with("<svg ") && svg.contains(r#"viewBox="0 0 240 150""#),
            "{id}"
        );
        assert!(
            svg.contains(r#"role="img""#) && svg.contains("<title>"),
            "{id}"
        );
        assert!(!svg.contains("<script") && !svg.contains("href") && !svg.contains("<image"));
        assert_eq!(
            svg.matches("://").count(),
            1,
            "{id}: only the SVG namespace"
        );
        for c in svg.split("=\"#").skip(1) {
            let c = format!("#{}", c.split('"').next().unwrap_or(""));
            assert!(PICTURE_COLOURS.iter().any(|p| p.drawn == c), "{id}: {c}");
        }
    }
}
