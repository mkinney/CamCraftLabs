//! Epoxy tooling (CamCraftLabs#236): `--process epoxy-tooling` writes the injection mold of
//! CamCraftLabs#234 with the epoxy's limits as findings: the service temperature against the
//! plastic's mold and melt temperatures, the combined shrinkage, the metal frame, and the shot
//! life that no data sheet gives.

mod make_common;

use findings::Severity;
use make_common::{epoxy_settings, made, made_epoxy, part, scripts, settings};
use mold::make::make;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

fn found<'a>(m: &'a mold::make::Made, rule: &str) -> Vec<&'a findings::Finding> {
    m.report
        .findings
        .iter()
        .filter(|f| f.rule_id == rule)
        .collect()
}

#[test]
fn the_epoxy_tool_is_the_injection_mold_with_the_combined_shrinkage() {
    let e = made_epoxy("clean", "morgan-g100t", "pp", "sika-ec415");
    let i = made("clean", "morgan-g100t", "pp", false);
    // PP 1.0-2.5 % (middle 1.75 %, Rees and Catoen) plus EC-415's cure shrinkage 0.0075 in/in
    // (0.75 %, Sika EC-415 data sheet PDF p. 2).
    assert!(close(e.plan.shrink_pct, 2.5), "{}", e.plan.shrink_pct);
    assert!(close(e.plan.factor, 1.025));
    assert_eq!(e.plan.process, "epoxy-tooling");
    assert_eq!(e.plan.mold_material.as_deref(), Some("sika-ec415"));
    // The same pieces as the injection mold: sprue, seat, runner, gate, vents, pins, dowels.
    let pieces = |m: &mold::make::Made| -> Vec<String> {
        m.plan.cuts.iter().map(|c| c.piece.clone()).collect()
    };
    assert_eq!(pieces(&e), pieces(&i));
    assert_eq!(e.plan.sprue.seat, i.plan.sprue.seat);
    let (mold_s, part_s) = scripts(&e, false);
    assert_eq!(part_s["commands"][0]["params"]["factor"], 1.025);
    let note = mold_s["note"].as_str().unwrap_or("");
    assert!(
        note.contains("CamCraftLabs#236") && note.contains("sika-ec415"),
        "{note}"
    );
    let last = mold_s["commands"]
        .as_array()
        .and_then(|c| c.last())
        .cloned();
    assert_eq!(last.expect("commands")["command"], "solid.split_body");
    // The injection mold's script is unchanged.
    let (inj, _) = scripts(&i, false);
    assert!(
        inj["note"]
            .as_str()
            .unwrap_or("")
            .starts_with("CamCraftLabs#234")
    );
    // The fit runs for epoxy tooling too.
    assert!(!found(&e, "MOLD-SHOT").is_empty());
    // The shrinkage finding names both parts and both sources.
    let s = found(&e, "MOLD-SHRINK");
    assert_eq!(s.len(), 1);
    assert!(
        s[0].what.contains("1.750 %") && s[0].what.contains("0.750 %"),
        "{}",
        s[0].what
    );
    let doc = s[0].why.source.document.clone().unwrap_or_default();
    assert!(
        doc.contains("Rees and Catoen") && doc.contains("EC-415"),
        "{doc}"
    );
}

#[test]
fn a_filled_only_epoxy_takes_its_filled_shrinkage() {
    // EC-439 gives only the filled cure shrinkage, 0.001 in/in (Sika EC-439 PDF p. 2).
    let e = made_epoxy("clean", "morgan-g100t", "pp", "sika-ec439");
    assert!(
        close(e.plan.shrink_pct, 1.75 + 0.1),
        "{}",
        e.plan.shrink_pct
    );
}

#[test]
fn the_service_temperature_is_checked_against_the_mold_and_melt_temperatures() {
    // EC-415 is rated 220 C: above PP's mold temperature (15-65 C), below its melt (230-275 C).
    let e = made_epoxy("clean", "morgan-g100t", "pp", "sika-ec415");
    let lim = found(&e, "EPOXY-LIMITS");
    assert!(
        !lim.iter()
            .any(|f| f.what.contains("mold temperature range"))
    );
    let melt: Vec<_> = lim.iter().filter(|f| f.what.contains("The melt")).collect();
    assert_eq!(melt.len(), 1);
    assert_eq!(melt[0].severity, Severity::Costly);
    assert_eq!(
        melt[0].why.limit.as_deref(),
        Some("service temperature 220 C")
    );
    // EpoxAcast 655 is rated 57 C (room cure): inside PP's 15-65 C mold range.
    let low = made_epoxy("clean", "morgan-g100t", "pp", "epoxacast655");
    let mold_t: Vec<_> = found(&low, "EPOXY-LIMITS")
        .into_iter()
        .filter(|f| f.what.contains("mold temperature range"))
        .collect();
    assert_eq!(mold_t.len(), 1, "{:?}", low.report.findings);
    assert_eq!(mold_t[0].severity, Severity::Costly);
    assert_eq!(
        mold_t[0].why.limit.as_deref(),
        Some("below 57 C (service temperature)")
    );
    // Its HT rating is a note.
    assert!(low.plan.notes.iter().any(|n| n.contains("108 C")));
    // EC-439 is rated 300 F (149 C): ABS melts at 195-240 C, its mold is at 38-93 C.
    let f = made_epoxy("draft", "tormach", "abs", "sika-ec439");
    let lim = found(&f, "EPOXY-LIMITS");
    assert!(
        lim.iter()
            .any(|x| x.why.limit.as_deref() == Some("service temperature 149 C"))
    );
    assert!(
        !lim.iter()
            .any(|x| x.what.contains("mold temperature range"))
    );
}

