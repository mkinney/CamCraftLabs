//! The linker: an ncfacts fact whose subject is a G or M code, matched to code nodes that name it.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use ncfacts::Fact;

use crate::graph::{Graph, Node};

/// How a node was matched to a fact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Method {
    /// The code is a token of the node label (for example `emit_g83_cycle` or `G83`).
    Label,
    /// The code is a token of the node's source file name (for example `src/g83.rs`).
    File,
}

impl Method {
    pub fn as_str(self) -> &'static str {
        match self {
            Method::Label => "label",
            Method::File => "file",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Link {
    pub fact_id: String,
    pub node_id: String,
    pub file: String,
    pub line: Option<u32>,
    pub method: Method,
}

/// The G and M codes in a text, normalised: letter (upper case), digits without leading
/// zeros, an optional `.digits` part. `G01`, `g1` and `G1` all give `G1`. A code starts
/// after a character that is not a letter or digit (an underscore counts), and it must not
/// run into a lower-case letter (`g83x` is a word, not a code).
pub fn code_tokens(text: &str) -> BTreeSet<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = BTreeSet::new();
    for (i, c) in chars.iter().enumerate() {
        let letter = c.to_ascii_uppercase();
        if letter != 'G' && letter != 'M' {
            continue;
        }
        if i > 0 && chars[i - 1].is_alphanumeric() {
            continue;
        }
        let mut j = i + 1;
        while j < chars.len() && chars[j].is_ascii_digit() {
            j += 1;
        }
        if j == i + 1 {
            continue;
        }
        let int: String = chars[i + 1..j].iter().collect();
        let mut frac = String::new();
        if j + 1 < chars.len() && chars[j] == '.' && chars[j + 1].is_ascii_digit() {
            let mut k = j + 1;
            while k < chars.len() && chars[k].is_ascii_digit() {
                k += 1;
            }
            frac = format!(".{}", chars[j + 1..k].iter().collect::<String>());
            j = k;
        }
        if j < chars.len() && chars[j].is_ascii_lowercase() {
            continue;
        }
        let bare = int.trim_start_matches('0');
        let bare = if bare.is_empty() { "0" } else { bare };
        out.insert(format!("{letter}{bare}{frac}"));
    }
    out
}

fn fact_id(f: &Fact) -> String {
    format!(
        "{}:{}:{}:{}",
        f.control, f.subject, f.qualifier, f.predicate
    )
}

/// The code of a fact: the first word of its subject, when that word is exactly a G or M code.
fn fact_code(f: &Fact) -> Option<String> {
    let word = f.subject.split_whitespace().next()?;
    let mut tokens = code_tokens(word);
    if tokens.len() != 1 {
        return None;
    }
    let code = tokens.pop_first()?;
    let digits = word.get(1..)?;
    let plain = digits.chars().all(|c| c.is_ascii_digit() || c == '.');
    plain.then_some(code)
}

fn node_file(n: &Node) -> String {
    n.source_file.clone().unwrap_or_default()
}

fn file_name(n: &Node) -> String {
    let f = node_file(n);
    f.rsplit(['/', '\\']).next().unwrap_or("").to_owned()
}

/// Links every fact with a G or M code subject to the nodes that name that code. One row for
/// each (fact key, node, method), sorted; a key with several claims gives one row.
/// The match looks at the code only, so it is the same for every control.
pub fn link_facts<'a>(facts: impl IntoIterator<Item = &'a Fact>, graph: &Graph) -> Vec<Link> {
    let node_tokens: Vec<(BTreeSet<String>, BTreeSet<String>)> = graph
        .nodes
        .iter()
        .map(|n| (code_tokens(&n.label), code_tokens(&file_name(n))))
        .collect();
    let mut out = BTreeSet::new();
    for f in facts {
        let Some(code) = fact_code(f) else { continue };
        let id = fact_id(f);
        for (n, (by_label, by_file)) in graph.nodes.iter().zip(&node_tokens) {
            for (hit, method) in [(by_label, Method::Label), (by_file, Method::File)] {
                if hit.contains(&code) {
                    out.insert(Link {
                        fact_id: id.clone(),
                        node_id: n.id.clone(),
                        file: node_file(n),
                        line: n.line,
                        method,
                    });
                }
            }
        }
    }
    out.into_iter().collect()
}

/// The table, tab separated, one header line: fact id, node id, file, line, how matched.
pub fn table(links: &[Link]) -> String {
    let mut s = String::from("fact_id\tnode_id\tfile\tline\tmethod\n");
    for l in links {
        let line = l.line.map_or_else(String::new, |n| n.to_string());
        let _ = writeln!(
            s,
            "{}\t{}\t{}\t{}\t{}",
            l.fact_id,
            l.node_id,
            l.file,
            line,
            l.method.as_str()
        );
    }
    s
}
