//! Rubber knife-edge English rendering and fallback (CamCraftLabs#711).
//! Provenance: our own regression cases for the existing rubber knife messages.

use super::{Knife, check};
use crate::catalog::CATALOGS;

#[test]
fn all_three_tip_forms_keep_their_english_and_fill_every_field() {
    let rules = crate::rules::rules().expect("rules");
    for (round, flat, what, measured) in [
        (
            true,
            0.123,
            "faces F1, F3 end in a rounded tip 0.12 mm across, on a 35 degree wedge",
            "rounded tip 0.12 mm across",
        ),
        (
            false,
            0.123,
            "faces F1, F3 end in a flat 0.12 mm wide, on a 35 degree wedge",
            "flat 0.12 mm",
        ),
        (
            false,
            0.0,
            "faces F1, F3 meet in a 35 degree wedge that runs out to 0 mm",
            "flat 0.00 mm",
        ),
    ] {
        let knife = Knife {
            faces: vec![1, 3],
            at: [1.0, 2.0, 3.0],
            flat,
            wedge: 34.6,
            edges: vec![],
            round,
        };
        let hits = check(&rules, &[knife]).expect("check");
        assert_eq!(hits.len(), 1);
        let f = &hits[0].finding;
        assert_eq!(f.what, format!("Knife edge that tears: {what}"));
        assert_eq!(f.why.measured.as_deref(), Some(measured));
        assert_eq!(f.why.limit.as_deref(), Some("flat at least 0.25 mm"));
        assert!(!f.what.contains('{'), "unfilled placeholder");
    }
}

#[test]
fn unsupported_languages_use_each_knife_message_in_english() {
    for (id, english) in CATALOGS
        .english
        .iter()
        .filter(|(id, _)| id.starts_with("rubber.knife."))
    {
        assert_eq!(CATALOGS.text("missing-language", id), *english);
    }
}
