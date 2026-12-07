//! Reader and linker tests on a small graph made for the tests (no real repository graph).

use std::path::PathBuf;

use graphify_import::{code_tokens, link_facts, load_dir, parse, table};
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
    assert_eq!(g.nodes.len(), 7);
    assert_eq!(g.edges.len(), 2);
    assert_eq!(g.nodes[0].line, Some(40));
    assert_eq!(g.nodes[0].community, Some(0));
    assert_eq!(g.edges[1].relation, "references");
}

#[test]
fn edges_key_is_read_too() {
    let g = parse(r#"{"nodes":[{"id":"a"},{"id":"b"}],"edges":[{"source":"a","target":"b"}]}"#)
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
    assert!(message(r#"{"format_version":2,"nodes":[],"links":[]}"#).contains("format_version 2"));
    assert!(
        message(r#"{"graph":{"format_version":"x"},"nodes":[],"links":[]}"#)
            .contains("format_version")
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
