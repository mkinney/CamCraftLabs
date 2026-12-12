//! The Mach3 set on the two forms of `M98` (CamCraftLabs#363, review of PR #455):
//! the internal call needs P, the external call names a file in round brackets
//! (Using Mach3Mill 1.84, PDF p.138). Both engines are checked. Our own programs.

use std::path::Path;

/// MACH3-10 fires on this block, in the Labs engine and the fold-in crate alike.
fn fires(block: &str) -> bool {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules/generated/mach3.toml");
    let labs = nc_lint::RuleSet::from_toml(&std::fs::read_to_string(path).unwrap()).unwrap();
    let foldin = camcraft_nclint::RuleSet::builtin("mach3").unwrap();
    let a: Vec<String> = nc_lint::lint(block, &labs)
        .into_iter()
        .map(|f| f.rule)
        .collect();
    let b: Vec<String> = camcraft_nclint::lint(block, &foldin)
        .into_iter()
        .map(|f| f.rule)
        .collect();
    assert_eq!(a, b, "the engines differ on {block}");
    assert!(a.iter().all(|r| r == "MACH3-10"), "{block}: {a:?}");
    !a.is_empty()
}

#[test]
fn an_external_m98_call_needs_no_p() {
    for good in [
        "M98 (external.nc)\n",
        "M98(external.nc) L3\n",
        "N10 M98 (external.nc) Q2\n",
        "M98 P1000\n",
        "M98 P1000 L2 (pocket)\n",
    ] {
        assert!(!fires(good), "{good}");
    }
}

#[test]
fn an_m98_call_with_neither_p_nor_a_file_is_an_error() {
    for bad in [
        "M98\n",
        "M98 L3\n",
        "M98 ()\n",
        "M98 ( )\n",
        "M98 (external.nc\n",
        "(external.nc) M98\n",
        "M98 L3 (call the pocket)\n",
    ] {
        assert!(fires(bad), "{bad}");
    }
}

#[test]
fn the_file_form_is_only_for_mach3_m98() {
    // A comment after another code does not stand in for its word.
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rules/generated/mach4.toml");
    let mach4 = nc_lint::RuleSet::from_toml(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert!(!nc_lint::lint("M98 (external.nc)\n", &mach4).is_empty());
}
