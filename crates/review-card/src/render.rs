//! CamCraft's own render in the card (CamCraftLabs#183): the before and after
//! PNG of each changed operation of each changed catalog program. The
//! pictures are made by `camcraft-cli` itself (`scripts/render.camscript`, the
//! MCP tool `render_stock` of CamCraft #182) and decoded by
//! `scripts/collect.sh` into `<collect dir>/renders/<case path>/`; this module
//! reads them on both sides, pairs them by operation key and attaches them to
//! the card. Our own code; the PNG signature is from the PNG specification
//! (ISO/IEC 15948, section 5.2).

use std::collections::BTreeMap;
use std::path::Path;

use crate::card::{Card, Kind, Output, Status};

/// The first eight bytes of every PNG file (PNG specification, 5.2).
pub const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

/// The side of a pair that has no picture: one pixel in the render's own
/// background colour (236, 238, 241). Why it is blank is in `pictures.notes`.
pub const BLANK_PNG: [u8; 69] = [
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53,
    0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x78, 0xda, 0x63, 0x78, 0xf3, 0xee, 0x23,
    0x00, 0x05, 0x95, 0x02, 0xcc, 0x3b, 0x00, 0xa0, 0xcf, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e,
    0x44, 0xae, 0x42, 0x60, 0x82,
];

/// The render of one operation: the stock after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpRender {
    pub key: String,
    /// The operation's `get_job` entry, as text.
    pub params: String,
    pub png: Option<Vec<u8>>,
    /// Why there is no picture (render_stock's refusal, or a bad file).
    pub refused: Option<String>,
}

/// The renders of one case, in program order, and why the run stopped.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CaseRenders {
    pub ops: Vec<OpRender>,
    pub error: Option<String>,
}

/// Case directory (`examples/catalog/<family>/<case>`) to its renders.
pub type Renders = BTreeMap<String, CaseRenders>;

/// Reads `<dir>/renders/**`. No `renders` directory: no renders (collect
/// ran without `COLLECT_RENDER=1`).
pub fn read(dir: &Path) -> Result<Renders, String> {
    let mut out = Renders::new();
    let root = dir.join("renders");
    if root.is_dir() {
        walk(&root, "", &mut out)?;
    }
    Ok(out)
}

fn text(p: &Path) -> Result<String, String> {
    std::fs::read_to_string(p)
        .map(|t| t.trim_end().to_string())
        .map_err(|e| format!("{}: {e}", p.display()))
}

fn walk(dir: &Path, rel: &str, out: &mut Renders) -> Result<(), String> {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .collect::<Result<_, _>>()
        .map_err(|e| format!("{}: {e}", dir.display()))?;
    entries.sort_by_key(|e| e.file_name());
    let mut case = CaseRenders::default();
    let mut found = false;
    let mut ops: Vec<(usize, OpRender)> = Vec::new();
    for e in entries {
        let name = e.file_name().to_string_lossy().into_owned();
        let path = e.path();
        if path.is_dir() {
            let sub = if rel.is_empty() {
                name
            } else {
                format!("{rel}/{name}")
            };
            walk(&path, &sub, out)?;
            continue;
        }
        if name == "error.txt" {
            case.error = Some(text(&path)?);
            found = true;
            continue;
        }
        let Some(i) = name
            .strip_suffix(".op")
            .and_then(|n| n.parse::<usize>().ok())
        else {
            continue;
        };
        found = true;
        let side = |ext: &str| dir.join(format!("{i}.{ext}"));
        let (mut png, mut refused) = (None, None);
        if side("png").is_file() {
            let bytes = std::fs::read(side("png"))
                .map_err(|e| format!("{}: {e}", side("png").display()))?;
            if bytes.starts_with(&PNG_SIGNATURE) {
                png = Some(bytes);
            } else {
                refused = Some("the render file is not a PNG".to_string());
            }
        } else if side("refused").is_file() {
            refused = Some(text(&side("refused"))?);
        } else {
            refused = Some("no picture and no refusal".to_string());
        }
        let params = if side("params").is_file() {
            text(&side("params"))?
        } else {
            String::new()
        };
        ops.push((
            i,
            OpRender {
                key: text(&path)?,
                params,
                png,
                refused,
            },
        ));
    }
    if found {
        ops.sort_by_key(|(i, _)| *i);
        case.ops = ops.into_iter().map(|(_, o)| o).collect();
        out.insert(rel.to_string(), case);
    }
    Ok(())
}

/// The case directories of the changed, added and removed catalog programs,
/// in card order.
fn changed_cases(outputs: &[Output]) -> Vec<String> {
    let mut cases: Vec<String> = Vec::new();
    for o in outputs {
        if o.kind != Kind::Program
            || o.status == Status::Identical
            || !o.path.starts_with("examples/catalog/")
        {
            continue;
        }
        if let Some((dir, _)) = o.path.rsplit_once('/')
            && !cases.iter().any(|c| c == dir)
        {
            cases.push(dir.to_string());
        }
    }
    cases
}

fn changed(b: &OpRender, h: &OpRender) -> bool {
    b.params != h.params || b.png != h.png || b.refused != h.refused
}

