//! `review-card build` writes PNG pairs (CamCraftLabs#182): a changed
//! program gets its text pair and its PNG pair, the card says `image`; an
//! unchanged one gets neither and stays `none`.

use std::path::{Path, PathBuf};
use std::process::Command;

const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";

fn tree(root: &Path, name: &str, text: &str) -> PathBuf {
    let dir = root.join(name);
    let case = dir.join("examples/catalog/2d/slots");
    std::fs::create_dir_all(&case).expect("mkdir");
    std::fs::write(case.join("slots.nc"), text).expect("write");
    dir
}

fn card(tag: &str, base: &str, head: &str) -> (PathBuf, review_card::Card, PathBuf) {
    let root = std::env::temp_dir().join(format!("review-card-img-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let (b, h) = (tree(&root, "base", base), tree(&root, "head", head));
    let out = root.join("cards");
    let o = Command::new(env!("CARGO_BIN_EXE_review-card"))
        .args(["build", "--pr", "1", "--head", HEAD, "--base", "b"])
        .arg("--base-dir")
        .arg(&b)
        .arg("--head-dir")
        .arg(&h)
        .arg("--out")
        .arg(&out)
        .output()
        .expect("spawn");
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let dir = review_card::card_dir(&out, 1, HEAD);
    (root, review_card::read(&dir).expect("read"), dir)
}

#[test]
fn a_changed_program_gets_a_png_pair_after_its_text_pair() {
    let (root, c, dir) = card("changed", "G1 X1 Y1\n", "G1 X2 Y1\nG1 Y3\n");
    assert_eq!(c.pictures.status, review_card::image::STATUS);
    let stem = "plots/examples__catalog__2d__slots__slots.nc";
    assert_eq!(
        c.pictures.files,
        [
            format!("{stem}.before.txt"),
            format!("{stem}.after.txt"),
            format!("{stem}.before.png"),
            format!("{stem}.after.png"),
        ]
    );
    let (w, h) = review_card::image::PIXELS;
    for f in &c.pictures.files[2..] {
        let png = std::fs::read(dir.join(f)).expect("png");
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"), "{f}");
        // IHDR width and height
        assert_eq!(&png[16..20], &(w as u32).to_be_bytes());
        assert_eq!(&png[20..24], &(h as u32).to_be_bytes());
    }
    std::fs::remove_dir_all(&root).expect("rm");
}

#[test]
fn an_unchanged_program_gets_no_picture() {
    let (root, c, dir) = card("same", "G1 X1 Y1\n", "G1 X1 Y1\n");
    assert_eq!(c.pictures.status, "none");
    assert!(c.pictures.files.is_empty());
    assert!(!dir.join("plots").exists());
    std::fs::remove_dir_all(&root).expect("rm");
}
