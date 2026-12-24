//! CamCraft's own render in the card (CamCraftLabs#183): scripts/collect.sh
//! with COLLECT_RENDER=1 against a throwaway git repo and a stub
//! `camcraft-cli` that answers both the build job and the render job, then
//! `review-card build` over the two sides. Checks the PNG pairs in the card:
//! one pair per changed operation of a changed program, none for an unchanged
//! operation, blank sides with a note for a refusal and for an operation on
//! one side only. No CamCraft code.

use std::path::{Path, PathBuf};
use std::process::Command;

use review_card::render::{BLANK_PNG, PNG_SIGNATURE};

fn sh(dir: &Path, prog: &str, args: &[&str]) {
    let st = Command::new(prog)
        .args(args)
        .current_dir(dir)
        .status()
        .expect("spawn");
    assert!(st.success(), "{prog} {args:?}");
}

fn git(dir: &Path, args: &[&str]) {
    let mut a = vec!["-c", "user.name=t", "-c", "user.email=t@example.invalid"];
    a.extend_from_slice(args);
    sh(dir, "git", &a);
}

fn write(p: &Path, bytes: &[u8]) {
    std::fs::create_dir_all(p.parent().expect("parent")).expect("mkdir");
    std::fs::write(p, bytes).expect("write");
}

fn scratch(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("review-card-render-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("mkdir");
    d
}

/// The build job posts `<case>.nc` ($STUB_TEXT) and saves `<case>.camproj`, or
/// refuses for a refusal case. The render job checks that collect.sh named the
/// saved project, then logs, last operation first, the lines of
/// scripts/render.camscript for each `key:params:picture` of $STUB_OPS: the
/// picture is a PNG file of $STUB_PNGS (base64), `R` a refusal, `X` a stop.
const STUB: &str = r#"#!/bin/sh
name=$(basename "$(pwd)")
case $1 in
script) ;;
*) echo "camcraft-cli: unknown command" >&2; exit 2 ;;
esac
if [ "$2" = build.camscript ]; then
  if grep -q refusal case.toml; then
    echo "camcraft-cli: post blocked" >&2
    exit 1
  fi
  printf '%s\n' "$STUB_TEXT" > "$name.nc"
  echo "project $STUB_TEXT" > "$name.camproj"
  exit 0
fi
grep -q "cam.load(\"$name.camproj\")" "$2" || { echo "camcraft-cli: wrong project" >&2; exit 1; }
[ -f "$name.camproj" ] || { echo "camcraft-cli: no project" >&2; exit 1; }
set -- $STUB_OPS
i=$(($# - 1))
for spec in $(printf '%s\n' "$@" | sed '1!G;h;$!d'); do
  key=${spec%%:*}; rest=${spec#*:}; params=${rest%%:*}; pic=${rest#*:}
  echo "review-card-render $i op $key"
  echo "review-card-render $i params {\"p\":\"$params\"}"
  case $pic in
    R) echo "review-card-render $i refused Error: render_stock: posed program
not judged" | tr '\n' ' '; echo ;;
    X) echo "camcraft-cli: the sim stopped" >&2; exit 1 ;;
    *) printf 'review-card-render %s png %s\n' "$i" "$(base64 < "$STUB_PNGS/$pic.png" | tr -d '\n')" ;;
  esac
  i=$((i - 1))
done
echo "review-card-render done"
echo "camcraft-cli: a caught refusal still exits 1" >&2
exit 1
"#;

fn png(tag: u8) -> Vec<u8> {
    let mut p = PNG_SIGNATURE.to_vec();
    p.extend_from_slice(&[0, 0, 0, 0, tag, tag, tag]);
    p
}

fn collect(repo: &Path, rf: &str, cli: &Path, out: &Path, text: &str, ops: &str, pngs: &Path) {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/collect.sh");
    let st = Command::new("bash")
        .args([script, repo.to_str().unwrap(), rf, cli.to_str().unwrap()])
        .arg(out)
        .env("COLLECT_RENDER", "1")
        .env("STUB_TEXT", text)
        .env("STUB_OPS", ops)
        .env("STUB_PNGS", pngs)
        .status()
        .expect("spawn");
    assert!(st.success());
}

struct Fixture {
    root: PathBuf,
    repo: PathBuf,
    cli: PathBuf,
    pngs: PathBuf,
}

