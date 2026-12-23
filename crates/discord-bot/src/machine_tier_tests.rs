//! Tests of the tiers in `/support`: a tier counts only for the machine that the report names
//! (owner decision 2026-12-07, `docs/decisions/88-support-page.md`), and each tier names its
//! materials. The last test runs the support page's own code (`support/page_status.py`) on the
//! same rows and demands the same tiers, so the bot and the page cannot drift apart.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::json;

use crate::App;
use crate::cmd_support::Row;
use crate::tests::{app_with, command, content, options, send};

const POST: &str = "Tormach PathPilot";

fn row(machine: &str, feature: &str, tier: &str, materials: &[&str], older: bool) -> Row {
    Row {
        post: POST.into(),
        machine: machine.into(),
        feature: feature.into(),
        tier: tier.into(),
        materials: materials.iter().map(|m| m.to_string()).collect(),
        older,
    }
}

/// An app whose only report rows are `rows`; the machines and posts stay the real ones.
fn app_of(rows: Vec<Row>) -> App {
    let (mut app, _) = app_with(b"");
    app.support.rows = rows;
    app
}

fn ask(app: &App, option: &str, value: &str) -> String {
    let o = options(&[(option, json!(value))]);
    content(&send(app, &command("support", o), 0))
}

#[test]
fn a_tier_counts_only_for_the_machine_the_report_names() {
    let app = app_of(vec![
        row(
            "Tormach 770MX",
            "3-axis-contour",
            "Silver",
            &["aluminium: 6061"],
            false,
        ),
        // A report about the control only counts for no machine.
        row("", "tap", "Gold", &["steel: 4140"], false),
    ]);
    let own = ask(&app, "model", "Tormach 770MX");
    assert!(
        own.contains(
            "- 3-axis: 3-axis-contour Silver in aluminium: 6061 (post Tormach PathPilot: 1 current report(s) on this machine)\n"
        ),
        "{own}"
    );
    assert!(own.contains("- rigid tapping: tap Pending (post"), "{own}");
    assert!(
        own.contains("1 other report(s) on this post do not name this machine"),
        "{own}"
    );
    // Machines of the same post, one with a name that starts with the reported name.
    for sibling in ["Tormach PCNC 440", "Tormach 770MX (ML)"] {
        let t = ask(&app, "model", sibling);
        assert!(
            t.contains("- 3-axis: 3-axis-contour Pending (post Tormach PathPilot: 0 current report(s) on this machine)\n"),
            "{t}"
        );
        assert!(!t.contains("Silver") && !t.contains("Gold"), "{t}");
        assert!(
            t.contains("2 other report(s) on this post do not name this machine, so they give it no tier: `/support post:Tormach PathPilot`."),
            "{t}"
        );
    }
    // The post view still counts every report of the post.
    let t = ask(&app, "post", POST);
    assert!(t.contains("- tap: Gold (1 current report(s))"), "{t}");
    // With a feature, only the other reports on that feature count.
    let of = |feature: &str| {
        let o = options(&[
            ("model", json!("Tormach PCNC 440")),
            ("feature", json!(feature)),
        ]);
        content(&send(&app, &command("support", o), 0))
    };
    let t = of("tap");
    assert!(
        t.contains("1 other report(s) about tap on this post"),
        "{t}"
    );
    let t = of("drill");
    assert!(!t.contains("other report(s)"), "{t}");
}

#[test]
fn a_report_with_the_vendor_in_front_names_the_same_machine() {
    let (app, _) = app_with(b"");
    let names = |vendor: &str, model: &str| {
        let m = app.machines.find(Some(vendor), model).expect("listed");
        m.report_names()
    };
    assert_eq!(
        names("DN Solutions", "Doosan DNM 5700"),
        ["Doosan DNM 5700", "DN Solutions Doosan DNM 5700"]
    );
    assert_eq!(
        names("Tormach", "Tormach 770MX"),
        ["Tormach 770MX", "Tormach 770MX"]
    );
    // A machine file that is for no maker: the model stands alone.
    let mut m = app.machines.list[0].clone();
    (m.vendor, m.model) = ("Generic".into(), "3-axis mill".into());
    assert_eq!(m.report_names(), ["3-axis mill", "3-axis mill"]);
}

#[test]
fn the_tiers_name_their_materials_best_first_and_worse_within_one() {
    let m = "Tormach 770MX";
    let f = "3-axis-contour";
    let app = app_of(vec![
        row(m, f, "Gold", &["aluminium: 6061"], false),
        row(m, f, "Silver", &["aluminium: 6061", "other: Delrin"], false),
        row(m, f, "Bronze", &["steel: 4140"], false),
        row(m, f, "Borked", &["steel: 1018"], true), // older post file: sets nothing
        row(m, f, "Pending", &["steel: 1018"], false),
    ]);
    let mats = "Silver in aluminium: 6061, other: Delrin; Bronze in steel: 4140";
    let t = ask(&app, "post", POST);
    assert!(
        t.contains(&format!(
            "- 3-axis-contour: Bronze (4 current report(s)); by material: {mats}\n"
        )),
        "{t}"
    );
    let t = ask(&app, "model", m);
    assert!(t.contains(&format!("- 3-axis: {f} {mats} (post ")), "{t}");
    assert!(!t.contains("other report(s)"), "{t}");
}

