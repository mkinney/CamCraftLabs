//! The toolpath view of a card with CamCraft's own render (CamCraftLabs#183):
//! the block plots stay side by side, the PNG pairs are listed by name with
//! the card's notes, and a card of an earlier build (no images, no notes)
//! reads as before.

use std::path::PathBuf;

use review_card::card::Tree;
use review_card::render::{CaseRenders, OpRender, PNG_SIGNATURE, Renders};
use review_card::{Inputs, build, card_dir, render, write};
use review_tui::app::load;
use review_tui::plots::plot_lines;

const P: &str = "examples/catalog/2d/slots/slots.nc";
const CASE: &str = "examples/catalog/2d/slots";

fn op(key: &str, tag: Option<u8>) -> OpRender {
    OpRender {
        key: key.to_string(),
        params: "{}".to_string(),
        png: tag.map(|t| {
            let mut p = PNG_SIGNATURE.to_vec();
            p.push(t);
            p
        }),
        refused: tag.is_none().then(|| "posed program".to_string()),
    }
}

fn card(tag: &str, renders: Option<(Renders, Renders)>) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("review-tui-images-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let base: Tree = [(P.to_string(), "G1 X1 Y1\n".to_string())].into();
    let head: Tree = [(P.to_string(), "G1 X2 Y2\n".to_string())].into();
    let hd = "ab".repeat(20);
    let (mut c, files) = build(&Inputs {
        pr: 5,
        head: &hd,
        base: "b",
        base_tree: &base,
        head_tree: &head,
        pr_json: None,
        lint: None,
        formula_findings: None,
        formula_findings_base: None,
        collaborators: None,
        clcheck_report: None,
    })
    .expect("build");
    let cd = card_dir(&dir, 5, &hd);
    if let Some((b, h)) = renders {
        let images = render::attach(&mut c, &b, &h);
        render::write(&cd, &images).expect("images");
    }
    write(&cd, &c, &files).expect("write");
    dir
}

#[test]
fn image_pairs_and_notes_are_listed_under_the_plots() {
    let b: Renders = [(
        CASE.to_string(),
        CaseRenders {
            ops: vec![op("Face1", Some(1)), op("Slot1", Some(2))],
            error: None,
        },
    )]
    .into();
    let h: Renders = [(
        CASE.to_string(),
        CaseRenders {
            ops: vec![op("Face1", Some(1)), op("Slot1", None)],
            error: None,
        },
    )]
    .into();
    let dir = card("pairs", Some((b, h)));
    let (entries, _) = load(&dir).expect("load");
    assert_eq!(entries[0].card.pictures.status, "image");
    let lines = plot_lines(&entries[0]);
    let text = lines.join("\n");
    assert!(text.contains(&format!("=== {P}")), "{text}");
    assert!(!text.contains("unpaired"), "{text}");
    assert!(
        text.contains("CamCraft render, stock after each changed operation: 1 pair(s)"),
        "{text}"
    );
    assert!(
        text.contains("images/examples__catalog__2d__slots__01-Slot1.before.png  images/examples__catalog__2d__slots__01-Slot1.after.png"),
        "{text}"
    );
    assert!(
        text.contains(&format!("note: {CASE} Slot1: after: posed program")),
        "{text}"
    );
    assert!(
        !text.contains("Face1"),
        "an unchanged operation has no pair: {text}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_card_without_images_shows_only_its_plots() {
    let dir = card("plain", None);
    let (entries, _) = load(&dir).expect("load");
    assert_eq!(entries[0].card.pictures.status, "text");
    let text = plot_lines(&entries[0]).join("\n");
    assert!(text.contains(&format!("=== {P}")), "{text}");
    assert!(!text.contains("CamCraft render"), "{text}");
    std::fs::remove_dir_all(&dir).unwrap();
}