fn fixture(tag: &str) -> Fixture {
    let root = scratch(tag);
    let repo = root.join("repo");
    sh(&root, "git", &["init", "-q", repo.to_str().unwrap()]);
    let cat = repo.join("examples/catalog/2d");
    write(&cat.join("slots/build.camscript"), b"// x\n");
    write(&cat.join("slots/case.toml"), b"expect = \"post\"\n");
    write(&cat.join("slots/slots.camproj"), b"committed project\n");
    write(&cat.join("drill/build.camscript"), b"// x\n");
    write(&cat.join("drill/case.toml"), b"expect = \"refusal\"\n");
    write(&repo.join("crates/app/tests/golden/a.cl"), b"START 0 0 0\n");
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "one"]);
    let cli = root.join("camcraft-cli");
    write(&cli, STUB.as_bytes());
    sh(&root, "chmod", &["+x", cli.to_str().unwrap()]);
    let pngs = root.join("pngs");
    for (name, tag) in [("A", 1), ("B", 2), ("C", 3), ("D", 4)] {
        write(&pngs.join(format!("{name}.png")), &png(tag));
    }
    Fixture {
        root,
        repo,
        cli,
        pngs,
    }
}

fn card_build(base: &Path, head: &Path, out: &Path) -> serde_json::Value {
    let head_sha = "0123456789abcdef0123456789abcdef01234567";
    let o = Command::new(env!("CARGO_BIN_EXE_review-card"))
        .args(["build", "--pr", "9", "--head", head_sha, "--base", "base"])
        .arg("--base-dir")
        .arg(base)
        .arg("--head-dir")
        .arg(head)
        .arg("--out")
        .arg(out)
        .output()
        .expect("spawn");
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let text = std::fs::read_to_string(out.join("pr-9").join(head_sha).join("card.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}

#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn collect_renders_each_operation_and_the_card_pairs_the_changed_ones() {
    let f = fixture("pairs");
    let (b, h) = (f.root.join("base-out"), f.root.join("head-out"));
    collect(
        &f.repo,
        "HEAD",
        &f.cli,
        &b,
        "G0 X1",
        "Face1:p1:A Pocket1:p2:B Drill1:p3:C",
        &f.pngs,
    );
    collect(
        &f.repo,
        "HEAD",
        &f.cli,
        &h,
        "G0 X2",
        "Face1:p1:A Pocket1:p2:D Contour1:p4:R",
        &f.pngs,
    );

    // collect.sh decoded each render by operation index, in program order.
    let r = b.join("renders/examples/catalog/2d/slots");
    assert_eq!(std::fs::read(r.join("0.png")).unwrap(), png(1));
    assert_eq!(std::fs::read(r.join("2.png")).unwrap(), png(3));
    assert_eq!(
        std::fs::read_to_string(r.join("1.op")).unwrap(),
        "Pocket1\n"
    );
    assert_eq!(
        std::fs::read_to_string(r.join("1.params")).unwrap(),
        "{\"p\":\"p2\"}\n"
    );
    let refused =
        std::fs::read_to_string(h.join("renders/examples/catalog/2d/slots/2.refused")).unwrap();
    assert_eq!(refused, "Error: render_stock: posed program not judged \n");
    // A refusal case posts nothing and is not rendered.
    assert!(!b.join("renders/examples/catalog/2d/drill").exists());

    let out = f.root.join("cards");
    let card = card_build(&b, &h, &out);
    let pics = &card["pictures"];
    assert_eq!(pics["status"], "image");
    let files: Vec<&str> = pics["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    let stem = "images/examples__catalog__2d__slots__";
    assert_eq!(
        files,
        vec![
            "plots/examples__catalog__2d__slots__slots.nc.before.txt",
            "plots/examples__catalog__2d__slots__slots.nc.after.txt",
            // The plot PNGs of the program (CamCraftLabs#182), then the render.
            "plots/examples__catalog__2d__slots__slots.nc.before.png",
            "plots/examples__catalog__2d__slots__slots.nc.after.png",
            &format!("{stem}01-Pocket1.before.png"),
            &format!("{stem}01-Pocket1.after.png"),
            &format!("{stem}02-Contour1.before.png"),
            &format!("{stem}02-Contour1.after.png"),
            &format!("{stem}03-Drill1.before.png"),
            &format!("{stem}03-Drill1.after.png"),
        ],
        "Face1 is the same on both sides: no pair"
    );
    let dir = out.join("pr-9/0123456789abcdef0123456789abcdef01234567");
    let bytes = |n: &str| std::fs::read(dir.join(n)).unwrap();
    assert_eq!(bytes(files[4]), png(2));
    assert_eq!(bytes(files[5]), png(4));
    assert_eq!(bytes(files[6]), BLANK_PNG.to_vec());
    assert_eq!(bytes(files[7]), BLANK_PNG.to_vec());
    assert_eq!(bytes(files[8]), png(3));
    assert_eq!(bytes(files[9]), BLANK_PNG.to_vec());
    let notes: Vec<&str> = pics["notes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    let case = "examples/catalog/2d/slots";
    assert_eq!(
        notes,
        vec![
            format!("{case} Contour1: before: no such operation at the base"),
            format!("{case} Contour1: after: Error: render_stock: posed program not judged"),
            format!("{case} Drill1: after: no such operation at the head"),
        ]
    );
    std::fs::remove_dir_all(&f.root).unwrap();
}

#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn a_params_change_with_the_same_picture_is_a_pair_and_a_stop_is_noted() {
    let f = fixture("params");
    let (b, h) = (f.root.join("base-out"), f.root.join("head-out"));
    let pngs_of = |card: &serde_json::Value| -> Vec<String> {
        card["pictures"]["files"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| v.as_str())
            .filter(|s| s.starts_with("images/"))
            .map(str::to_string)
            .collect()
    };
    collect(
        &f.repo,
        "HEAD",
        &f.cli,
        &b,
        "G0 X1",
        "Face1:p1:A Pocket1:p2:B",
        &f.pngs,
    );
    // Face1: the same picture, other parameters - a pair. Pocket1: the same.
    collect(
        &f.repo,
        "HEAD",
        &f.cli,
        &h,
        "G0 X2",
        "Face1:p9:A Pocket1:p2:B",
        &f.pngs,
    );
    let card = card_build(&b, &h, &f.root.join("cards"));
    let files = pngs_of(&card);
    assert_eq!(files.len(), 2, "{files:?}");
    assert!(files[0].ends_with("01-Face1.before.png"), "{files:?}");

    // The head's render stops at its last operation (rendered first): the
    // run's error is kept, and the operations it never reached say so.
    let h2 = f.root.join("head2-out");
    collect(
        &f.repo,
        "HEAD",
        &f.cli,
        &h2,
        "G0 X2",
        "Face1:p1:A Pocket1:p2:X",
        &f.pngs,
    );
    let hr = h2.join("renders/examples/catalog/2d/slots");
    let err = std::fs::read_to_string(hr.join("error.txt")).unwrap();
    assert_eq!(err, "render stopped: camcraft-cli: the sim stopped\n");
    assert!(!hr.join("0.op").exists(), "Face1 was never reached");
    let card = card_build(&b, &h2, &f.root.join("cards2"));
    let files = pngs_of(&card);
    assert_eq!(files.len(), 4, "{files:?}");
    assert!(files[0].ends_with("01-Pocket1.before.png"), "{files:?}");
    assert!(files[2].ends_with("02-Face1.before.png"), "{files:?}");
    let notes = card["pictures"]["notes"].to_string();
    let case = "examples/catalog/2d/slots";
    for want in [
        format!("{case}: after: render stopped: camcraft-cli: the sim stopped"),
        format!("{case} Pocket1: after: no picture and no refusal"),
        format!("{case} Face1: after: not rendered (the render run stopped before it)"),
    ] {
        assert!(notes.contains(&want), "{want} in {notes}");
    }
    std::fs::remove_dir_all(&f.root).unwrap();
}

#[test]
#[cfg_attr(windows, ignore = "needs bash: this tool runs on Linux only")]
fn without_the_render_the_card_keeps_its_plots_only() {
    let f = fixture("off");
    let (b, h) = (f.root.join("base-out"), f.root.join("head-out"));
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/collect.sh");
    for (out, text) in [(&b, "G0 X1"), (&h, "G0 X2")] {
        // A render dir of an earlier run in the same out dir is cleared.
        write(
            &out.join("renders/examples/catalog/2d/slots/0.op"),
            b"Stale\n",
        );
        let st = Command::new("bash")
            .args([
                script,
                f.repo.to_str().unwrap(),
                "HEAD",
                f.cli.to_str().unwrap(),
            ])
            .arg(out)
            .env("STUB_TEXT", text)
            .status()
            .expect("spawn");
        assert!(st.success());
        assert!(!out.join("renders").exists());
    }
    let card = card_build(&b, &h, &f.root.join("cards"));
    // The plot pairs only (text, then the PNGs of CamCraftLabs#182): no render.
    assert_eq!(card["pictures"]["status"], "image");
    let files = card["pictures"]["files"].as_array().unwrap();
    assert_eq!(files.len(), 4, "{files:?}");
    assert!(
        files
            .iter()
            .all(|f| f.as_str().is_some_and(|f| f.starts_with("plots/"))),
        "{files:?}"
    );
    assert!(
        card["pictures"].get("notes").is_none(),
        "no notes key in a card without notes"
    );
    std::fs::remove_dir_all(&f.root).unwrap();
}
