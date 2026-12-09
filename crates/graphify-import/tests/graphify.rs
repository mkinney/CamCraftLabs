//! Reader and linker tests on a small graph made for the tests (no real repository graph).

use std::collections::BTreeSet;
use std::path::PathBuf;

use graphify_import::{
    Role, code_tokens, emitters, fact_codes, kb_table, link_facts, link_kb_docs, load_dir, parse,
    table, touches,
};
use ncfacts::parse_jsonl;

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn read(name: &str) -> String {
    std::fs::read_to_string(fixtures().join(name)).expect("fixture")
}

#[test]
fn loads_the_test_graph() {
    let g = load_dir(&fixtures()).expect("loads");
    assert_eq!(g.nodes.len(), 12);
    assert_eq!(g.edges.len(), 5);
    assert_eq!(g.nodes[0].line, Some(40));
    assert_eq!(g.nodes[0].community, Some(0));
    assert_eq!(g.edges[1].relation, "references");
}

#[test]
fn edges_key_is_read_too() {
    let g = parse(
        r#"{"graph":{"schema_version":1},"nodes":[{"id":"a"},{"id":"b"}],"edges":[{"source":"a","target":"b"}]}"#,
    )
    .expect("edges key");
    assert_eq!(g.edges.len(), 1);
    assert_eq!(g.nodes[0].label, "a");
}

fn message(text: &str) -> String {
    parse(text).expect_err("must be refused").to_string()
}

