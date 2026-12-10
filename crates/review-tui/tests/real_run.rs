//! The real-run set (CamCraftLabs#184): cards of real waiting CamCraft PRs
//! recorded with the render and the cl-check step on, committed under
//! tests/fixtures/real-run beside (not into) the recorded set of
//! CamCraftLabs#31, whose tests pin exactly its three cards. Our own code.
//!
//! `accept` is what such a card must hold for the #135 items "real images"
//! and "cl-check runs in the card": CamCraft's own render PNGs beside the
//! card, inline images for the kitty (also WezTerm) and iTerm2 protocols -
//! the render pairs placed inline, not only listed - with the block plot
//! where there is none, and a cl-check entry that ran at least one check.
//! The synthetic cards below test `accept` itself; the committed
//! set is held to it card by card. What no test can do is the look in the
//! three terminals: the README of the set records that.

use std::path::{Path, PathBuf};

use review_card::card::Tree;
use review_card::checks::CheckStatus;
use review_card::render::{BLANK_PNG, CaseRenders, OpRender, PNG_SIGNATURE, Renders};
use review_card::{Inputs, build, card_dir, image, is_full_sha, render, write};
use review_tui::app::{Entry, load};
use review_tui::graphics::Protocol;
use review_tui::plots::view;

/// Where the real-run cards are committed (see the README there).
fn real_run_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/real-run")
}

fn is_png(p: &Path) -> Result<Vec<u8>, String> {
    let bytes = std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?;
    if !bytes.starts_with(&PNG_SIGNATURE) {
        return Err(format!("{}: not a PNG", p.display()));
    }
    Ok(bytes)
}

/// The cl-check detail of a report in which no case ran a check: every
/// case stopped with an error (review_card::clcheck::check writes the counts).
const NOTHING_RAN: &str = "(NC drop-cutter 0, CL drop-cutter 0, simulation 0)";

/// What a real-run card must hold; the first thing it lacks is the error.
fn accept(e: &Entry) -> Result<(), String> {
    let c = &e.card;
    let pr = c.pr;
    if !is_full_sha(&c.head) || !is_full_sha(&c.base) {
        return Err(format!("#{pr}: head and base must be full shas"));
    }
    // cl-check runs in the card.
    let cl: Vec<_> = c.checks.iter().filter(|k| k.name == "cl-check").collect();
    let [cl] = cl.as_slice() else {
        return Err(format!("#{pr}: {} cl-check entries, not one", cl.len()));
    };
    if cl.status == CheckStatus::NotRun {
        return Err(format!("#{pr}: cl-check not run: {}", cl.detail));
    }
    if cl.detail.contains(NOTHING_RAN) {
        return Err(format!(
            "#{pr}: cl-check ran no check, every case stopped: {}",
            cl.detail
        ));
    }
    // Real images: CamCraft's render pairs beside the card, at least one
    // side a picture and not the blank stand-in.
    let renders: Vec<&String> = c
        .pictures
        .files
        .iter()
        .filter(|f| f.starts_with("images/"))
        .collect();
    if renders.is_empty() {
        return Err(format!("#{pr}: no CamCraft render pair (images/)"));
    }
    let mut real = 0;
    for f in &c.pictures.files {
        let p = e.dir.join(f);
        if f.ends_with(".png") {
            let bytes = is_png(&p)?;
            if f.starts_with("images/") && bytes != BLANK_PNG {
                real += 1;
            }
        } else if !p.is_file() {
            return Err(format!("#{pr}: {f} is listed but not beside the card"));
        }
    }
    if real == 0 {
        return Err(format!("#{pr}: every render is the blank stand-in"));
    }
    // The TUI: inline images for both protocols, the block plot without one.
    for proto in [Protocol::Kitty, Protocol::Iterm2] {
        let v = view(e, Some(proto));
        if v.images.is_empty() {
            return Err(format!("#{pr}: no inline image for {proto:?}"));
        }
        for i in &v.images {
            is_png(&i.file)?;
        }
        // CamCraft's own render pairs are placed inline, not only listed
        // (CamCraftLabs#135).
        if !v
            .images
            .iter()
            .any(|i| i.file.to_string_lossy().contains("images/"))
        {
            return Err(format!(
                "#{pr}: the CamCraft render pair is not placed inline for {proto:?}"
            ));
        }
    }
    let plain = view(e, None);
    if !plain.images.is_empty() || !plain.lines.iter().any(|l| l.starts_with("=== ")) {
        return Err(format!("#{pr}: no block plot without an image protocol"));
    }
    Ok(())
}