fn file_part(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// The image pairs of a card and the notes on them. Nothing (no files, no
/// notes) when neither side was rendered.
pub fn pairs(
    outputs: &[Output],
    base: &Renders,
    head: &Renders,
) -> (Vec<(String, Vec<u8>)>, Vec<String>) {
    let (mut files, mut notes) = (Vec::new(), Vec::new());
    if base.is_empty() && head.is_empty() {
        return (files, notes);
    }
    let none = CaseRenders::default();
    for case in changed_cases(outputs) {
        let (b, h) = (base.get(&case), head.get(&case));
        for (side, r, all) in [("before", b, base), ("after", h, head)] {
            match r {
                // A side with no render at all was collected without it.
                None if all.is_empty() => notes.push(format!(
                    "{case}: {side}: no render (this side was collected without COLLECT_RENDER=1)"
                )),
                None => notes.push(format!(
                    "{case}: {side}: no render (the case did not post clean)"
                )),
                Some(CaseRenders { error: Some(e), .. }) => {
                    notes.push(format!("{case}: {side}: {e}"))
                }
                Some(_) => {}
            }
        }
        let stopped = |r: Option<&CaseRenders>| r.is_some_and(|c| c.error.is_some());
        let (b_stopped, h_stopped) = (stopped(b), stopped(h));
        let (b, h) = (b.unwrap_or(&none), h.unwrap_or(&none));
        let mut keys: Vec<&str> = h.ops.iter().map(|o| o.key.as_str()).collect();
        for o in &b.ops {
            if !keys.contains(&o.key.as_str()) {
                keys.push(&o.key);
            }
        }
        let mut n = 0;
        for key in keys {
            let bo = b.ops.iter().find(|o| o.key == key);
            let ho = h.ops.iter().find(|o| o.key == key);
            if let (Some(x), Some(y)) = (bo, ho)
                && !changed(x, y)
            {
                continue;
            }
            n += 1;
            let stem = format!(
                "images/{}__{n:02}-{}",
                case.replace('/', "__"),
                file_part(key)
            );
            for (side, o) in [("before", bo), ("after", ho)] {
                let png = match o {
                    Some(OpRender { png: Some(p), .. }) => p.clone(),
                    Some(OpRender { refused, .. }) => {
                        let why = refused.as_deref().unwrap_or("no picture");
                        notes.push(format!("{case} {key}: {side}: {why}"));
                        BLANK_PNG.to_vec()
                    }
                    None => {
                        let (at, stop) = if side == "before" {
                            ("the base", b_stopped)
                        } else {
                            ("the head", h_stopped)
                        };
                        let why = if stop {
                            "not rendered (the render run stopped before it)".to_string()
                        } else {
                            format!("no such operation at {at}")
                        };
                        notes.push(format!("{case} {key}: {side}: {why}"));
                        BLANK_PNG.to_vec()
                    }
                };
                files.push((format!("{stem}.{side}.png"), png));
            }
        }
    }
    (files, notes)
}

/// Adds the image pairs to the card (`pictures.status` becomes `image` when
/// there is one) and returns the files to write beside it.
pub fn attach(card: &mut Card, base: &Renders, head: &Renders) -> Vec<(String, Vec<u8>)> {
    let (files, notes) = pairs(&card.outputs, base, head);
    if !files.is_empty() {
        card.pictures.status = "image".to_string();
    }
    card.pictures
        .files
        .extend(files.iter().map(|(n, _)| n.clone()));
    card.pictures.notes.extend(notes);
    files
}

/// Writes the image files into the card directory.
pub fn write(dir: &Path, files: &[(String, Vec<u8>)]) -> Result<(), String> {
    for (name, bytes) in files {
        let p = dir.join(name);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        std::fs::write(&p, bytes).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_that_is_not_a_png_is_a_refusal_and_order_is_by_index() {
        let dir =
            std::env::temp_dir().join(format!("review-card-render-unit-{}", std::process::id()));
        let case = dir.join("renders/examples/catalog/2d/s");
        std::fs::create_dir_all(&case).unwrap();
        for (name, bytes) in [
            ("10.op", b"Late\n".as_slice()),
            ("10.png", BLANK_PNG.as_slice()),
            ("2.op", b"Early\n".as_slice()),
            ("2.png", b"<html>".as_slice()),
        ] {
            std::fs::write(case.join(name), bytes).unwrap();
        }
        let r = read(&dir).unwrap();
        let ops = &r["examples/catalog/2d/s"].ops;
        assert_eq!(ops[0].key, "Early");
        assert_eq!(
            ops[0].refused.as_deref(),
            Some("the render file is not a PNG")
        );
        assert_eq!(ops[1].key, "Late");
        assert_eq!(ops[1].png.as_deref(), Some(BLANK_PNG.as_slice()));
        assert!(read(&dir.join("nothing")).unwrap().is_empty());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_side_collected_without_the_render_is_not_called_unposted() {
        let path = "examples/catalog/2d/s/s.nc";
        let outputs = vec![Output {
            path: path.to_string(),
            source: "catalog".to_string(),
            kind: Kind::Program,
            status: Status::Changed,
            added: 1,
            removed: 1,
            diff_file: None,
        }];
        let other: Renders = [("examples/catalog/2d/t".to_string(), CaseRenders::default())].into();
        let head: Renders = [(
            "examples/catalog/2d/s".to_string(),
            CaseRenders {
                ops: vec![OpRender {
                    key: "Face1".to_string(),
                    params: String::new(),
                    png: Some(BLANK_PNG.to_vec()),
                    refused: None,
                }],
                error: None,
            },
        )]
        .into();
        let (_, notes) = pairs(&outputs, &Renders::new(), &head);
        assert_eq!(
            notes[0],
            "examples/catalog/2d/s: before: no render (this side was collected without COLLECT_RENDER=1)"
        );
        // A side with renders of other cases: this case did not post clean.
        let (_, notes) = pairs(&outputs, &other, &head);
        assert_eq!(
            notes[0],
            "examples/catalog/2d/s: before: no render (the case did not post clean)"
        );
    }
}
