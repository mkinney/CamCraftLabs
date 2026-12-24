//! The render step against a real `camcraft-cli` (CamCraftLabs#183). Opt-in:
//! it runs only when REVIEW_CARD_RENDER_CLI (a camcraft-cli built from the
//! ref) and REVIEW_CARD_RENDER_REPO (a scratch CamCraft clone) are set;
//! REVIEW_CARD_RENDER_REF picks the ref (default HEAD) and
//! REVIEW_CARD_RENDER_OUT keeps the output (default: a temp dir, removed).
//! With REVIEW_CARD_RENDER_BASE (a second ref whose change is in the catalog's
//! own scripts, so the same camcraft-cli serves both) it collects that ref
//! too and builds the card, which must carry PNG pairs.
//! CI has no CamCraft build, so there it passes without running, as the
//! SolidCraft lane of machinability does. It checks that collect.sh gets a
//! real PNG of CamCraft's own render for the operations of the catalog's
//! milling cases, and it prints what each case rendered or refused.

use std::path::PathBuf;
use std::process::Command;

use review_card::card::read_tree;
use review_card::render::{self, PNG_SIGNATURE};
use review_card::{Inputs, build};

#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn collect_renders_the_real_catalog() {
    let (Some(cli), Some(repo)) = (
        std::env::var_os("REVIEW_CARD_RENDER_CLI"),
        std::env::var_os("REVIEW_CARD_RENDER_REPO"),
    ) else {
        eprintln!("skipped: set REVIEW_CARD_RENDER_CLI and REVIEW_CARD_RENDER_REPO to run it");
        return;
    };
    let rf = std::env::var("REVIEW_CARD_RENDER_REF").unwrap_or_else(|_| "HEAD".to_string());
    let keep = std::env::var_os("REVIEW_CARD_RENDER_OUT").map(PathBuf::from);
    let out = keep.clone().unwrap_or_else(|| {
        std::env::temp_dir().join(format!("review-card-render-real-{}", std::process::id()))
    });
    let collect = |rf: &str, dir: &std::path::Path| {
        let script = concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/collect.sh");
        let st = Command::new("bash")
            .arg(script)
            .arg(&repo)
            .arg(rf)
            .arg(&cli)
            .arg(dir)
            .env("COLLECT_RENDER", "1")
            .status()
            .expect("spawn");
        assert!(st.success(), "collect.sh failed");
    };
    let head_dir = out.join("head");
    collect(&rf, &head_dir);
    let renders = render::read(&head_dir).expect("renders");
    let mut pictures = 0;
    for (case, r) in &renders {
        for o in &r.ops {
            match (&o.png, &o.refused) {
                (Some(p), _) => {
                    assert!(p.starts_with(&PNG_SIGNATURE));
                    pictures += 1;
                    eprintln!("{case} {}: png {} bytes", o.key, p.len());
                }
                (None, why) => eprintln!(
                    "{case} {}: refused: {}",
                    o.key,
                    why.as_deref().unwrap_or("")
                ),
            }
        }
        if let Some(e) = &r.error {
            eprintln!("{case}: {e}");
        }
    }
    // The milling cases of the catalog (2d, 3d) render; turning, wire and
    // multi-axis cases may be refused by render_stock itself.
    let milled = renders
        .iter()
        .filter(|(c, _)| c.starts_with("examples/catalog/2d/"))
        .all(|(_, r)| {
            r.error.is_none() && !r.ops.is_empty() && r.ops.iter().all(|o| o.png.is_some())
        });
    assert!(milled, "every 2d case renders each operation");
    assert!(pictures > 0, "no picture at all");
    if let Ok(base_ref) = std::env::var("REVIEW_CARD_RENDER_BASE") {
        let base_dir = out.join("base");
        collect(&base_ref, &base_dir);
        let (bt, ht) = (
            read_tree(&base_dir).expect("base"),
            read_tree(&head_dir).expect("head"),
        );
        let (mut card, files) = build(&Inputs {
            pr: 0,
            head: "0000000000000000000000000000000000000000",
            base: &base_ref,
            base_tree: &bt,
            head_tree: &ht,
            pr_json: None,
            lint: None,
            formula_findings: None,
            formula_findings_base: None,
            collaborators: None,
            clcheck_report: None,
        })
        .expect("card");
        let base_renders = render::read(&base_dir).expect("base renders");
        let images = render::attach(&mut card, &base_renders, &renders);
        let dir = out.join("card");
        review_card::write(&dir, &card, &files).expect("write card");
        render::write(&dir, &images).expect("write images");
        eprintln!("card: {} status {}", dir.display(), card.pictures.status);
        for f in &card.pictures.files {
            eprintln!("  {f}");
        }
        for n in &card.pictures.notes {
            eprintln!("  note: {n}");
        }
        assert_eq!(card.pictures.status, "image");
        assert!(images.iter().all(|(_, b)| b.starts_with(&PNG_SIGNATURE)));
    }
    if keep.is_none() {
        let _ = std::fs::remove_dir_all(&out);
    }
}