const P: &str = "examples/catalog/3d/rest/rest.nc";
const CASE: &str = "examples/catalog/3d/rest";
const PASS: &str = r#"[{"case":"3d/rest","nc":{"findings":[]},"cl":null,"sim":null,"errors":[]}]"#;
const STOPPED: &str =
    r#"[{"case":"3d/rest","nc":null,"cl":null,"sim":null,"errors":["ssh: no route to host"]}]"#;

/// The render of one side: a picture tagged `tag`, or the blank stand-in;
/// `params` tells the sides apart when both are blank.
fn renders(tag: Option<u8>, params: &str) -> Renders {
    let png = tag.map_or_else(
        || BLANK_PNG.to_vec(),
        |t| {
            let mut p = PNG_SIGNATURE.to_vec();
            p.push(t);
            p
        },
    );
    [(
        CASE.to_string(),
        CaseRenders {
            ops: vec![OpRender {
                key: "3D Pocket D12".to_string(),
                params: params.to_string(),
                png: Some(png),
                refused: None,
            }],
            error: None,
        },
    )]
    .into()
}

/// A temp folder that is removed when the test ends, also when it fails.
struct Tmp(PathBuf);

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// One card as record-set.sh builds it: plot PNGs, then the render pairs
/// (`real`: real pictures, else the blank stand-in on both sides).
fn card(tag: &str, report: Option<&str>, real: Option<bool>) -> (Tmp, Entry) {
    let dir =
        std::env::temp_dir().join(format!("review-tui-real-run-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let tmp = Tmp(dir.clone());
    let base: Tree = [(P.to_string(), "G1 X1 Y1\n".to_string())].into();
    let head: Tree = [(P.to_string(), "G1 X2 Y2\n".to_string())].into();
    let (hd, bs) = ("ab".repeat(20), "cd".repeat(20));
    let (mut c, files) = build(&Inputs {
        pr: 7,
        head: &hd,
        base: &bs,
        base_tree: &base,
        head_tree: &head,
        pr_json: None,
        lint: None,
        formula_findings: None,
        formula_findings_base: None,
        collaborators: None,
        clcheck_report: report,
    })
    .expect("build");
    let cd = card_dir(&dir, 7, &hd);
    let plots = image::add(&mut c, &base, &head).expect("plot pngs");
    image::write(&cd, &plots).expect("plot pngs");
    if let Some(real) = real {
        let (b, h) = if real {
            (renders(Some(1), "{}"), renders(Some(2), "{}"))
        } else {
            (renders(None, "{\"d\":12}"), renders(None, "{\"d\":10}"))
        };
        let pairs = render::attach(&mut c, &b, &h);
        render::write(&cd, &pairs).expect("render pairs");
    }
    write(&cd, &c, &files).expect("write");
    let mut entries = load(&dir).expect("load").0;
    assert_eq!(entries.len(), 1);
    (tmp, entries.remove(0))
}

#[test]
fn a_card_with_renders_and_a_cl_check_that_ran_is_accepted() {
    let (_dir, e) = card("good", Some(PASS), Some(true));
    assert_eq!(accept(&e), Ok(()));
    // A cl-check with findings ran too: a fail is a result, not a gap.
    let fail = include_str!("../../review-card/tests/fixtures/clcheck-fail.json");
    let (_dir2, e) = card("fail", Some(fail), Some(true));
    assert_eq!(accept(&e), Ok(()));
}

#[test]
fn a_card_whose_cl_check_did_not_run_is_refused() {
    let (_dir, e) = card("norun", None, Some(true));
    let err = accept(&e).unwrap_err();
    assert!(err.contains("cl-check not run"), "{err}");
    let (_dir2, e) = card("stopped", Some(STOPPED), Some(true));
    let err = accept(&e).unwrap_err();
    assert!(err.contains("ran no check"), "{err}");
}

#[test]
fn a_card_without_real_renders_is_refused() {
    let (_dir, e) = card("norender", Some(PASS), None);
    let err = accept(&e).unwrap_err();
    assert!(err.contains("no CamCraft render pair"), "{err}");
    let (_dir2, e) = card("blank", Some(PASS), Some(false));
    let err = accept(&e).unwrap_err();
    assert!(err.contains("blank stand-in"), "{err}");
}

#[test]
fn a_listed_file_that_is_not_beside_the_card_is_refused() {
    let (_dir, e) = card("unlisted", Some(PASS), Some(true));
    // The text plots are listed too; one that is gone breaks the block plot.
    let f = e
        .card
        .pictures
        .files
        .iter()
        .find(|f| !f.ends_with(".png"))
        .expect("a text plot")
        .clone();
    std::fs::remove_file(e.dir.join(&f)).unwrap();
    let err = accept(&e).unwrap_err();
    assert!(
        err.contains(&format!("{f} is listed but not beside the card")),
        "{err}"
    );
}

#[test]
fn a_temp_card_folder_is_removed_when_its_guard_drops() {
    let (dir, _e) = card("guard", Some(PASS), Some(true));
    let path = dir.0.clone();
    assert!(path.is_dir());
    drop(dir);
    assert!(!path.exists());
}

#[test]
fn a_render_pair_that_is_only_listed_not_inline_is_refused() {
    // Only the before side is listed: the view cannot place the pair, it
    // names the file as unpaired. The plot PNGs alone do not pass.
    let (_dir, mut e) = card("listed", Some(PASS), Some(true));
    e.card
        .pictures
        .files
        .retain(|f| !(f.starts_with("images/") && f.ends_with(".after.png")));
    let err = accept(&e).unwrap_err();
    assert!(
        err.contains("render pair is not placed inline for Kitty"),
        "{err}"
    );
}

#[test]
fn a_render_file_that_is_gone_or_not_a_png_is_refused() {
    let (_dir, e) = card("gone", Some(PASS), Some(true));
    let f = e
        .card
        .pictures
        .files
        .iter()
        .find(|f| f.starts_with("images/"))
        .expect("a render pair")
        .clone();
    std::fs::write(e.dir.join(&f), b"<html>").unwrap();
    let err = accept(&e).unwrap_err();
    assert!(err.contains("not a PNG"), "{err}");
    std::fs::remove_file(e.dir.join(&f)).unwrap();
    // A gone PNG fails on its read, and the error names the file.
    let err = accept(&e).unwrap_err();
    assert!(err.contains(&f), "{err}");
    assert!(!err.contains("not a PNG"), "{err}");
}

/// Holds every card under `dir` to `accept`; the number accepted. With
/// `require`, a folder with no card is an error, so the run that copies the
/// cards in cannot pass on an empty folder (`REAL_RUN_REQUIRE_CARDS=1`).
fn accept_all(dir: &Path, require: bool) -> Result<usize, String> {
    let (entries, skipped) = load(dir)?;
    if !skipped.is_empty() {
        return Err(format!("cards that do not load: {skipped:?}"));
    }
    if entries.is_empty() && require {
        return Err(format!("no real-run card under {}", dir.display()));
    }
    for e in &entries {
        accept(e).map_err(|err| format!("{}: {err}", e.dir.display()))?;
    }
    Ok(entries.len())
}

#[test]
fn an_empty_set_fails_only_when_cards_are_required() {
    let dir =
        Tmp(std::env::temp_dir().join(format!("review-tui-real-run-empty-{}", std::process::id())));
    std::fs::create_dir_all(&dir.0).unwrap();
    assert_eq!(accept_all(&dir.0, false), Ok(0));
    let err = accept_all(&dir.0, true).unwrap_err();
    assert!(err.contains("no real-run card"), "{err}");
}

#[test]
fn accept_all_counts_good_cards_and_names_a_bad_one() {
    let (good, _) = card("all-good", Some(PASS), Some(true));
    assert_eq!(accept_all(&good.0, true), Ok(1));
    let (bad, _) = card("all-bad", None, Some(true));
    let err = accept_all(&bad.0, true).unwrap_err();
    assert!(err.contains("cl-check not run"), "{err}");
    assert!(err.contains(&bad.0.display().to_string()), "{err}");
}

#[test]
fn every_committed_real_run_card_is_accepted() {
    let dir = real_run_dir();
    let require = std::env::var("REAL_RUN_REQUIRE_CARDS").is_ok_and(|v| v == "1");
    match accept_all(&dir, require) {
        // Not recorded yet: the run needs a sandbox with docker
        // (scripts/record-real-run.sh) and the look in three terminals
        // (CamCraftLabs#184, README of the set).
        Ok(0) => eprintln!(
            "no real-run card committed yet: see {}",
            dir.join("README.md").display()
        ),
        Ok(n) => eprintln!("{n} real-run card(s) accepted"),
        Err(e) => panic!("{e}"),
    }
}
