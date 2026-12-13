//! A packed move cache (`cache_gz`, CamCraftLabs#533) reads as the plain one.
//! Provenance: our own test project, in CamCraft's project field names.

use serde_json::{Value, json};

fn project(key: &str, value: Value) -> String {
    let mut operation = json!({ "tool": "T", "params": { "pocket": {} } });
    operation[key] = value;
    json!({ "entities": [
        { "kind": "tool", "name": "T", "tool": { "diameter": 6.0 } },
        { "kind": "operation", "name": "A", "operation": operation }
    ] })
    .to_string()
}

#[test]
fn a_packed_cache_gives_the_loop_of_the_plain_one() {
    let corners = [[0, 0], [10, 0], [10, 10], [0, 10], [0, 0]];
    let moves: Vec<Value> = corners
        .windows(2)
        .map(|w| {
            json!({ "kind": "feed", "from": [w[0][0], w[0][1], -1], "to": [w[1][0], w[1][1], -1] })
        })
        .collect();
    let cache = json!({ "moves": moves });
    let gz = camproj_cache::pack(&cache).expect("packs");
    for json in [project("cache", cache), project("cache_gz", json!(gz))] {
        let op = offset_check::camproj::read(&json, "A", 0.01).expect("reads");
        assert_eq!((op.levels.len(), op.chains.len()), (1, 1));
    }
    let bad = project("cache_gz", json!("H4sI"));
    assert!(offset_check::camproj::read(&bad, "A", 0.01).is_err());
}
