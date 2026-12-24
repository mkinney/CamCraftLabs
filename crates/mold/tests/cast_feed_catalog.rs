//! Gravity feed text regressions for #711.
//! Provenance: our existing cast_feed wording and public material/rule fixtures.

use mold::cast_feed::{choke, choke_area_in2};
use mold::catalog::CATALOGS;
use mold::data::materials;
use mold::rules::rules;

#[test]
fn choke_notes_keep_precision_citation_and_unknown_rate() {
    let rules = rules().expect("rules");
    let mats = materials().expect("materials");
    let al = choke(
        &rules,
        ("aluminium-a356", &mats.rows["aluminium-a356"]),
        100.0004,
        0.23456,
        7.126,
    )
    .expect("aluminium choke");
    assert_eq!(
        al.how,
        "Chastain's choke for 100.000 lb poured at 14.800 lb/s (thinnest section 0.235 in) through 7.13 in of sprue, liquid density 0.079 lb/in3 (Chastain, Metal Casting: A Sand Casting Manual for the Small Foundry (2004), p. 89)"
    );
    let zinc =
        choke(&rules, ("zamak-3", &mats.rows["zamak-3"]), 100.0, 0.25, 7.0).expect("zinc choke");
    assert_eq!(
        zinc.how,
        "not known: no source gives a pour rate for Zamak 3, so the choke is the 0.5 in sprue at the low end of Chastain's 0.5-0.75 in for small-foundry castings"
    );
    assert!(zinc.rate_lb_s.is_none() && zinc.time_s.is_none());
}

#[test]
fn choke_errors_keep_the_offending_values_and_material() {
    let rules = rules().expect("rules");
    let mut mats = materials().expect("materials");
    let row = mats.rows.get_mut("aluminium-a356").expect("aluminium");
    row.values.clear();
    assert_eq!(
        choke(&rules, ("aluminium-a356", row), 35.0, 0.25, 7.0).expect_err("missing density"),
        "mold make: no density for aluminium-a356 in materials.json"
    );
    for (weight, rate, density, height, numbers) in [
        (0.0, 4.25, 0.079, 7.125, "0, 4.25, 0.079, 7.125"),
        (35.5, -1.0, 0.079, 7.0, "35.5, -1, 0.079, 7"),
        (35.5, 4.0, 0.0, 7.0, "35.5, 4, 0, 7"),
        (35.5, 4.0, 0.079, -7.0, "35.5, 4, 0.079, -7"),
    ] {
        assert_eq!(
            choke_area_in2(&rules, weight, rate, density, height).expect_err("invalid choke"),
            format!(
                "mold make: the choke needs a weight, pour rate, density and sprue height above 0 (got {numbers})"
            )
        );
    }
}

#[test]
fn all_gravity_feed_messages_fall_back_to_english() {
    let entries: Vec<_> = CATALOGS
        .english
        .iter()
        .filter(|(id, _)| id.starts_with("feed_cast."))
        .collect();
    assert_eq!(entries.len(), 4);
    for (id, english) in entries {
        for language in ["", "unknown", "xx"] {
            assert_eq!(CATALOGS.text(language, id), *english);
        }
    }
}
