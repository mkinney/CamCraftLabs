//! Queries over the linker table: which code names a fact, which facts a node touches.

use ncfacts::Fact;

use crate::Error;
use crate::graph::{Graph, Node};
use crate::link::{Link, code_tokens, fact_codes, fact_id, link_facts};

/// A selector is a full fact id (`control:subject:qualifier:predicate`) or a bare G or M code
/// (`G83`, `g01`), which selects every fact of that code.
fn selector_code(sel: &str) -> Option<String> {
    let mut tokens = code_tokens(sel.trim());
    if tokens.len() != 1 {
        return None;
    }
    let plain = sel
        .trim()
        .get(1..)?
        .chars()
        .all(|c| c.is_ascii_digit() || c == '.');
    if plain { tokens.pop_first() } else { None }
}

/// Which code nodes name this ncfact: the linker rows of the selected facts.
/// An unknown selector, or a fact that has no G or M code, is an error with a message.
pub fn emitters<'a>(
    facts: impl IntoIterator<Item = &'a Fact>,
    graph: &Graph,
    selector: &str,
) -> Result<Vec<Link>, Error> {
    let code = selector_code(selector);
    let selected: Vec<&Fact> = facts
        .into_iter()
        .filter(|f| {
            fact_id(f) == selector || code.as_ref().is_some_and(|c| fact_codes(f).contains(c))
        })
        .collect();
    if selected.is_empty() {
        return Err(Error(format!(
            "no fact matches `{selector}` (use a fact id or a G or M code such as G83)"
        )));
    }
    if selected.iter().all(|f| fact_codes(f).is_empty()) {
        return Err(Error(format!(
            "fact `{selector}` has no G or M code in its subject, so the linker cannot place it"
        )));
    }
    Ok(link_facts(selected, graph))
}

fn node_matches(n: &Node, selector: &str) -> bool {
    let label = n.label.trim_end_matches("()");
    n.id == selector || n.label == selector || label == selector.trim_end_matches("()")
}

/// Which facts this code node touches: the linker rows of the node whose id or label is the
/// selector (a trailing `()` is ignored). An unknown node is an error with a message.
pub fn touches<'a>(
    facts: impl IntoIterator<Item = &'a Fact>,
    graph: &Graph,
    selector: &str,
) -> Result<Vec<Link>, Error> {
    let ids: Vec<&str> = graph
        .nodes
        .iter()
        .filter(|n| node_matches(n, selector))
        .map(|n| n.id.as_str())
        .collect();
    if ids.is_empty() {
        return Err(Error(format!(
            "no node has the id or label `{selector}` in the graph"
        )));
    }
    Ok(link_facts(facts, graph)
        .into_iter()
        .filter(|l| ids.contains(&l.node_id.as_str()))
        .collect())
}
