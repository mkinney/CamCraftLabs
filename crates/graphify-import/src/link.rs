//! The linker: an ncfacts fact whose subject is a G or M code, matched to code nodes that name it.

use std::collections::{BTreeMap, BTreeSet};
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

/// What a matched node does with the code it names, read from the edges of the graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    /// The node has an edge (any relation) to another node matched to the same code: it inspects it.
    Checks,
    /// The node has no edge to another node of the same code. The graph gives no evidence
    /// either way, so the role is unknown: no edge signal is not evidence that the node emits.
    Unknown,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Checks => "checks",
            Role::Unknown => "unknown",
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
    pub role: Role,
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

pub fn fact_id(f: &Fact) -> String {
    format!(
        "{}:{}:{}:{}",
        f.control, f.subject, f.qualifier, f.predicate
    )
}

/// The one code in a word, when the whole word is exactly a G or M code (`G83`, `g01`, `G83.1`).
fn plain_code(word: &str) -> Option<String> {
    let mut tokens = code_tokens(word);
    if tokens.len() != 1 {
        return None;
    }
    let digits = word.get(1..)?;
    let plain = digits.chars().all(|c| c.is_ascii_digit() || c == '.');
    if plain { tokens.pop_first() } else { None }
}

/// The codes of a fact: the first word of its subject, split on `/`, when each part is exactly
/// one G or M code. `G02/G03` gives `G2` and `G3`. `G00-override`, `G00FEED` and `G02/foo`
/// give none: the word is not a plain code list, so the fact is not linked.
pub fn fact_codes(f: &Fact) -> Vec<String> {
    let Some(word) = f.subject.split_whitespace().next() else {
        return Vec::new();
    };
    let parts: Vec<Option<String>> = word.split('/').map(plain_code).collect();
    if parts.iter().any(Option::is_none) {
        return Vec::new();
    }
    parts.into_iter().flatten().collect()
}

pub(crate) fn node_file(n: &Node) -> String {
    n.source_file.clone().unwrap_or_default()
}

pub(crate) fn file_name(n: &Node) -> String {
    let f = node_file(n);
    f.rsplit(['/', '\\']).next().unwrap_or("").to_owned()
}

/// Links every fact with a G or M code subject to the nodes that name that code. One row for
/// each (fact key, node, method), sorted; a key with several claims gives one row.
/// The match looks at the code only, so it is the same for every control. Each row also reads
/// the role of the node from the edges: a node that points at another node of the same code
/// checks it; every other matched node is unknown (no edge signal is not evidence that the
/// node emits).
pub fn link_facts<'a>(facts: impl IntoIterator<Item = &'a Fact>, graph: &Graph) -> Vec<Link> {
    let node_tokens: Vec<(BTreeSet<String>, BTreeSet<String>)> = graph
        .nodes
        .iter()
        .map(|n| (code_tokens(&n.label), code_tokens(&file_name(n))))
        .collect();
    let mut peers: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut out_edges: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (n, (by_label, by_file)) in graph.nodes.iter().zip(&node_tokens) {
        for code in by_label.iter().chain(by_file.iter()) {
            peers.entry(code.clone()).or_default().insert(n.id.clone());
        }
    }
    for e in &graph.edges {
        out_edges
            .entry(e.source.clone())
            .or_default()
            .insert(e.target.clone());
    }
    let mut out = BTreeSet::new();
    for f in facts {
        let codes = fact_codes(f);
        if codes.is_empty() {
            continue;
        }
        let id = fact_id(f);
        for (n, (by_label, by_file)) in graph.nodes.iter().zip(&node_tokens) {
            for (hit, method) in [(by_label, Method::Label), (by_file, Method::File)] {
                if codes.iter().any(|c| hit.contains(c)) {
                    let role = if codes.iter().any(|c| {
                        peers.get(c).is_some_and(|set| {
                            out_edges.get(&n.id).is_some_and(|targets| {
                                targets.iter().any(|t| t != &n.id && set.contains(t))
                            })
                        })
                    }) {
                        Role::Checks
                    } else {
                        Role::Unknown
                    };
                    out.insert(Link {
                        fact_id: id.clone(),
                        node_id: n.id.clone(),
                        file: node_file(n),
                        line: n.line,
                        method,
                        role,
                    });
                }
            }
        }
    }
    out.into_iter().collect()
}

/// The table, tab separated, one header line: fact id, node id, file, line, how matched, role.
pub fn table(links: &[Link]) -> String {
    let mut s = String::from("fact_id\tnode_id\tfile\tline\tmethod\trole\n");
    for l in links {
        let line = l.line.map_or_else(String::new, |n| n.to_string());
        let _ = writeln!(
            s,
            "{}\t{}\t{}\t{}\t{}\t{}",
            l.fact_id,
            l.node_id,
            l.file,
            line,
            l.method.as_str(),
            l.role.as_str()
        );
    }
    s
}
