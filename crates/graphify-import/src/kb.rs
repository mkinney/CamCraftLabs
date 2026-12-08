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

/// A document of a kb: a plain-text file this reader can scan for codes.
fn is_doc(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()),
        Some("md" | "txt" | "markdown")
    )
}

/// The document files under `dir`, in a sorted, repeatable order.
fn doc_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), Error> {
    let entries =
        std::fs::read_dir(dir).map_err(|e| Error(format!("cannot read {}: {e}", dir.display())))?;
    let mut paths = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| Error(format!("cannot read {}: {e}", dir.display())))?;
        paths.push(entry.path());
    }
    paths.sort();
    for path in paths {
        if path.is_dir() {
            doc_files(&path, out)?;
        } else if is_doc(&path) {
            out.push(path);
        }
    }
    Ok(())
}

fn rel_path(doc: &Path, kb_dir: &Path) -> String {
    doc.strip_prefix(kb_dir)
        .unwrap_or(doc)
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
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
        let doc = rel_path(doc, kb_dir);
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
