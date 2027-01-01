//! The value tables (processes, materials, machines) give a source and page for every value,
//! link to each other and to the rules, and the pour check refuses a metal that would be poured
//! into a silicone at or above its rating (CamCraftLabs#231, CamCraftLabs#226 sub-issue 1).

use mold::data::{
    Row, Table, check_table, machines, materials, parse_table, pour_check, processes,
};
use mold::rules::{Rules, rules};

const RESEARCH: &str = include_str!("../../../docs/decisions/226-mold-research.md");

fn all() -> (Rules, Table, Table, Table) {
    (
        rules().expect("rules.json parses"),
        processes().expect("processes.json parses"),
        materials().expect("materials.json parses"),
        machines().expect("machines.json parses"),
    )
}

fn row(json: &str) -> Row {
    serde_json::from_str(json).expect("test row parses")
}

fn table_with(value: &str) -> Table {
    parse_table(
        "test",
        &format!(
            r#"{{"version": 1, "note": "t", "rows": {{"x": {{"name": "X", "kind": "metal",
            "values": {{"v": {value}}}}}}}}}"#
        ),
    )
    .expect("test table parses")
}

/// The number of table rows in a section of the research file (lines that start with `| ` after
/// the header and its rule line).
fn research_rows(start: &str, end: &str) -> usize {
    let section = RESEARCH
        .split(start)
        .nth(1)
        .and_then(|s| s.split(end).next())
        .expect("research section");
    section
        .lines()
        .filter(|l| l.starts_with("| "))
        .count()
        .saturating_sub(1)
}

#[test]
fn the_shipped_tables_have_no_source_problem() {
    let (r, p, m, x) = all();
    let mut problems = check_table("processes.json", &p, &r);
    problems.extend(check_table("materials.json", &m, &r));
    problems.extend(check_table("machines.json", &x, &r));
    // The crucibles of the melt check (CamCraftLabs#235).
    let c = mold::data::crucibles().expect("crucibles.json parses");
    assert!(c.rows.values().all(|row| row.kind == "crucible"));
    problems.extend(check_table("crucibles.json", &c, &r));
    assert_eq!(problems, Vec::<String>::new());
}

#[test]
fn every_glass_filled_plastic_names_both_shrinkage_directions() {
    // CamCraftLabs#645: the along-flow share (a ratio of the across-flow shrinkage) and the
    // across-flow note, each from a checked source.
    let (_r, _p, m, _x) = all();
    let mut filled = 0;
    for (id, row) in m.rows.iter().filter(|(_, r)| r.glass_filled) {
        filled += 1;
        let mat = mold::material::from_row(id, row).expect("row");
        let share = mat.shrink_flow.and_then(|c| c.text).expect("share");
        // Both shares of the source, the lower one only for some cases, and no limit.
        assert!(
            share.contains("0.2") && share.contains("in some cases") && share.contains("0.06"),
            "{id}: {share}"
        );
        assert!(row.values["shrink_flow"].max.is_none(), "{id}: a limit");
        assert!(
            mat.shrink_cross.and_then(|c| c.text).is_some(),
            "{id}: no shrink_cross"
        );
    }
    assert!(
        filled >= 2,
        "expected the glass-filled nylons, found {filled}"
    );
}

