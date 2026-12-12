//! The 770MX machine file takes the operator-manual values (CamCraftLabs#99 item 4), and
//! the machine file format takes per-axis feed limits and a source for each value.

mod common;

use common::{rules_and_machine, run};
use nc_sim::Machine;
use nc_sim::machine::{Basis, SOURCED_VALUES};

fn ids(body: &str) -> Vec<String> {
    run(body).issues.into_iter().map(|i| i.rule_id).collect()
}

fn texts(body: &str, rule: &str) -> Vec<String> {
    run(body)
        .issues
        .into_iter()
        .filter(|i| i.rule_id == rule)
        .map(|i| i.what)
        .collect()
}

#[test]
fn the_770mx_file_has_the_manual_travel_and_spindle_maximum() {
    let (_, m) = rules_and_machine();
    assert_eq!([m.travel.x, m.travel.y, m.travel.z], [14.0, 7.5, 13.25]);
    assert_eq!(m.spindle.max_rpm, 10000.0);
    // Where the MF and ML manuals differ: the column of the serial prefix that the real
    // runs name, which must be the one the file itself declares (the owner's answer,
    // CamCraftLabs#173); run_records.rs tests the disagreement.
    let prefix = common::file_prefix(&common::real_records(), &m).expect("prefix");
    assert_eq!(m.serial_prefix.as_deref(), Some("MF"));
    assert_eq!(
        common::file_column(&m),
        common::prefix_column(prefix.as_deref())
    );
    assert_eq!(m.changer.pockets, 10);
}

#[test]
fn every_770mx_value_names_its_source_and_the_unconfirmed_notes_are_gone() {
    let (_, m) = rules_and_machine();
    for key in SOURCED_VALUES {
        let s = m
            .sources
            .get(key)
            .unwrap_or_else(|| panic!("no source for {key}"));
        assert!(s.source.contains("p. "), "{key}: a page is named: {s:?}");
        // The operator manual gives neither the pocket count nor the G83 gap.
        let manual = !["changer.pockets", "cycles.peck_clearance"].contains(&key);
        assert_eq!(s.basis == Basis::Manual, manual, "{key}: {s:?}");
        if manual {
            // `page` is the page of the first document that the text names.
            let first = format!("UM10587 0626A p. {}", s.page.expect("page"));
            let at = |t: &str| s.source.find(t).unwrap_or(usize::MAX);
            assert!(at(&first) < at("UM10864"), "{key}: {s:?}");
        }
    }
    let file = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../machines/tormach-770mx.toml"),
    )
    .expect("machine file");
    for gone in [
        "WARNING",
        "probably twice",
        "Not\n# confirmed",
        "to confirm",
    ] {
        assert!(
            !file.contains(gone),
            "`{gone}` is still in the machine file"
        );
    }
    // The rapid rates stay calibration values (no manual gives them); the file's own
    // source now names the manuals.
    assert!(m.source.contains("UM10587") && m.source.contains("UM10864"));
}

#[test]
fn a_program_wider_than_the_real_y_travel_is_now_caught() {
    // 8 in of Y: inside the old 15 in, outside the manual 7.5 in.
    assert!(ids("G0 X0 Y0 Z1\nG0 Y8").contains(&"NS-TRAVEL".to_string()));
    assert!(!ids("G0 X0 Y0 Z1\nG0 Y7").contains(&"NS-TRAVEL".to_string()));
}

#[test]
fn a_spindle_speed_below_the_minimum_is_a_finding() {
    // The MF column: minimum 175 rpm, the low belt range (UM10587 0626A p. 32).
    assert!(ids("S150 M3\nG0 X0 Y0 Z1").contains(&"NS-RPM-MIN".to_string()));
    assert!(!ids("S175 M3\nG0 X0 Y0 Z1").contains(&"NS-RPM-MIN".to_string()));
}

#[test]
fn a_plunge_above_the_z_limit_is_a_finding_and_the_same_feed_in_x_is_not() {
    let z = texts("G0 X0 Y0 Z1\nG1 Z-0.1 F280", "NS-FEED-MAX");
    assert_eq!(z.len(), 1, "{z:?}");
    assert!(z[0].contains("Z feed"), "{z:?}");
    assert!(texts("G0 X0 Y0 Z1\nG1 Z-0.1 F250", "NS-FEED-MAX").is_empty());
    assert!(texts("G0 X0 Y0 Z1\nG1 X2 F280", "NS-FEED-MAX").is_empty());
}

