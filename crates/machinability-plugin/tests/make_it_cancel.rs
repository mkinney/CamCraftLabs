//! **Make it** rates first (CamCraftLabs#1515): a rating that fails is told in the panel, and one that the
//! user cancels leaves the panel and its rating as they are. The run is wasm glue, so its source is held.
//! Provenance: our own test.

#[test]
fn a_cancelled_make_it_keeps_the_rating() {
    let source = include_str!("../src/component/make_it.rs");
    let body = source.split("fn make(").nth(1).expect("make");
    let run = body.find("match rate_run(").expect("the rating");
    let cancel = "Err(PluginError::Cancelled) => return Err(PluginError::Cancelled)";
    let cancel = body.find(cancel).expect("a cancel ends the call");
    let told = body
        .find("=> return tell_panel(")
        .expect("a failure is told");
    assert!(run < cancel && cancel < told, "the cancel goes first");
}