#[test]
fn refuses_bad_graphs_with_a_clear_message() {
    assert!(message("not json").contains("not valid JSON"));
    assert!(message("[]").contains("not a JSON object"));
    assert!(message("{}").contains("no `nodes` array"));
    assert!(message(r#"{"nodes":[]}"#).contains("no `links` or `edges`"));
    assert!(message(r#"{"nodes":[{}],"links":[]}"#).contains("no `id`"));
    assert!(
        message(r#"{"nodes":[{"id":"a"},{"id":"a"}],"links":[]}"#).contains("duplicate node id")
    );
    assert!(
        message(r#"{"nodes":[{"id":"a"}],"links":[{"source":"a","target":"z"}]}"#)
            .contains("unknown node `z`")
    );
    assert!(message(r#"{"nodes":[],"links":[],"graph":{}}"#).contains("no `graph.schema_version`"));
    assert!(
        message(r#"{"nodes":[],"links":[],"graph":{"schema_version":2}}"#)
            .contains("schema_version 2")
    );
    assert!(
        message(r#"{"nodes":[],"links":[],"graph":{"schema_version":"x"}}"#)
            .contains("schema_version")
    );
}

#[test]
fn missing_folder_is_an_error_not_a_panic() {
    let e = load_dir(&fixtures().join("nope")).expect_err("missing");
    assert!(e.to_string().contains("cannot read"));
}

#[test]
fn code_tokens_normalise_and_respect_boundaries() {
    let set = |s: &str| code_tokens(s).into_iter().collect::<Vec<_>>();
    assert_eq!(set("G01"), ["G1"]);
    assert_eq!(set("emit_g83_cycle"), ["G83"]);
    assert_eq!(set("g83.1_variant"), ["G83.1"]);
    assert_eq!(set("M30 and g0"), ["G0", "M30"]);
    assert!(set("log1_helper").is_empty());
    assert!(set("plan_g830x").is_empty());
    assert!(set("gm").is_empty());
}

#[test]
fn linker_table_is_pinned() {
    let g = load_dir(&fixtures()).expect("loads");
    let facts = parse_jsonl(&read("facts.jsonl"), Some("test-mill")).expect("facts");
    let t = table(&link_facts(&facts, &g));
    assert_eq!(t, read("linker.tsv"));
}

#[test]
fn seeded_fact_finds_its_known_emitter() {
    let g = load_dir(&fixtures()).expect("loads");
    let facts = parse_jsonl(&read("facts.jsonl"), Some("test-mill")).expect("facts");
    let links = link_facts(&facts, &g);
    assert!(
        links
            .iter()
            .any(|l| l.fact_id == "test-mill:G83::in_modal_group"
                && l.node_id == "n_emit_drill"
                && l.file == "crates/post/src/drill.rs"
                && l.line == Some(40))
    );
    // G99 has no code node; the log helper, the G830x word and G83.1 are not G83.
    assert!(links.iter().all(|l| !l.fact_id.contains("G99")));
    assert!(
        links
            .iter()
            .all(|l| !["n_log", "n_word", "n_sub"].contains(&l.node_id.as_str()))
    );
}

#[test]
fn role_reads_checks_and_unknown_from_the_edges() {
    let g = load_dir(&fixtures()).expect("loads");
    let links = link_facts(&test_facts(), &g);
    let role = |fact: &str, node: &str| {
        links
            .iter()
            .find(|l| l.fact_id == fact && l.node_id == node)
            .map(|l| l.role)
    };
    // the check node points at the emit node of the same code: it checks
    assert_eq!(
        role("test-mill:G83::in_modal_group", "n_check_q"),
        Some(Role::Checks)
    );
    // seeded: a check node for G01 points at the G01 emitter
    assert_eq!(
        role("test-mill:G01::in_modal_group", "n_check_linear"),
        Some(Role::Checks)
    );
    // seeded: the emitter calls a same-code helper of its own crate, so it reads as checks
    // even though it emits (a known limit of the one signal, pinned here)
    assert_eq!(
        role("test-mill:G83::in_modal_group", "n_emit_drill"),
        Some(Role::Checks)
    );
    // no edge signal is unknown, not a claim that the node emits
    assert_eq!(
        role("test-mill:G83::in_modal_group", "n_format_peck"),
        Some(Role::Unknown)
    );
    assert_eq!(
        role("test-mill:G01::in_modal_group", "n_linear"),
        Some(Role::Unknown)
    );
    // seeded: the fact's codes are one unit: a node matched to G2 of the G02/G03 fact,
    // pointing at the G3 node, reads as checks
    assert_eq!(
        role("test-mill:G02/G03::in_modal_group", "n_g2_note"),
        Some(Role::Checks)
    );
    assert_eq!(
        role("test-mill:G02/G03::in_modal_group", "n_arc"),
        Some(Role::Unknown)
    );
    // every checking row is a seeded edge case; no other node reads as checks
    assert_eq!(
        links
            .iter()
            .filter(|l| l.role == Role::Checks)
            .map(|l| l.node_id.as_str())
            .collect::<BTreeSet<_>>(),
        BTreeSet::from(["n_check_linear", "n_g2_note", "n_check_q", "n_emit_drill"])
    );
}

#[test]
fn kb_docs_link_with_the_same_matcher() {
    let g = load_dir(&fixtures()).expect("loads");
    let t = kb_table(&link_kb_docs(&fixtures().join("kb"), &g).expect("kb"));
    assert_eq!(t, read("kb.tsv"));
    // the walk reads a document of a subfolder, and the `/` join keeps the table the same
    assert!(t.contains("sub/deep.txt\tG83\tn_check_q"));
    // a document with an upper-case extension is a document too
    assert!(t.contains("sub/case.MD\tG1\tn_linear"));
    // a file that is not a document never links, even when it names codes
    assert!(!t.contains("skip.pdf"));
    assert!(!t.contains("data.json"));
    // privacy: a row holds the document path relative to the kb folder, never the folder itself
    assert!(!t.contains(&fixtures().display().to_string()));
}

#[cfg(unix)]
#[test]
fn kb_walk_skips_symlinks() {
    use std::os::unix::fs::symlink;
    let root = std::env::temp_dir().join(format!("graphify-import-kb-link-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("real")).expect("mkdir");
    std::fs::write(root.join("real/doc.txt"), "The G83 cycle takes a Q word.\n").expect("write");
    // a symlink to a document is not read
    symlink(root.join("real/doc.txt"), root.join("alias.txt")).expect("symlink");
    // a symlink to a folder is not followed: it would repeat the walk
    symlink(root.join("real"), root.join("real/link")).expect("symlink");
    let g = load_dir(&fixtures()).expect("loads");
    let links = link_kb_docs(&root, &g).expect("kb");
    // the one real document gives the three G83 nodes; the symlinks give nothing
    assert_eq!(links.len(), 3);
    assert!(links.iter().all(|l| l.doc == "real/doc.txt"));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn kb_missing_folder_is_an_error_not_a_panic() {
    let g = load_dir(&fixtures()).expect("loads");
    let e = link_kb_docs(&fixtures().join("nope"), &g)
        .expect_err("missing")
        .to_string();
    assert!(e.contains("cannot read"));
}

fn test_facts() -> Vec<ncfacts::Fact> {
    parse_jsonl(&read("facts.jsonl"), Some("test-mill")).expect("facts")
}

#[test]
fn fact_codes_follow_the_subject_rule() {
    let codes = |subject: &str| {
        let line = read("facts.jsonl")
            .lines()
            .next()
            .expect("line")
            .replace("#5221", subject)
            + "\n";
        fact_codes(&parse_jsonl(&line, Some("test-mill")).expect("fact")[0])
    };
    assert_eq!(codes("G83"), ["G83"]);
    assert_eq!(codes("G83 Q"), ["G83"]);
    assert_eq!(codes("G83.1"), ["G83.1"]);
    assert_eq!(codes("G02/G03"), ["G2", "G3"]);
    assert_eq!(codes("G02/G03 I J"), ["G2", "G3"]);
    // not a plain code list: skipped
    assert!(codes("G00-override").is_empty());
    assert!(codes("G00FEED").is_empty());
    assert!(codes("G02/foo").is_empty());
    assert!(codes("#5221").is_empty());
}

#[test]
fn slash_subject_links_to_both_codes_and_a_dash_subject_to_none() {
    let g = load_dir(&fixtures()).expect("loads");
    let facts = test_facts();
    let links = link_facts(&facts, &g);
    // G02/G03 reaches the G03 node; G00-override has a G00 node (`n_rapid`) but is not linked.
    assert!(
        links
            .iter()
            .any(|l| l.fact_id == "test-mill:G02/G03::in_modal_group" && l.node_id == "n_arc")
    );
    assert!(links.iter().all(|l| l.node_id != "n_rapid"));
    assert!(links.iter().all(|l| !l.fact_id.contains("override")));
}

fn rows(links: &[graphify_import::Link]) -> Vec<(String, String)> {
    links
        .iter()
        .map(|l| (l.fact_id.clone(), l.node_id.clone()))
        .collect()
}

#[test]
fn emitters_by_code_and_by_fact_id() {
    let g = load_dir(&fixtures()).expect("loads");
    let facts = test_facts();
    let by_code = emitters(&facts, &g, "g083").expect("code");
    // G83 and `G83 Q` facts, three nodes each; the G83.1 node is not G83.
    assert_eq!(by_code.len(), 6);
    assert!(by_code.iter().all(|l| l.node_id != "n_sub"));
    let by_id = emitters(&facts, &g, "test-mill:M30::ends").expect("id");
    assert_eq!(
        rows(&by_id),
        [("test-mill:M30::ends".to_owned(), "n_end".to_owned())]
    );
    // a code in a slash subject finds the fact
    let arc = emitters(&facts, &g, "G03").expect("arc");
    assert_eq!(rows(&arc)[0].1, "n_arc");
}

#[test]
fn emitters_refuses_unknown_and_unplaceable_selectors() {
    let g = load_dir(&fixtures()).expect("loads");
    let facts = test_facts();
    let e = emitters(&facts, &g, "G777")
        .expect_err("unknown")
        .to_string();
    assert!(e.contains("no fact matches `G777`"));
    let e = emitters(&facts, &g, "test-mill:#5221::is_a")
        .expect_err("no code")
        .to_string();
    assert!(e.contains("no G or M code"));
    // a known fact with no node is an empty answer, not an error
    assert!(emitters(&facts, &g, "G99").expect("no node").is_empty());
}

#[test]
fn touches_by_node_id_and_label() {
    let g = load_dir(&fixtures()).expect("loads");
    let facts = test_facts();
    let by_id = touches(&facts, &g, "n_emit_drill").expect("id");
    let by_label = touches(&facts, &g, "emit_g83_cycle").expect("label");
    assert_eq!(by_id, by_label);
    assert_eq!(
        rows(&by_id),
        [
            (
                "test-mill:G83 Q::takes_word".to_owned(),
                "n_emit_drill".to_owned()
            ),
            (
                "test-mill:G83::in_modal_group".to_owned(),
                "n_emit_drill".to_owned()
            ),
        ]
    );
    // a node that is in the graph but names no code gives no rows; an unknown node is an error
    assert!(touches(&facts, &g, "n_log").expect("no facts").is_empty());
    let e = touches(&facts, &g, "nope")
        .expect_err("unknown")
        .to_string();
    assert!(e.contains("no node has the id or label `nope`"));
}
