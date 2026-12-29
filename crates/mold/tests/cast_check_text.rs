//! Casting check catalog regressions. Provenance: our own expected messages from cast.rs (#711).
use mold::cast;
use mold::catalog::CATALOGS;

#[test]
fn casting_errors_keep_the_supplied_values_and_choices() {
    assert_eq!(
        cast::metals("unknown").unwrap_err(),
        "process 'unknown': use injection or one of gravity-permanent, zamak-gravity, gravity-sand, gravity-plaster"
    );
    assert_eq!(
        cast::process_row("injection").unwrap_err(),
        "process 'injection' is not a casting process"
    );
    // The refusal names the material and the process as the dialog shows them, and the metals
    // that do go with it by their names, not their ids (CamCraftLabs#1503).
    assert_eq!(
        cast::metal("gravity-permanent", "not-a-metal").unwrap_err(),
        "not-a-metal: Gravity, permanent metal mold (aluminium, copper alloys) \
         does not take it; it takes Aluminium casting alloy (A356 and similar), Bronze."
    );
}

#[test]
fn every_casting_check_message_falls_back_to_english() {
    let entries: Vec<_> = CATALOGS
        .english
        .iter()
        .filter(|(id, _)| id.starts_with("cast_check."))
        .collect();
    assert_eq!(entries.len(), 12);
    for (id, english) in entries {
        assert_eq!(CATALOGS.text("", id), *english);
        assert_eq!(CATALOGS.text("unknown", id), *english);
    }
}
