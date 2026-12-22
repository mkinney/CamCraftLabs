//! Gravity-layout messages (CamCraftLabs#711): preserve English notes, precision and errors.
//! Provenance: our own regression cases against the existing layout output.

mod make_common;

use mold::cast_feed::Choke;
use mold::cast_layout::{self, Gates, Layout};
use mold::catalog::CATALOGS;
use mold::data::materials;
use mold::rules::rules;

#[test]
fn layout_notes_keep_wording_precision_and_contact_labels() {
    let layout = Layout {
        h: 4.567,
        a: 12.345,
        choke: Choke {
            area_in2: 0.12345,
            rate_lb_s: None,
            time_s: None,
            how: "sizing explanation".into(),
        },
        z_choke: 1.0,
        z_t: 20.0,
        sprue_h_in: 1.0,
    };
    let gates = Gates {
        ys: vec![1.0, 2.0],
        width: 3.456,
        thick: 0.678,
        ends: vec![4.0, 4.0],
    };
    assert_eq!(
        cast_layout::notes(&layout, &gates, [5.678, 10.234], 0.12345),
        [
            "CAST-SPRUE: choke 12.3 mm2 (0.123 in2): sizing explanation",
            "CAST-GATING: runner 4.57 mm square, two thirds above the parting plane; 2 ingate(s) 3.46 mm wide and 0.68 mm thick off its top, each as long as the runner is deep (our own choice)",
            "CAST-BASIN: 5.7 mm deep, 10.2 mm square in plan (the plan size is our own choice); the sprue stands at its +X side",
            "CAST-VENT: no source gives a vent size, so the vents are 0.1 mm deep and 0.12345 mm wide (MOLD-VENT width): our own choice, check them; the open risers vent too",
            "Gravity: MOLD-SHOT, MOLD-CLAMP and the injection flow do not apply; the pour is checked by CAST-MELT. No ejector pins: the casting is taken out by hand.",
        ]
    );
    let contacts = cast_layout::contacts(&[([0.0; 3], 2.0, 4.0)], &gates, ([0.0; 3], 1.0));
    assert_eq!(
        contacts.iter().map(|c| c.name).collect::<Vec<_>>(),
        ["riser", "ingate", "ingate"]
    );
}

#[test]
fn layout_errors_fill_values_without_changing_precision() {
    let rules = rules().expect("rules");
    let missing = cast_layout::gates(&rules, 1.0, 1.0, [0.0; 3], [10.0, 5.2468, 10.0], &|_| None);
    assert_eq!(
        missing.err().expect("missing side"),
        "mold make: no -X side of the part at Y 2.62 for the ingate"
    );
    let low = cast_layout::gates(&rules, 1.0, 1.0, [0.0; 3], [10.0; 3], &|_| {
        Some((0.0, 0.1234))
    });
    assert_eq!(
        low.err().expect("low side"),
        "mold make: the part's -X side stands only 0.12 mm above the parting plane where the ingate enters; an ingate needs 0.5 mm"
    );

    let mut table = materials().expect("materials");
    let row = table.rows.get_mut("aluminium-a356").expect("metal");
    assert_eq!(
        cast_layout::shrink(Some(12.3456), ("aluminium-a356", row)).expect_err("range"),
        "mold make: shrinkage 12.3456 % is not between 0 and 10"
    );
    row.values.remove("shrink");
    assert_eq!(
        cast_layout::shrink(None, ("aluminium-a356", row)).expect_err("missing shrinkage"),
        "mold make: no shrinkage for aluminium-a356"
    );

    let mut settings = make_common::settings("thick", "gravity-permanent", "aluminium-a356", false);
    settings.crucible = Some("a".into());
    settings.crucible_cm3 = Some(1.0);
    assert_eq!(
        cast_layout::crucible(&settings).expect_err("both"),
        "mold make: give --crucible or --crucible-cm3, not both"
    );
    settings.crucible = None;
    settings.crucible_cm3 = Some(-0.12345);
    assert_eq!(
        cast_layout::crucible(&settings).expect_err("negative"),
        "mold make: crucible volume -0.12345 cm3 is not above 0"
    );
}

#[test]
fn every_layout_entry_falls_back_to_english() {
    let entries: Vec<_> = CATALOGS
        .english
        .iter()
        .filter(|(id, _)| id.starts_with("layout_cast."))
        .collect();
    assert_eq!(entries.len(), 15);
    for (id, english) in entries {
        for language in ["", "unknown-language"] {
            assert_eq!(CATALOGS.text(language, id), *english, "{id}");
        }
    }
}
