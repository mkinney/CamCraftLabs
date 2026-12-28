//! Gravity mold labels stay in English while catalogs gain locale support.
//! Provenance: our own regression tests for CamCraftLabs#711.
mod make_common;

use mold::catalog::CATALOGS;

#[test]
fn gravity_cut_labels_keep_their_existing_words() {
    for (process, material) in [
        ("gravity-permanent", "aluminium-a356"),
        ("zamak-gravity", "zamak-3"),
    ] {
        let made = make_common::made("thick", process, material, false);
        let labels: Vec<&str> = made.plan.cuts.iter().map(|c| c.piece.as_str()).collect();
        for label in [
            "Pouring basin",
            "Sprue",
            "Sprue well",
            "Runner from the well",
            "Runner",
            "Runner extension",
            "Ingate",
            "Riser",
            "Cavity vent",
            "Runner end vent",
            "Dowel hole",
        ] {
            assert!(labels.contains(&label), "{process}: missing {label}");
        }
    }
}

#[test]
fn every_gravity_make_entry_falls_back_to_english() {
    let entries: Vec<_> = CATALOGS
        .english
        .iter()
        .filter(|(id, _)| id.starts_with("make_cast."))
        .collect();
    assert_eq!(entries.len(), 16);
    for (id, english) in entries {
        for language in ["", "unknown"] {
            assert_eq!(CATALOGS.text(language, id), *english);
        }
    }
}

#[test]
fn gravity_make_errors_keep_context_and_choices() {
    let brep = make_common::part("thick");
    let settings = make_common::settings("thick", "gravity-permanent", "aluminium-a356", false);
    let mut check = make_common::made("thick", "gravity-permanent", "aluminium-a356", false).check;
    check.cast.as_mut().expect("casting").process = "gravity-sand".into();
    let error = mold::cast_make::make("thick.brep.json", &brep, &settings, check.clone())
        .map_or_else(|error| error, |_| panic!("reference row accepted"));
    // The refusal names the processes as processes.json shows them, not their ids
    // (CamCraftLabs#1503).
    let procs = mold::data::processes().expect("processes");
    let name = |id: &str| {
        procs
            .rows
            .get(id)
            .map(|r| r.name.clone())
            .unwrap_or_else(|| id.to_string())
    };
    let choices = mold::cast::MAKE
        .iter()
        .map(|p| name(p))
        .collect::<Vec<_>>()
        .join(", ");
    assert_eq!(
        error,
        format!(
            "mold make: process {} is a reference row (its mold is rammed or poured round a pattern); mold make cuts molds for {}",
            name("gravity-sand"),
            choices
        )
    );
    assert!(!error.contains("gravity-sand"), "{error}");
    check.cast = None;
    assert_eq!(
        mold::cast_make::make("thick.brep.json", &brep, &settings, check)
            .map_or_else(|error| error, |_| panic!("noncasting accepted")),
        "mold make: not a casting check"
    );
}