const PAGE_SCRIPT: &str = r#"
import json, re, sys
sys.path.insert(0, sys.argv[1] + "/support")
import page_status as ps, statuslib as st
data = sys.argv[1] + "/data/support/"
_, machines = st.load_machines(data + "machines.toml")
_, caps = st.load_capabilities(data + "capabilities.toml")
rows = json.load(sys.stdin)
out = {}
for m in machines:
    html = ps.machine_row(m, caps, rows, {}, [], [])
    tiers = re.search(r'data-tiers="([^"]*)"', html).group(1)
    out[m["vendor"] + " | " + m["model"]] = sorted(tiers.split("|"))
print(json.dumps(out))
"#;

#[test]
#[cfg_attr(windows, ignore = "needs python3: the bot runs on Linux only")]
fn every_machine_has_the_tiers_of_the_support_page() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (mut app, _) = app_with(b"");
    // The committed reports, and made-up ones: siblings, the vendor in front, two materials.
    app.support.rows.extend([
        row(
            "Tormach PCNC 440",
            "3-axis-contour",
            "Gold",
            &["steel: 4140"],
            false,
        ),
        row(
            "Tormach 1100MX",
            "tap",
            "Borked",
            &["steel: 4140", "aluminium: 6061"],
            false,
        ),
        row(
            "Tormach 1100MX",
            "tap",
            "Platinum",
            &["aluminium: 6061"],
            false,
        ),
        row("Tormach 1500MX", "tap", "Gold", &["steel: 1018"], true),
        row("", "tap", "Native", &["steel: 1018"], false),
        Row {
            post: "Doosan DNM".into(),
            ..row(
                "DN Solutions Doosan DNM 5700",
                "tap",
                "Bronze",
                &["steel: 4140"],
                false,
            )
        },
    ]);
    let input: Vec<serde_json::Value> = app
        .support
        .rows
        .iter()
        .map(|r| {
            json!({ "post": r.post, "machine": r.machine, "feature": r.feature, "tier": r.tier,
                    "materials": r.materials, "older_post": r.older })
        })
        .collect();
    let Ok(mut child) = Command::new("python3")
        .args(["-I", "-B", "-c", PAGE_SCRIPT])
        .arg(&root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
    else {
        assert!(
            std::env::var_os("CI").is_none(),
            "python3 is missing in CI: the machine tier drift test cannot run"
        );
        eprintln!("python3 not found: machine tier drift test skipped");
        return;
    };
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(serde_json::to_string(&input).expect("json").as_bytes())
        .expect("write");
    let out = child.wait_with_output().expect("python");
    assert!(out.status.success(), "python failed");
    let page: BTreeMap<String, Vec<String>> =
        serde_json::from_slice(&out.stdout).expect("python output");
    assert_eq!(page.len(), app.machines.list.len());
    let mut above = 0;
    // One call a minute apart, so the per-user rate limit never answers instead.
    for (i, m) in (0u64..).zip(&app.machines.list) {
        let own = app.support.on_machine(&m.report_names());
        let mut tiers: Vec<String> = Vec::new();
        for c in &m.capabilities {
            let feature = app.machines.features.iter().find(|(n, _)| n == c);
            if let Some((_, Some(f))) = feature {
                tiers.extend(
                    own.tiers_by_material(&m.post, f)
                        .values()
                        .map(|t| t.to_string()),
                );
            }
        }
        tiers.sort();
        tiers.dedup();
        if tiers.is_empty() {
            tiers.push("Pending".into());
        } else {
            above += 1;
        }
        let name = format!("{} | {}", m.vendor, m.model);
        assert_eq!(tiers, page[&name], "{name}");
        // What the person reads: no tier in the answer that the page does not give.
        let t = ask_at(&app, &m.vendor, &m.model, i * 61);
        for tier in ["Borked", "Bronze", "Silver", "Gold", "Platinum", "Native"] {
            let shown = t.contains(&format!(" {tier} in "));
            assert_eq!(shown, tiers.iter().any(|x| x == tier), "{name} {tier}: {t}");
        }
    }
    // At least the three made-up ones; the committed reports add more as people report.
    assert!(
        above >= 3,
        "the machines with a report of their own: {above}"
    );
}

fn ask_at(app: &App, vendor: &str, model: &str, now: u64) -> String {
    let o = options(&[("vendor", json!(vendor)), ("model", json!(model))]);
    content(&send(app, &command("support", o), now))
}
