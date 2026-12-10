//! The `v` view with inline images (CamCraftLabs#182): a card with status
//! `image` shows its PNG pairs when the terminal has a protocol, and the
//! block plot when it has none; a card with status `text` always shows the
//! block plot.

use std::path::{Path, PathBuf};

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::Rect;
use review_card::card::Tree;
use review_card::{Inputs, build, card_dir, image, write};
use review_tui::app::{App, Mode, load};
use review_tui::graphics::Protocol;
use review_tui::plots::view;
use review_tui::post::parse_iso;
use review_tui::ui::{draw, images};

const P: &str = "examples/catalog/2d/slots/slots.nc";

/// One class B card whose program changed; with PNG pairs when `png`.
fn fixture(tag: &str, png: bool) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("review-tui-img-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let base: Tree = [(P.to_string(), "G0 X1\nG1 Y2\n".to_string())].into();
    let h: Tree = [(P.to_string(), "G0 X1\nG1 Y3\nG1 X4\n".to_string())].into();
    let hd = "13".repeat(20);
    let (mut c, diffs) = build(&Inputs {
        pr: 13,
        head: &hd,
        base: "b",
        base_tree: &base,
        head_tree: &h,
        pr_json: None,
        lint: None,
        formula_findings: None,
        formula_findings_base: None,
        collaborators: None,
        clcheck_report: None,
    })
    .expect("build");
    let d = card_dir(&dir, 13, &hd);
    let pngs = if png {
        image::add(&mut c, &base, &h).expect("images")
    } else {
        Vec::new()
    };
    write(&d, &c, &diffs).expect("write");
    image::write(&d, &pngs).expect("write images");
    dir
}

fn app(dir: &Path, g: Option<Protocol>) -> App {
    let now = parse_iso("2026-12-06T12:00:00Z").expect("time");
    let mut a = App::new(load(dir).expect("load").0, now, "2026-12-06".to_string());
    a.graphics = g;
    a.key(KeyCode::Char('v'));
    assert_eq!(a.mode, Mode::Toolpath);
    a
}

fn screen(app: &App) -> String {
    let mut t = Terminal::new(TestBackend::new(140, 24)).expect("term");
    t.draw(|f| draw(f, app)).expect("draw");
    let buf = t.backend().buffer().clone();
    buf.content()
        .chunks(140)
        .map(|r| r.iter().map(|c| c.symbol()).collect::<String>() + "\n")
        .collect()
}

const SIZE: Rect = Rect::new(0, 0, 140, 24);

fn braille(s: &str) -> bool {
    s.chars().any(|c| ('\u{2801}'..='\u{28ff}').contains(&c))
}

#[test]
fn the_card_lists_text_pairs_then_png_pairs_and_writes_real_pngs() {
    let dir = fixture("card", true);
    let a = app(&dir, None);
    let e = a.current().expect("card");
    let p = &e.card.pictures;
    assert_eq!(p.status, "image");
    let stem = "plots/examples__catalog__2d__slots__slots.nc";
    let want: Vec<String> = ["before.txt", "after.txt", "before.png", "after.png"]
        .iter()
        .map(|s| format!("{stem}.{s}"))
        .collect();
    assert_eq!(p.files, want);
    for f in &p.files[2..] {
        let bytes = std::fs::read(e.dir.join(f)).expect("png file");
        assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"), "{f}");
    }
    std::fs::remove_dir_all(&dir).expect("rm");
}

#[test]
fn a_known_protocol_places_the_png_pair_beside_each_other() {
    let dir = fixture("kitty", true);
    for g in [Protocol::Kitty, Protocol::Iterm2] {
        let a = app(&dir, Some(g));
        let s = screen(&a);
        assert!(s.contains("Toolpath (images, XY)"), "{s}");
        assert!(s.contains(P) && s.contains("before (main)"), "{s}");
        // the block plot is not drawn under the images
        assert!(!braille(&s), "{s}");
        let im = images(&a, SIZE);
        assert_eq!(im.len(), 2, "{im:?}");
        // inside the border: column 1, the line after the title and header
        assert_eq!((im[0].0, im[0].1, im[0].2, im[0].3), (1, 3, 48, 16));
        assert_eq!((im[1].0, im[1].1), (1 + 48 + 3, 3));
        assert!(im[0].4.to_string_lossy().ends_with("slots.nc.before.png"));
        assert!(im[1].4.to_string_lossy().ends_with("slots.nc.after.png"));
    }
    // an image that would not fit whole at this scroll is not placed
    let mut a = app(&dir, Some(Protocol::Kitty));
    a.key(KeyCode::Char('j'));
    a.key(KeyCode::Char('j'));
    a.key(KeyCode::Char('j'));
    assert!(images(&a, SIZE).is_empty());
    // a screen too small for the pair places nothing
    let a = app(&dir, Some(Protocol::Kitty));
    assert!(images(&a, Rect::new(0, 0, 80, 24)).is_empty());
    // the images are for the `v` view only
    let mut a = app(&dir, Some(Protocol::Kitty));
    a.key(KeyCode::Esc);
    assert!(images(&a, SIZE).is_empty());
    std::fs::remove_dir_all(&dir).expect("rm");
}

#[test]
fn no_protocol_falls_back_to_the_block_plot() {
    let dir = fixture("none", true);
    let a = app(&dir, None);
    let s = screen(&a);
    assert!(s.contains("Toolpath (block plot, XY)"), "{s}");
    assert!(braille(&s), "{s}");
    assert!(images(&a, SIZE).is_empty());
    let e = a.current().expect("card");
    assert!(view(e, None).images.is_empty());
    std::fs::remove_dir_all(&dir).expect("rm");
}

#[test]
fn a_text_card_shows_the_block_plot_even_with_a_protocol() {
    let dir = fixture("text", false);
    for g in [None, Some(Protocol::Kitty), Some(Protocol::Iterm2)] {
        let a = app(&dir, g);
        assert_eq!(a.current().expect("card").card.pictures.status, "text");
        let s = screen(&a);
        assert!(s.contains("Toolpath (block plot, XY)"), "{s}");
        assert!(braille(&s), "{s}");
        assert!(images(&a, SIZE).is_empty());
    }
    std::fs::remove_dir_all(&dir).expect("rm");
}