#[test]
fn a_ramp_is_judged_by_the_z_part_of_its_feed() {
    // F300 at 45 degrees: Z moves at 212 in/min, under 250.
    assert!(texts("G0 X0 Y0 Z1\nG1 X1 Z0 F300", "NS-FEED-MAX").is_empty());
    // F300 steeply down (dz 3, dx 1): Z at 285 in/min, over 250.
    let steep = texts("G0 X0 Y0 Z1\nG1 X1 Z-2 F300", "NS-FEED-MAX");
    assert!(steep.iter().any(|t| t.contains("Z feed")), "{steep:?}");
}

#[test]
fn a_helix_entry_at_the_path_maximum_has_no_z_finding() {
    // One turn of radius 0.2 down 0.05 at F300: Z at about 12 in/min.
    let r = texts(
        "G0 X0.2 Y0 Z0.1\nG1 Z0 F200\nG3 X0.2 Y0 Z-0.05 I-0.2 J0 F300",
        "NS-FEED-MAX",
    );
    assert!(r.is_empty(), "{r:?}");
}

#[test]
fn the_axis_limit_follows_the_program_units() {
    // 7000 mm/min down is 275.6 in/min: over the 250 in/min Z limit.
    let z = texts("G21\nG0 X0 Y0 Z25\nG1 Z-2 F7000", "NS-FEED-MAX");
    assert!(z.iter().any(|t| t.contains("Z feed")), "{z:?}");
    // 6000 mm/min is 236.2 in/min: under it.
    assert!(texts("G21\nG0 X0 Y0 Z25\nG1 Z-2 F6000", "NS-FEED-MAX").is_empty());
}

#[test]
fn a_limit_finding_has_the_source_and_page_of_its_own_value() {
    let (_, m) = rules_and_machine();
    for (body, rule, axis, key, page) in [
        (
            "G1 Z-0.1 F280",
            "NS-FEED-MAX",
            "the Z feed",
            "feed.z",
            Some(33),
        ),
        (
            "G1 X1 F310",
            "NS-FEED-MAX",
            "feed F310",
            "feed.max_per_min",
            Some(33),
        ),
        ("G0 Y8", "NS-TRAVEL", "more Y travel", "travel.y", Some(33)),
        ("S150 M3", "NS-RPM-MIN", "S150", "spindle.min_rpm", Some(32)),
        (
            "S10001 M3",
            "NS-RPM-MAX",
            "S10001",
            "spindle.max_rpm",
            Some(33),
        ),
        // Not an operator-manual value: the finding names no page of one.
        ("T11 M6", "NS-TOOL-POCKET", "T11", "changer.pockets", None),
    ] {
        let r = run(&format!("G0 X0 Y0 Z1\n{body}"));
        let i = r
            .issues
            .iter()
            .find(|i| i.rule_id == rule && i.what.contains(axis))
            .unwrap_or_else(|| panic!("{body}: {:?}", r.issues));
        let f = i.to_finding("a.nc");
        f.validate().expect("the shared form");
        assert_eq!(f.why.source.page, page, "{key}");
        let text = &m.sources.get(key).expect(key).source;
        assert_eq!(f.why.source.document.as_ref(), Some(text), "{key}");
        // As text the page stands before the source, which can name a second manual.
        let line = match page {
            Some(p) => format!("manual p.{p}: {text}"),
            None => text.clone(),
        };
        assert_eq!(i.source_line("a.nc"), line);
    }
    // An own rule takes no machine value's source.
    let own = run("T0 M6\nG0 X0 Y0 Z1\nG1 X1");
    let own = own.issues.iter().find(|i| i.rule_id == "NS-TOOL-NONE");
    let line = own.expect("no tool").source_line("a.nc");
    assert!(line.starts_with("nc-sim own rule"), "{line}");
}

#[test]
fn a_limit_with_no_entry_names_the_file_source_and_no_page() {
    let (rules, mut m) = rules_and_machine();
    m.sources.clear();
    let text = format!("{}G0 X0 Y0 Z1\nG1 Z-0.1 F280\nM30\n", common::HEAD);
    let r = nc_sim::simulate(&text, &rules, &m);
    let i = r.issues.iter().find(|i| i.rule_id == "NS-FEED-MAX");
    let source = i.expect("the Z feed").to_finding("a.nc").why.source;
    assert_eq!((source.document, source.page), (Some(m.source), None));
}

