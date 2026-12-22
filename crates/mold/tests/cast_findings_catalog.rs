//! Gravity feed text and measurements retain their English output (CamCraftLabs#711).
//! Provenance: regression fixtures generated from our pre-catalog implementation.
use mold::cast_findings::{Crucible, FeedCheck, feed, melt};
use mold::data::{crucibles, materials};
use mold::rules::rules;
use serde_json::{Value, json};

fn rendered() -> Vec<Value> {
    let rules = rules().expect("rules");
    let f = FeedCheck {
        choke_mm2: 100.0,
        sprue_taper: 0.00123,
        narrow_end_down: false,
        well_mm2: 1.23,
        well_depth: 2.34,
        runner_mm2: 12.34,
        runner_depth: 5.67,
        gate_mm2: 23.45,
        basin_depth: 1.23,
        extension: 2.34,
        casting_modulus: 10.12,
        riser_moduli: vec![1.23],
        vents: 0,
        melt_mm3: 1_000_000.0,
    };
    let mut hits = feed(&rules, &f, [1.0, 2.0, 3.0]).expect("feed");
    let mats = materials().expect("materials");
    let pots = crucibles().expect("crucibles");
    for metal in ["aluminium-a356", "bronze", "zamak-3"] {
        for pot in [
            None,
            Some(Crucible::Cm3(10.0)),
            Some(Crucible::Cm3(100_000.0)),
            Some(Crucible::Row("no-20".into())),
        ] {
            hits.extend(
                melt(
                    &rules,
                    &mats,
                    &pots,
                    (metal, &mats.rows[metal]),
                    1_000_000.0,
                    pot.as_ref(),
                    [1.0, 2.0, 3.0],
                )
                .expect("melt"),
            );
        }
    }
    hits.into_iter()
        .map(|h| {
            let f = h.finding;
            json!([
                f.rule_id,
                f.severity,
                f.what,
                f.location.detail,
                f.why.measured,
                f.why.limit
            ])
        })
        .collect()
}

#[test]
fn gravity_feed_and_melt_keep_their_rendered_text() {
    let expected: Vec<Value> = include_str!("fixtures/cast_findings_text.jsonl")
        .lines()
        .map(|s| serde_json::from_str(s).expect("fixture"))
        .collect();
    assert_eq!(rendered(), expected);
    for (id, text) in mold::catalog::CATALOGS
        .english
        .iter()
        .filter(|(id, _)| id.starts_with("feed_check."))
    {
        assert_eq!(mold::catalog::CATALOGS.text("", id), *text);
        assert_eq!(mold::catalog::CATALOGS.text("unknown", id), *text);
    }
}

#[test]
fn missing_density_and_capacity_keep_their_errors() {
    let rules = rules().expect("rules");
    let mats = materials().expect("materials");
    let mut pots = crucibles().expect("crucibles");
    let mut missing = materials().expect("materials");
    let row = missing.rows.get_mut("aluminium-a356").expect("metal");
    row.values.clear();
    let error = melt(
        &rules,
        &mats,
        &pots,
        ("aluminium-a356", row),
        1.0,
        None,
        [0.0; 3],
    )
    .expect_err("density");
    assert_eq!(
        error,
        "mold make: no density for aluminium-a356 in materials.json"
    );
    let name = pots.rows["no-20"].name.clone();
    pots.rows.get_mut("no-20").expect("pot").values.clear();
    let error = melt(
        &rules,
        &mats,
        &pots,
        ("aluminium-a356", &mats.rows["aluminium-a356"]),
        1.0,
        Some(&Crucible::Row("no-20".into())),
        [0.0; 3],
    )
    .expect_err("capacity");
    assert_eq!(error, format!("crucible {name}: no capacity from a source"));
}
