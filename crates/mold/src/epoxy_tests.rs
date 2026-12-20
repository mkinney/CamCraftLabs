//! Tests of EPOXY-LIMITS (CamCraftLabs#236) at the edges of the mold and melt temperatures.

use super::*;
use crate::data::parse_table;
use crate::fit::{Feed, Job, Tables};

/// The findings for PP in EpoxAcast 655 with its service temperature set to `service` C.
fn limits(service: f64) -> Vec<Finding> {
    let mut mats: serde_json::Value = serde_json::from_str(crate::MATERIALS_JSON).expect("json");
    mats["rows"]["epoxacast655"]["values"]["service"]["max"] = service.into();
    let t = Tables {
        materials: parse_table("m", &mats.to_string()).expect("table"),
        ..Tables::shipped().expect("tables")
    };
    let job = Job {
        process: PROCESS.into(),
        material: "pp".into(),
        machine: "morgan-g100t".into(),
        pull: [0.0, 0.0, 1.0],
        cavities: 1,
        feed: Feed::default(),
        block_mm: None,
        flow: None,
    };
    let c = Ctx {
        t: &t,
        job: &job,
        process: &t.processes.rows[PROCESS],
        material: &t.materials.rows["pp"],
        machine: &t.machines.rows["morgan-g100t"],
    };
    let e = choose(c.process, &t.materials, Some("epoxacast655")).expect("epoxy");
    findings(&c, &e, Some(1.75), 1.81, false, [1.0; 3])
        .expect("findings")
        .0
}

fn mold_temp(f: &[Finding]) -> Vec<Severity> {
    f.iter()
        .filter(|x| x.what.contains("mold temperature"))
        .map(|x| x.severity)
        .collect()
}

#[test]
fn an_epoxy_rated_at_or_below_the_coolest_mold_temperature_will_fail() {
    // PP's mold runs at 15-65 C (Rees and Catoen pp. 217, 219).
    assert_eq!(mold_temp(&limits(15.0)), vec![Severity::WillFail]);
    assert_eq!(mold_temp(&limits(40.0)), vec![Severity::Costly]);
    assert_eq!(mold_temp(&limits(65.0)), vec![Severity::Costly]);
    assert!(mold_temp(&limits(66.0)).is_empty());
    // Rated above the melt's top (275 C): no melt finding either.
    assert!(!limits(280.0).iter().any(|x| x.what.contains("The melt")));
}