const BASE: &str = "name = \"t\"\ncontrol = \"tormach-pathpilot\"\nkind = \"mill\"\nunits = \"inch\"\n\
source = \"test\"\n[travel]\nx = 1.0\ny = 1.0\nz = 1.0\n[spindle]\nmin_rpm = 1.0\nmax_rpm = 2.0\n\
[changer]\npockets = 1\n[cycles]\npeck_clearance = 0.01\n";

fn machine(feed: &str, sources: &str) -> Result<Machine, String> {
    Machine::from_toml(&format!("{BASE}[feed]\n{feed}\n[sources]\n{sources}\n"))
}

#[test]
fn a_machine_file_without_axis_limits_or_sources_still_reads() {
    let m = machine("max_per_min = 10.0", "").expect("old format");
    assert_eq!([m.feed.x, m.feed.y, m.feed.z], [None, None, None]);
    assert!(m.sources.is_empty());
}

#[test]
fn the_machine_file_serial_prefix_is_optional_and_only_mf_or_ml() {
    let read = |line: &str| Machine::from_toml(&format!("{line}{BASE}[feed]\nmax_per_min = 1.0\n"));
    assert_eq!(read("").expect("no prefix").serial_prefix, None);
    for p in ["MF", "ML"] {
        let m = read(&format!("serial_prefix = \"{p}\"\n")).expect(p);
        assert_eq!(m.serial_prefix.as_deref(), Some(p));
    }
    for bad in ["MX", "mf", ""] {
        let err = read(&format!("serial_prefix = \"{bad}\"\n")).expect_err("refused");
        assert!(err.contains("is not MF or ML"), "{bad:?}: {err}");
    }
}

#[test]
fn the_reader_refuses_bad_axis_limits_and_bad_sources() {
    let err = |feed: &str, sources: &str| machine(feed, sources).expect_err("refused");
    assert!(err("max_per_min = 10.0\nz = 0.0", "").contains("feed.z"));
    assert!(err("max_per_min = -1.0", "").contains("feed.max_per_min"));
    assert!(err("max_per_min = 10.0", "\"travel.w\" = \"p. 1\"").contains("not a machine value"));
    assert!(err("max_per_min = 10.0", "\"travel.x\" = \" \"").contains("empty"));
    assert!(
        err("max_per_min = 10.0", "\"feed.y\" = \"p. 1\"").contains("no such value"),
        "a source for an axis limit that the file does not give"
    );
    assert!(machine("max_per_min = 10.0\ny = 5.0", "\"feed.y\" = \"p. 1\"").is_ok());
}

#[test]
fn a_source_is_a_manual_fact_only_with_its_page() {
    let read = |entry: &str| {
        machine(
            "max_per_min = 10.0",
            &format!("\"feed.max_per_min\" = {entry}"),
        )
    };
    let of = |entry: &str| {
        let p = read(entry).expect(entry).sourced("feed.max_per_min", 10.0);
        (p.basis, p.page, p.source)
    };
    let manual = of("{ basis = \"manual\", page = 7, source = \"a manual\" }");
    assert_eq!(manual, (Basis::Manual, Some(7), "a manual".to_string()));
    // A text alone is never a manual fact, whatever it says; nor is a value with no entry.
    let text = of("\"manual: p. 7\"");
    assert_eq!(text, (Basis::Calibration, None, "manual: p. 7".to_string()));
    let none = machine("max_per_min = 10.0", "").expect("no entry");
    let none = none.sourced("feed.max_per_min", 10.0);
    assert_eq!(
        (none.basis, none.source.as_str()),
        (Basis::Calibration, "test")
    );

    let err = |entry: &str| read(entry).expect_err(entry);
    assert!(err("{ basis = \"manual\", source = \"a manual\" }").contains("needs its `page`"));
    // Printed pages start at 1.
    assert!(
        err("{ basis = \"manual\", page = 0, source = \"a manual\" }").contains("needs its `page`")
    );
    assert!(err("{ basis = \"manual\", page = 7, source = \" \" }").contains("empty"));
    for bad in [
        "{ basis = \"guess\", source = \"x\" }",
        "{ source = \"x\" }",
        "{ basis = \"calibration\", source = \"x\", pages = 7 }",
        "7",
    ] {
        assert!(err(bad).contains("a source is a text, or"), "{}", err(bad));
    }
}