#[test]
fn the_frame_and_the_unknown_shot_life_are_findings() {
    let e = made_epoxy("clean", "morgan-g100t", "pp", "sika-ec433");
    let lim = found(&e, "EPOXY-LIMITS");
    let frame = lim.iter().find(|f| f.what.contains("metal frame"));
    let size = |k: usize| e.plan.block_max[k] - e.plan.block_min[k];
    let dims = format!("{:.1} x {:.1} x {:.1} mm", size(0), size(1), size(2));
    assert!(frame.is_some_and(|f| f.what.contains(&dims)), "{lim:?}");
    let life = lim
        .iter()
        .find(|f| f.what.contains("OPEN-EPOXY-LIFE") && f.severity == Severity::Note);
    // Mini-Jector epoxy cavities, one thousand parts or less (manual p. 39).
    assert!(
        life.is_some_and(|f| f.what.contains("1000 parts")),
        "{lim:?}"
    );
    // EC-433 also gives an intermittent rating, 177 C.
    assert!(e.plan.notes.iter().any(|n| n.contains("177 C")));
}

#[test]
fn bad_epoxy_settings_are_refused() {
    let p = part("clean");
    let s = epoxy_settings("clean", "morgan-g100t", "pp", "mold-star");
    assert!(make("clean.brep.json", &p, &s).is_err_and(|e| e.contains("--mold-material")));
    let mut s = settings("clean", "morgan-g100t", "pp", false);
    s.mold_material = Some("sika-ec415".into());
    assert!(make("clean.brep.json", &p, &s).is_err_and(|e| e.contains("--mold-material")));
    let mut s = settings("clean", "morgan-g100t", "pp", false);
    s.process = "resin-silicone".into();
    assert!(make("clean.brep.json", &p, &s).is_err_and(|e| e.contains("not a two-plate mold")));
    // Without --mold-material: the first epoxy of the process row (EC-415).
    let mut s = epoxy_settings("clean", "morgan-g100t", "pp", "x");
    s.mold_material = None;
    let m = make("clean.brep.json", &p, &s).expect("default epoxy");
    assert_eq!(m.plan.mold_material.as_deref(), Some("sika-ec415"));
    // A given shrinkage is the whole shrinkage.
    s.shrink_pct = Some(2.0);
    let m = make("clean.brep.json", &p, &s).expect("given");
    assert!(close(m.plan.factor, 1.02));
    assert!(found(&m, "MOLD-SHRINK")[0].what.contains("given"));
}

#[test]
fn a_plastic_with_no_shrinkage_in_percent_is_not_reported_as_zero() {
    // The shrinkage is given and the plastic has none in %: the note says so, no "0.000 %".
    let t = mold::fit::Tables::shipped().expect("tables");
    let job = mold::fit::Job {
        process: "epoxy-tooling".into(),
        material: "pp".into(),
        machine: "morgan-g100t".into(),
        pull: [0.0, 0.0, 1.0],
        cavities: 1,
        feed: mold::fit::Feed::default(),
        block_mm: None,
        flow: None,
    };
    let (f, _) = mold::epoxy::limits(&t, &job, "sika-ec415", (None, 2.0, true)).expect("given");
    let s: Vec<_> = f.iter().filter(|x| x.rule_id == "MOLD-SHRINK").collect();
    assert!(s[0].what.contains("no shrinkage in % for"), "{}", s[0].what);
    assert!(!s[0].what.contains("0.000 %"), "{}", s[0].what);
    // Not given and none in %: an error, not a scale by 0 %.
    let e = mold::epoxy::limits(&t, &job, "sika-ec415", (None, 2.0, false)).expect_err("none");
    assert!(e.contains("no shrinkage in %"), "{e}");
}
