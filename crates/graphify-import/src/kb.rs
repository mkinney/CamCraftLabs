//! kb links: documents of the user's local kb, matched to code nodes with the same code matcher.
//! Our own code; the documents stay on the user's machine and are never published (CamCraftLabs#58).

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crate::Error;
use crate::graph::Graph;
use crate::link::{Method, code_tokens, file_name, node_file};

/// One row: a kb document names a code, and a code node names the same code.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct KbLink {
    /// The document path, relative to the kb folder (never an absolute or home path).
    pub doc: String,
    pub code: String,
    pub node_id: String,
    pub file: String,
    pub line: Option<u32>,
    pub method: Method,
}

/// A document of a kb: a plain-text file this reader can scan for codes. The extension is
/// compared without case, so `.MD` and `.md` are both documents.
fn is_doc(path: &Path) -> bool {
    match path.extension().and_then(|e| e.to_str()) {
        Some(e) => {
            e.eq_ignore_ascii_case("md")
                || e.eq_ignore_ascii_case("txt")
                || e.eq_ignore_ascii_case("markdown")
        }
        None => false,
    }
}

/// The document files under `dir`, in a sorted, repeatable order. Symlinks are skipped: a
/// symlink to a folder cannot repeat the walk, and a symlink to a document is not read.
fn doc_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), Error> {
    let entries =
        std::fs::read_dir(dir).map_err(|e| Error(format!("cannot read {}: {e}", dir.display())))?;
    let mut found = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| Error(format!("cannot read {}: {e}", dir.display())))?;
        let kind = entry
            .file_type()
            .map_err(|e| Error(format!("cannot read {}: {e}", dir.display())))?;
        found.push((entry.path(), kind));
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));
    for (path, kind) in found {
        if kind.is_dir() {
            doc_files(&path, out)?;
        } else if kind.is_file() && is_doc(&path) {
            out.push(path);
        }
    }
    Ok(())
}

/// The document path relative to the kb folder, joined with `/` so the table is the same on
/// Windows and Unix. A path that is not under the kb folder is an error, never a fallback to
/// the full path: the privacy promise must not rest on a fallback.
fn rel_path(doc: &Path, kb_dir: &Path) -> Result<String, Error> {
    let rest = doc.strip_prefix(kb_dir).map_err(|_| {
        Error(format!(
            "{} is not under the kb folder {}",
            doc.display(),
            kb_dir.display()
        ))
    })?;
    Ok(rest
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/"))
}

/// A graph node with its code tokens, ready to match against a document.
struct NodeCodes {
    id: String,
    file: String,
    label_codes: BTreeSet<String>,
    file_codes: BTreeSet<String>,
    line: Option<u32>,
}

/// Links every document of a local kb folder to the code nodes that name the same G or M code,
/// with the same matcher as the fact linker: the code is a token of the node label or of the
/// node's source file name. A row holds the document path relative to the kb folder, so the
/// output never shows where on the machine the kb is.
pub fn link_kb_docs(kb_dir: &Path, graph: &Graph) -> Result<Vec<KbLink>, Error> {
    let mut docs = Vec::new();
    doc_files(kb_dir, &mut docs)?;
    let node_codes: Vec<NodeCodes> = graph
        .nodes
        .iter()
        .map(|n| NodeCodes {
            id: n.id.clone(),
            file: node_file(n),
            label_codes: code_tokens(&n.label),
            file_codes: code_tokens(&file_name(n)),
            line: n.line,
        })
        .collect();
    let mut out = BTreeSet::new();
    for doc in &docs {
        let text = std::fs::read_to_string(doc)
            .map_err(|e| Error(format!("cannot read {}: {e}", doc.display())))?;
        let doc = rel_path(doc, kb_dir)?;
        for code in code_tokens(&text) {
            for node in &node_codes {
                let (by_label, by_file) = (&node.label_codes, &node.file_codes);
                for (hit, method) in [(by_label, Method::Label), (by_file, Method::File)] {
                    if hit.contains(&code) {
                        out.insert(KbLink {
                            doc: doc.clone(),
                            code: code.clone(),
                            node_id: node.id.clone(),
                            file: node.file.clone(),
                            line: node.line,
                            method,
                        });
                    }
                }
            }
        }
    }
    Ok(out.into_iter().collect())
}

/// The kb table, tab separated, one header line: doc, code, node id, file, line, how matched.
pub fn kb_table(links: &[KbLink]) -> String {
    let mut s = String::from("doc\tcode\tnode_id\tfile\tline\tmethod\n");
    for l in links {
        let line = l.line.map_or_else(String::new, |n| n.to_string());
        let _ = writeln!(
            s,
            "{}\t{}\t{}\t{}\t{}\t{}",
            l.doc,
            l.code,
            l.node_id,
            l.file,
            line,
            l.method.as_str()
        );
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rel_path_refuses_a_document_outside_the_kb_folder() {
        let e = rel_path(Path::new("/elsewhere/doc.md"), Path::new("/kb"))
            .expect_err("outside the kb folder");
        assert!(e.to_string().contains("is not under the kb folder"));
    }

    #[test]
    fn rel_path_joins_the_parts_with_slashes() {
        assert_eq!(
            rel_path(Path::new("/kb/sub/deep.txt"), Path::new("/kb")).expect("under the kb folder"),
            "sub/deep.txt"
        );
    }
}
