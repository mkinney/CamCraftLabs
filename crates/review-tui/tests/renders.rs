//! The toolpath view of a card with CamCraft's own render (CamCraftLabs#183):
//! the block plots stay side by side, the PNG pairs are listed by name with
//! the card's notes, and a card of an earlier build (no images, no notes)
//! reads as before. With an image protocol the PNG pairs are inline
//! (CamCraftLabs#135).

use std::path::PathBuf;

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::Rect;
use review_card::card::Tree;
use review_card::render::{CaseRenders, OpRender, PNG_SIGNATURE, Renders};
use review_card::{Inputs, build, card_dir, image, render, write};
use review_tui::app::{App, Mode, load};
use review_tui::graphics::Protocol;
use review_tui::plots::{plot_lines, render_title, view};
use review_tui::post::parse_iso;
use review_tui::ui::{draw, images};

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
    // render pairs (CamCraftLabs#183). With a protocol both are inline
    // (CamCraftLabs#135): the plot pair in the plot's box, the render pair
    // under it in the render's 4:3 box, each under its own title.
    let dir = card("both", true, Some(both()));
    let (entries, _) = load(&dir).expect("load");
    let e = &entries[0];
    let f = &e.card.pictures.files;
    assert_eq!(f.len(), 6, "{f:?}");
    assert!(
        f[2].starts_with("plots/") && f[4].starts_with("images/"),
        "{f:?}"
    );
    for g in [Protocol::Kitty, Protocol::Iterm2] {
        let v = view(e, Some(g));
        assert!(v.plot_images);
        assert_eq!(v.images.len(), 4, "{:?}", v.images);
        for (p, dir, box_) in [
            (&v.images[0], "plots", (0, 48, 16)),
            (&v.images[1], "plots", (51, 48, 16)),
            (&v.images[2], "images", (0, 48, 18)),
            (&v.images[3], "images", (51, 48, 18)),
        ] {
            assert!(p.file.components().any(|c| c.as_os_str() == dir), "{p:?}");
            assert_eq!((p.col, p.cols, p.rows), box_, "{p:?}");
        }
        assert!(v.images[2].line > v.images[0].line + 16, "{:?}", v.images);
        let text = v.lines.join("\n");
        assert!(!text.contains("unpaired"), "{text}");
        assert_eq!(text.matches("=== ").count(), 2, "{text}");
        assert!(text.contains(&format!("=== {CASE}: 01-Slot1")), "{text}");
        assert!(
            text.contains("CamCraft render, stock after each changed operation: 1 pair(s)"),
            "{text}"
        );
    }
    // without a protocol: the block plot, then the same render list
    let v = view(e, None);
    assert!(v.images.is_empty() && !v.plot_images);
    let text = v.lines.join("\n");
    assert_eq!(text.matches("=== ").count(), 1, "{text}");
    assert!(text.contains("01-Slot1.before.png"), "{text}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn render_pairs_are_inline_over_the_block_plot_with_blank_sides_noted() {
    // A card with render pairs and no plot PNGs (status `image` from the
    // render alone): the plots stay block plots, the render pair is inline,
    // and the side that render_stock refused is the blank PNG with its note.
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
    assert_eq!(e.card.pictures.status, "image");
    for g in [Protocol::Kitty, Protocol::Iterm2] {
        let v = view(e, Some(g));
        assert!(!v.plot_images, "the plots are block plots");
        assert_eq!(v.images.len(), 2, "{:?}", v.images);
        let (before, after) = (&v.images[0], &v.images[1]);
        assert_eq!((before.col, before.cols, before.rows), (0, 48, 18));
        assert_eq!((after.col, after.line), (51, before.line));
        assert!(
            before
                .file
                .ends_with("images/examples__catalog__2d__slots__01-Slot1.before.png"),
            "{before:?}"
        );
        assert_eq!(
            std::fs::read(&after.file).expect("after png"),
            render::BLANK_PNG.to_vec()
        );
        // the rows under the images are blank, so no text is drawn under them
        for l in &v.lines[before.line..before.line + 18] {
            assert!(l.is_empty(), "{l:?}");
        }
        assert_eq!(v.lines[before.line - 1], v.lines[1], "the side header");
        let text = v.lines.join("\n");
        assert!(text.contains(&format!("=== {P}")), "{text}");
        assert!(
            text.chars().any(|c| ('\u{2801}'..='\u{28ff}').contains(&c)),
            "block plot: {text}"
        );
        assert!(text.contains(&format!("=== {CASE}: 01-Slot1")), "{text}");
        assert!(
            text.contains(&format!("note: {CASE} Slot1: after: posed program")),
            "{text}"
        );
        assert!(
            !text.contains("Slot1.before.png  "),
            "not listed by name: {text}"
        );
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_card_without_render_pairs_keeps_its_notes_inline_view() {
    // Notes with no pair (the head was collected without the render): the
    // inline view lists the notes as the text view does, places nothing.
    let h: Renders = [(
        CASE.to_string(),
        CaseRenders {
            ops: Vec::new(),
            error: Some("stopped".to_string()),
        },
    )]
    .into();
    let dir = card("notes", false, Some((Renders::new(), h)));
    let (entries, _) = load(&dir).expect("load");
    let e = &entries[0];
    let v = view(e, Some(Protocol::Kitty));
    assert!(v.images.is_empty(), "{:?}", v.images);
    assert_eq!(v.lines, plot_lines(e));
    assert!(v.lines.join("\n").contains("note: "), "{:?}", v.lines);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_screen_places_the_render_pair_when_it_fits_whole() {
    let dir = card("screen", false, Some(both()));
    let now = parse_iso("2026-12-06T12:00:00Z").expect("time");
    let mut a = App::new(load(&dir).expect("load").0, now, "2026-12-06".to_string());
    a.graphics = Some(Protocol::Kitty);
    a.key(KeyCode::Char('v'));
    assert_eq!(a.mode, Mode::Toolpath);
    let v = view(a.current().expect("card"), a.graphics);
    let line = v.images[0].line as u16;
    // tall enough for the block plot and the render pair under it
    let tall = Rect::new(0, 0, 140, line + 18 + 6);
    let im = images(&a, tall);
    assert_eq!(im.len(), 2, "{im:?}");
    // inside the border: column 1, row 1 + the line of the image
    assert_eq!((im[0].0, im[0].1, im[0].2, im[0].3), (1, 1 + line, 48, 18));
    assert_eq!((im[1].0, im[1].1), (1 + 48 + 3, 1 + line));
    assert!(im[0].4.to_string_lossy().ends_with("01-Slot1.before.png"));
    assert!(im[1].4.to_string_lossy().ends_with("01-Slot1.after.png"));
    // the plots are block plots: the title says so
    let mut t = Terminal::new(TestBackend::new(140, tall.height)).expect("term");
    t.draw(|f| draw(f, &a)).expect("draw");
    let s: String = t
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|c| c.symbol())
        .collect();
    assert!(s.contains("Toolpath (block plot, XY)"), "{s}");
    // a screen too short for the whole render pair places nothing
    assert!(images(&a, Rect::new(0, 0, 140, 24)).is_empty());
    // scrolled down to it, the pair is placed higher on the screen
    for _ in 0..line {
        a.key(KeyCode::Char('j'));
    }
    let im = images(&a, Rect::new(0, 0, 140, 24));
    assert_eq!(im.len(), 2, "{im:?}");
    assert_eq!(im[0].1, 1);
    // too narrow for both sides: none
    assert!(images(&a, Rect::new(0, 0, 80, 24)).is_empty());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_render_title_names_the_case_and_the_operation() {
    assert_eq!(
        render_title("images/examples__catalog__2d__slots__01-Slot1.before.png"),
        "examples/catalog/2d/slots: 01-Slot1"
    );
    assert_eq!(
        render_title("images/examples__catalog__3d__first-part__02-2D_Pocket1.before.png"),
        "examples/catalog/3d/first-part: 02-2D_Pocket1"
    );
    assert_eq!(render_title("images/odd.png"), "odd.png");
}