#[test]
fn a_value_without_a_page_or_not_checked_fails() {
    let (r, ..) = all();
    let no_page = table_with(r#"{"max": 1, "unit": "C", "src": "rees", "checked": true}"#);
    assert!(
        check_table("t", &no_page, &r)
            .iter()
            .any(|e| e.contains("no page"))
    );
    let unchecked =
        table_with(r#"{"max": 1, "unit": "C", "src": "rees", "page": "217", "checked": false}"#);
    assert!(
        check_table("t", &unchecked, &r)
            .iter()
            .any(|e| e.contains("not checked"))
    );
    let unknown =
        table_with(r#"{"max": 1, "unit": "C", "src": "nobody", "page": "1", "checked": true}"#);
    assert!(
        check_table("t", &unknown, &r)
            .iter()
            .any(|e| e.contains("unknown source"))
    );
    let no_unit = table_with(r#"{"max": 1, "src": "rees", "page": "217", "checked": true}"#);
    assert!(
        check_table("t", &no_unit, &r)
            .iter()
            .any(|e| e.contains("without a unit"))
    );
    let web = table_with(
        r#"{"max": 1, "unit": "C", "src": "w-moldmax60", "page": "x", "checked": true}"#,
    );
    assert!(
        check_table("t", &web, &r)
            .iter()
            .any(|e| e.contains("date it was read"))
    );
}

#[test]
fn an_open_value_cannot_be_checked() {
    let (r, ..) = all();
    let t = table_with(r#"{"open": "OPEN-ZAMAK-GRAVITY", "checked": true}"#);
    assert!(
        check_table("t", &t, &r)
            .iter()
            .any(|e| e.contains("cannot be checked"))
    );
    let t = table_with(r#"{"open": "OPEN-NONE", "checked": false}"#);
    assert!(
        check_table("t", &t, &r)
            .iter()
            .any(|e| e.contains("unknown open question"))
    );
}

#[test]
fn the_tables_hold_every_row_of_sections_3_to_5() {
    let (_, p, m, x) = all();
    assert_eq!(
        p.rows.len(),
        research_rows("### 3. Process table", "### 4.")
    );
    assert_eq!(
        x.rows.len(),
        research_rows("### 4. Machine table", "**Mold mounting**") + 4 + 4 // CamCraftLabs#972, #1675
    );
    let kind = |k: &str| m.rows.values().filter(|r| r.kind == k).count();
    // Section 5.1 has five plastics, and CamCraftLabs#609 adds seven engineering resins; 5.3 has
    // eight products, four epoxies, three silicones and a casting resin, plus Mold Max 60 of the
    // pewter process (section 3).
    assert_eq!(kind("plastic"), 5 + 7);
    assert_eq!(kind("epoxy"), 4);
    assert_eq!(kind("silicone"), 4 + 3 + 17 + 5 + 5 + 3); // CamCraftLabs#961: grade reference rows.
    assert_eq!(kind("resin"), 1 + 2);
    // Section 5.2: aluminium, the zinc alloys (Zamak 2, 3, 5, ZA-8, ZA-12), bronze, pewter.
    assert!(kind("metal") >= 8);
    assert_eq!(research_rows("#### 5.3", "Epoxy cure rules"), 8);
}

#[test]
fn rules_and_processes_name_each_other() {
    let (r, p, m, _) = all();
    for (id, rule) in &r.rules {
        assert!(!rule.processes.is_empty(), "{id} names no process");
        for proc_id in &rule.processes {
            let process = p.rows.get(proc_id);
            assert!(process.is_some(), "{id}: unknown process {proc_id}");
            assert!(
                process.is_some_and(|pr| pr.rules.contains(id)),
                "{proc_id} does not list {id}"
            );
        }
    }
    for (proc_id, process) in &p.rows {
        for rule_id in &process.rules {
            assert!(
                r.rules[rule_id].processes.contains(proc_id),
                "{rule_id} does not list {proc_id}"
            );
        }
        for mat in process
            .materials
            .iter()
            .chain(&process.refused)
            .chain(&process.mold_materials)
        {
            assert!(
                m.rows.contains_key(mat),
                "{proc_id}: unknown material {mat}"
            );
        }
        for mat in &process.mold_materials {
            let k = m.rows[mat].kind.as_str();
            assert!(
                ["epoxy", "silicone"].contains(&k),
                "{proc_id}: {mat} is not a mold material"
            );
        }
    }
}

#[test]
fn the_default_machine_waits_for_the_owner() {
    let (r, _, _, x) = all();
    assert_eq!(x.default, None);
    let q = x
        .default_open
        .as_deref()
        .expect("open question for the default");
    assert_eq!(r.open_questions[q].needs, "owner");
}

#[test]
fn the_shipped_pewter_process_passes_its_metals_and_refuses_the_rest() {
    let (_, p, m, _) = all();
    let mut silicone_processes = 0;
    for (id, process) in &p.rows {
        let molds: Vec<&Row> = process
            .mold_materials
            .iter()
            .map(|k| &m.rows[k])
            .filter(|r| r.kind == "silicone")
            .collect();
        if molds.is_empty() || !process.materials.iter().any(|k| m.rows[k].kind == "metal") {
            continue;
        }
        silicone_processes += 1;
        for mold in &molds {
            for metal in &process.materials {
                assert!(
                    pour_check(&m.rows[metal], mold).is_ok(),
                    "{id}: {metal} refused"
                );
            }
            for metal in &process.refused {
                assert!(
                    pour_check(&m.rows[metal], mold).is_err(),
                    "{id}: {metal} passed"
                );
            }
        }
    }
    assert_eq!(silicone_processes, 1);
    let zamak = pour_check(&m.rows["zamak-3"], &m.rows["mold-max-60"]);
    assert!(zamak.is_err_and(|e| e.contains("no pour temperature")));
    let pewter = pour_check(&m.rows["pewter"], &m.rows["mold-max-60"]);
    assert!(pewter.is_err());
    let low = pour_check(&m.rows["pewter-low-melt"], &m.rows["mold-max-60"]).expect("passes");
    // 560 F is 293.3 C; the tutorial pours at about 290 C.
    assert!((low - 3.33).abs() < 0.01, "{low}");
}

const SILICONE: &str = r#"{"name": "S", "kind": "silicone", "values": {
    "service": {"max": 560, "unit": "F", "src": "w-moldmax60", "page": "read 2026-12-10", "checked": true}}}"#;

fn metal(values: &str) -> Row {
    row(&format!(
        r#"{{"name": "M", "kind": "metal", "values": {{{values}}}}}"#
    ))
}

fn temp(key: &str, min: f64, max: f64, unit: &str) -> String {
    format!(
        r#""{key}": {{"min": {min}, "max": {max}, "unit": "{unit}", "src": "x", "page": "1", "checked": true}}"#
    )
}

#[test]
fn a_pour_at_or_above_the_rating_is_refused() {
    let mold = row(SILICONE);
    let at = metal(&temp("pour", 280.0, 560.0, "F"));
    assert!(pour_check(&at, &mold).is_err_and(|e| e.contains("not below the rating")));
    let above = metal(&temp("pour", 300.0, 310.0, "C"));
    assert!(pour_check(&above, &mold).is_err());
    let below = metal(&temp("pour", 270.0, 280.0, "C"));
    assert!(pour_check(&below, &mold).is_ok());
}

#[test]
fn a_metal_with_no_pour_temperature_is_refused() {
    let mold = row(SILICONE);
    let none = metal(&temp("melting", 200.0, 250.0, "C"));
    assert!(pour_check(&none, &mold).is_err_and(|e| e.contains("no pour temperature")));
    let open = metal(r#""pour": {"open": "OPEN-PEWTER-MARGIN", "checked": false}"#);
    assert!(pour_check(&open, &mold).is_err_and(|e| e.contains("no pour temperature")));
}

#[test]
fn a_metal_still_melting_at_the_rating_is_refused() {
    let mold = row(SILICONE);
    let m = metal(&format!(
        "{}, {}",
        temp("pour", 280.0, 285.0, "C"),
        temp("melting", 458.0, 560.0, "F")
    ));
    assert!(pour_check(&m, &mold).is_err_and(|e| e.contains("melts up to")));
}

#[test]
fn a_mold_with_no_rating_refuses_every_metal() {
    let mold = row(r#"{"name": "S", "kind": "silicone", "values": {}}"#);
    let m = metal(&temp("pour", 100.0, 120.0, "C"));
    assert!(pour_check(&m, &mold).is_err_and(|e| e.contains("no rated temperature")));
}

#[test]
fn an_unchecked_pour_or_rating_is_refused() {
    let unchecked = |s: String| s.replace(r#""checked": true"#, r#""checked": false"#);
    let mold = row(SILICONE);
    let pour = metal(&unchecked(temp("pour", 270.0, 280.0, "C")));
    assert!(pour_check(&pour, &mold).is_err_and(|e| e.contains("no pour temperature")));
    let mold = row(&unchecked(SILICONE.to_string()));
    let m = metal(&temp("pour", 270.0, 280.0, "C"));
    assert!(pour_check(&m, &mold).is_err_and(|e| e.contains("no rated temperature")));
}
