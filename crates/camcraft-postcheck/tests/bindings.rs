//! Every built-in binding loads, and every fact it cites is in the Labs ncfacts data with the same
//! key, object, source and page (CamCraftLabs#663). Skips when the data directory is absent.

use std::path::PathBuf;

use camcraft_ncfacts::FactSet;
use camcraft_postcheck::{Binding, Category, binding::BUILTIN, verify};

fn data_dir() -> Option<PathBuf> {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ncfacts");
    d.is_dir().then_some(d)
}

#[test]
fn builtin_bindings_load() {
    for c in BUILTIN {
        let b = Binding::builtin(c);
        assert!(b.as_ref().is_ok_and(|b| !b.rules.is_empty()), "{c}: {b:?}");
    }
    assert!(Binding::builtin("no-such-control").is_err());
}

#[test]
fn every_cited_fact_is_in_the_data() {
    let Some(dir) = data_dir() else {
        eprintln!("skipped: no data/ncfacts");
        return;
    };
    let facts = FactSet::load(&dir).expect("ncfacts data loads");
    for c in BUILTIN {
        let b = Binding::builtin(c).expect("binding");
        let problems = verify(&b, &facts);
        assert!(problems.is_empty(), "{c}:\n{}", problems.join("\n"));
    }
}

#[test]
fn verify_catches_a_wrong_page_and_a_wrong_group() {
    let Some(dir) = data_dir() else { return };
    let facts = FactSet::load(&dir).expect("ncfacts data loads");
    let mut b = Binding::builtin("linuxcnc").expect("binding");
    let text = serde_json::to_string(&b).expect("json");
    let moved = text.replacen("\"page\":958", "\"page\":959", 1);
    let wrong = Binding::from_json(&moved).expect("binding");
    assert!(!verify(&wrong, &facts).is_empty());
    if let Some(camcraft_postcheck::Rule::ModalGroup { codes, .. }) = b.rules.first_mut() {
        codes.push("G17".into());
    }
    assert!(verify(&b, &facts).iter().any(|p| p.contains("G17")));
}

#[test]
fn coverage_of_each_control() {
    // Categories with no rule are reported as not covered, never checked by a guess.
    let r = camcraft_postcheck::check(
        "G0 X1\n",
        &Binding::builtin("fanuc-0if-mc").expect("b"),
        None,
    )
    .expect("check");
    let not: Vec<Category> = r.not_covered().collect();
    assert!(not.contains(&Category::ModalGroups) && not.contains(&Category::SoftLimits));
    let r = camcraft_postcheck::check("G0 X1\n", &Binding::builtin("linuxcnc").expect("b"), None)
        .expect("check");
    // LinuxCNC has no fact for G68.
    assert_eq!(
        r.not_covered().collect::<Vec<_>>(),
        [Category::Rotation, Category::SoftLimits]
    );
}
