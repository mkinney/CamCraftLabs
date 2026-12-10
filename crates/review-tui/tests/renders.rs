//! The toolpath view of a card with CamCraft's own render (CamCraftLabs#183):
//! the block plots stay side by side, the PNG pairs are listed by name with
//! the card's notes, and a card of an earlier build (no images, no notes)
//! reads as before.

use std::path::PathBuf;

use review_card::card::Tree;
use review_card::render::{CaseRenders, OpRender, PNG_SIGNATURE, Renders};
use review_card::{Inputs, build, card_dir, image, render, write};
use review_tui::app::load;
use review_tui::graphics::Protocol;
use review_tui::plots::{plot_lines, view};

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

fn card(tag: &str, png: bool, renders: Option<(Renders, Renders)>) -> PathBuf {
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
    // As `review-card build` does: the plot PNGs (CamCraftLabs#182) first,
    // then the render pairs.
    if png {
        let plots = image::add(&mut c, &base, &head).expect("plot pngs");
        image::write(&cd, &plots).expect("plot pngs");
    }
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
    let dir = card("pairs", false, Some((b, h)));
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
    let dir = card("plain", false, None);
    let (entries, _) = load(&dir).expect("load");
    assert_eq!(entries[0].card.pictures.status, "text");
    let text = plot_lines(&entries[0]).join("\n");
    assert!(text.contains(&format!("=== {P}")), "{text}");
    assert!(!text.contains("CamCraft render"), "{text}");
    std::fs::remove_dir_all(&dir).unwrap();
}

fn both() -> (Renders, Renders) {
    let one = |slot: u8| -> Renders {
        [(
            CASE.to_string(),
            CaseRenders {
                ops: vec![op("Face1", Some(1)), op("Slot1", Some(slot))],
                error: None,
            },
        )]
        .into()
    };
    (one(2), one(3))
}

#[test]
fn plot_pngs_and_render_pairs_in_one_card_stay_apart() {
    // review-card build adds the plot PNGs (CamCraftLabs#182) and then the
    // render pairs (CamCraftLabs#183): with a protocol the inline images
    // are the plot pair and then the render pair, each under its own title
    // (CamCraftLabs#135); without one, the block plot, then the render pair
    // listed by name.
    let dir = card("both", true, Some(both()));
    let (entries, _) = load(&dir).expect("load");
    let e = &entries[0];
    let f = &e.card.pictures.files;
    assert_eq!(f.len(), 6, "{f:?}");
    assert!(
        f[2].starts_with("plots/") && f[4].starts_with("images/"),
        "{f:?}"
    );
    let v = view(e, Some(Protocol::Kitty));
    assert_eq!(v.images.len(), 4, "{:?}", v.images);
    for p in &v.images[..2] {
        assert!(p.file.to_string_lossy().contains("/plots/"), "{p:?}");
    }
    for p in &v.images[2..] {
        assert!(p.file.to_string_lossy().contains("/images/"), "{p:?}");
    }
    let text = v.lines.join("\n");
    assert!(!text.contains("unpaired"), "{text}");
    assert_eq!(text.matches("=== ").count(), 2, "{text}");
    assert!(
        text.contains("CamCraft render, stock after each changed operation: 1 pair(s)"),
        "{text}"
    );
    // The image titles carry the names; the fallback's name list is not here.
    assert!(!text.contains("images/examples"), "{text}");
    // without a protocol: the block plot, then the render pair by name
    let text = view(e, None).lines.join("\n");
    assert_eq!(text.matches("=== ").count(), 1, "{text}");
    assert!(text.contains("01-Slot1.before.png"), "{text}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_render_pairs_show_inline_with_a_protocol() {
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
    let dir = card("inline", false, Some((b, h)));
    let (entries, _) = load(&dir).expect("load");
    let e = &entries[0];
    for g in [Protocol::Kitty, Protocol::Iterm2] {
        let v = view(e, Some(g));
        // The one changed operation's pair, before and after, in the plots'
        // box; the blank stand-in of the refused side is placed too.
        assert_eq!(v.images.len(), 2, "{:?}", v.images);
        for im in &v.images {
            assert_eq!((im.cols, im.rows), (48, 16), "{im:?}");
        }
        assert!(
            v.images[0]
                .file
                .to_string_lossy()
                .ends_with("01-Slot1.before.png")
        );
        assert!(
            v.images[1]
                .file
                .to_string_lossy()
                .ends_with("01-Slot1.after.png")
        );
        assert_eq!(v.images[0].col, 0);
        assert!(v.images[1].col > v.images[0].col);
        let text = v.lines.join("\n");
        assert!(
            text.contains("=== examples/catalog/2d/slots 01-Slot1"),
            "{text}"
        );
        assert!(
            text.contains("CamCraft render, stock after each changed operation: 1 pair(s)"),
            "{text}"
        );
        assert!(
            text.contains(&format!("note: {CASE} Slot1: after: posed program")),
            "{text}"
        );
        // The name list is the fallback's; the image titles carry the names.
        assert!(!text.contains("images/examples"), "{text}");
    }
    // Without a protocol the pairs stay listed by name under the block plot.
    let v = view(e, None);
    assert!(v.images.is_empty());
    let text = v.lines.join("\n");
    assert!(
        text.contains("images/examples__catalog__2d__slots__01-Slot1.before.png"),
        "{text}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}
