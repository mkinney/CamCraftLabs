//! Tests of `/report`, the four-number support test report (CamCraftLabs#105): signed
//! request in, expected reply out. The grade itself is compared with the Python module in
//! `drift_tests.rs`; here the shape of the answer, the refusals and the autocomplete.

use serde_json::{Value, json};

use crate::cmd_report::EVIDENCE;
use crate::tests::{app_with, command, content, options, send};

/// The owner's real run (CamCraftLabs#107): width +0.007 is out of its band.
const REAL: [f64; 4] = [1.251, 0.757, 0.371, 0.099];
const NOMINAL: [f64; 4] = [1.250, 0.750, 0.375, 0.100];

fn ask(app: &crate::App, pairs: &[(&str, Value)]) -> String {
    content(&send(app, &command("report", options(pairs)), 0))
}

fn four(app: &crate::App, values: [f64; 4]) -> String {
    ask(
        app,
        &[
            ("post", json!("Tormach PathPilot")),
            ("machine", json!("Tormach 770MX")),
            ("x", json!(values[0])),
            ("y", json!(values[1])),
            ("bore", json!(values[2])),
            ("depth", json!(values[3])),
        ],
    )
}

fn sha_of_tormach(app: &crate::App) -> String {
    app.report
        .find_post("Tormach PathPilot")
        .expect("the post is shipped")
        .1
        .clone()
}

#[test]
fn the_real_run_reports_silver_and_fills_the_form() {
    let (app, _) = app_with(b"");
    let t = four(&app, REAL);
    // the grade, from the bands only
    assert!(t.contains("LABS-TP1 support test report"), "{t}");
    assert!(
        t.contains("Tormach PathPilot on Tormach 770MX, inch program"),
        "{t}"
    );
    assert!(
        t.contains("- length X 1.251 (nominal 1.250, +/-0.005): in band"),
        "{t}"
    );
    assert!(
        t.contains("- width Y 0.757 (nominal 0.750, +/-0.005): OUT of band by 0.007"),
        "{t}"
    );
    assert!(
        t.contains("- bore diameter 0.371 (nominal 0.375, +/-0.005): in band"),
        "{t}"
    );
    assert!(
        t.contains("- bore depth 0.099 (nominal 0.100, +/-0.005): in band"),
        "{t}"
    );
    assert!(t.contains("Out of band: width_y"), "{t}");
    assert!(t.contains("The bands propose Silver"), "{t}");
    // the link: every field a report can know, the two a person does not
    let want = format!(
        "{}/issues/new?template=support-report.yml&post=Tormach%20PathPilot&vendor=Tormach\
         &model=Tormach%20%7C%20Tormach%20770MX\
         &machine_type=As%20in%20CamCraft%27s%20machine%20file%20%28known%20machines%29\
         &control=Tormach%20PathPilot&feature=3-axis-contour&tier=Silver&evidence={EVIDENCE}\
         &material=aluminium%3A%206061&release={}&post_hash={}&tester=%3F",
        app.help.repo,
        &app.report.commit[..12],
        sha_of_tormach(&app)
    );
    assert!(t.contains(&want), "{t}");
    // the notes carry the four numbers and the bands
    assert!(t.contains("length%20X%201.251"), "{t}");
    assert!(t.contains("OUT%20of%20band%20by%200.007"), "{t}");
    // the human steps and the warnings
    assert!(t.contains("NC software version"), "{t}");
    assert!(t.contains("tick the box"), "{t}");
    assert!(t.contains("intake.py"), "{t}");
    assert!(t.contains("not a safety certificate"), "{t}");
    assert!(t.contains("Advice, not a guarantee"), "{t}");
    assert!(t.chars().count() <= 2000, "{}", t.chars().count());
}

fn with_note(app: &crate::App, note: &str) -> String {
    ask(
        app,
        &[
            ("post", json!("Tormach PathPilot")),
            ("machine", json!("Tormach 770MX")),
            ("x", json!(REAL[0])),
            ("y", json!(REAL[1])),
            ("bore", json!(REAL[2])),
            ("depth", json!(REAL[3])),
            ("notes", json!(note)),
        ],
    )
}

/// The link, the human steps and the warnings are all there, and nothing was cut.
fn assert_whole(t: &str) {
    assert!(t.contains("/issues/new?template=support-report.yml"), "{t}");
    assert!(t.contains("tier=Silver"), "{t}");
    assert!(t.contains("NC software version"), "{t}");
    assert!(t.contains("tick the box"), "{t}");
    assert!(t.contains("intake.py"), "{t}");
    assert!(t.contains("not a safety certificate"), "{t}");
    assert!(t.contains("Advice, not a guarantee"), "{t}");
    assert!(!t.contains("(cut:"), "{t}");
    assert!(t.chars().count() <= 2000, "{}", t.chars().count());
}

#[test]
fn a_note_of_the_longest_accepted_length_keeps_the_link_and_the_warnings() {
    let (app, _) = app_with(b"");
    // registry.rs accepts notes of up to 500 characters; ASCII and non-ASCII (each
    // character percent-encodes to 6 or 9 characters in the link)
    for note in [
        "a".repeat(500),
        "é".repeat(500),
        "€".repeat(500),
        "x ".repeat(250),
    ] {
        let t = with_note(&app, &note);
        assert_whole(&t);
        assert!(t.contains(crate::cmd_report_reply::NOTE_LEFT_OUT), "{t}");
        assert!(!t.contains("Reporter%27s%20notes"), "{t}");
    }
}

/// The answer for `post` on `machine` with four out-of-band mm numbers with 4 decimals and
/// tester `?`, checked to fit with the link and the warnings.
fn long_answer(app: &crate::App, post: &str, machine: &str, note: &str) -> String {
    let opts = options(&[
        ("post", json!(post)),
        ("machine", json!(machine)),
        ("x", json!(33.1234)),
        ("y", json!(21.1234)),
        ("bore", json!(11.1234)),
        ("depth", json!(4.1234)),
        ("units", json!("mm")),
        ("notes", json!(note)),
    ]);
    let t = crate::cmd_report_reply::run(&app.report, &app.help.repo, "?", &opts).text;
    for kept in ["support-report.yml", "safety certificate", "Advice, not a"] {
        assert!(t.contains(kept), "{post} / {machine}: {kept} lost: {t}");
    }
    assert!(t.chars().count() <= 2000, "{post} / {machine}: {t}");
    t
}

#[test]
fn every_machine_and_post_keeps_the_link_and_the_warnings_without_a_note() {
    // Long names and no note made the longest answers; they must still fit.
    let (app, _) = app_with(b"");
    let r = &app.report;
    let mut rows_left_out = 0;
    for m in &r.machines {
        for (post, _) in &r.posts {
            let t = long_answer(&app, post, &m.model, "");
            if t.contains(crate::cmd_report_reply::ROWS_LEFT_OUT) {
                rows_left_out += 1;
                assert!(!t.contains("(nominal "), "{t}");
                assert!(t.contains("length%20X%2033.1234"), "link keeps rows: {t}");
            }
        }
    }
    // the fallback is reached by the longest names, and only by them
    assert!(rows_left_out > 0);
    assert!(rows_left_out < r.machines.len() * r.posts.len());
    // the real run keeps its rows
    assert!(!four(&app, REAL).contains(crate::cmd_report_reply::ROWS_LEFT_OUT));
}

#[test]
fn every_machine_and_post_keeps_the_link_and_the_warnings_with_a_long_note() {
    // The longest note the form accepts (500 characters, each one percent-encoded to nine)
    // with the long names: the note and the rows leave the answer, and the one line that
    // says so must not push the ADVICE line out again.
    let (app, _) = app_with(b"");
    let note = "\u{20ac}".repeat(500);
    let mut both_left_out = 0;
    for m in &app.report.machines {
        for (post, _) in &app.report.posts {
            let t = long_answer(&app, post, &m.model, &note);
            assert!(!t.contains("%E2%82%AC"), "the note is not in the link: {t}");
            if t.contains(crate::cmd_report_reply::ROWS_AND_NOTE_LEFT_OUT) {
                both_left_out += 1;
                assert!(!t.contains(crate::cmd_report_reply::ROWS_LEFT_OUT), "{t}");
                assert!(!t.contains(crate::cmd_report_reply::NOTE_LEFT_OUT), "{t}");
                assert!(!t.contains("(nominal "), "{t}");
            } else {
                assert!(t.contains(crate::cmd_report_reply::NOTE_LEFT_OUT), "{t}");
            }
        }
    }
    assert!(both_left_out > 0);
}

#[test]
fn a_short_note_goes_into_the_link() {
    let (app, _) = app_with(b"");
    let t = with_note(&app, "two measurers");
    assert_whole(&t);
    assert!(
        t.contains("Reporter%27s%20notes%3A%20two%20measurers"),
        "{t}"
    );
    assert!(!t.contains(crate::cmd_report_reply::NOTE_LEFT_OUT), "{t}");
}

#[test]
fn nominal_numbers_propose_gold() {
    let (app, _) = app_with(b"");
    let t = four(&app, NOMINAL);
    assert!(t.contains("The bands propose Gold"), "{t}");
    assert!(!t.contains("OUT of band"), "{t}");
    assert!(t.contains("tier=Gold"), "{t}");
}

#[test]
fn mixed_units_are_refused_and_explicit_units_are_honoured() {
    let (app, _) = app_with(b"");
    let t = ask(
        &app,
        &[
            ("post", json!("Tormach PathPilot")),
            ("machine", json!("Tormach 770MX")),
            ("x", json!(1.250)),
            ("y", json!(19.050)),
            ("bore", json!(0.375)),
            ("depth", json!(0.100)),
        ],
    );
    assert!(t.contains("do not agree on a unit"), "{t}");
    assert!(!t.contains("http"), "{t}");
    let t = ask(
        &app,
        &[
            ("post", json!("Tormach PathPilot")),
            ("machine", json!("Tormach 770MX")),
            ("x", json!(31.750)),
            ("y", json!(19.050)),
            ("bore", json!(9.525)),
            ("depth", json!(2.540)),
        ],
    );
    assert!(t.contains("mm program"), "{t}");
    assert!(t.contains("The bands propose Gold"), "{t}");
    // inch numbers read as mm are all far out: the row lists the deviations
    let t = ask(
        &app,
        &[
            ("post", json!("Tormach PathPilot")),
            ("machine", json!("Tormach 770MX")),
            ("x", json!(1.250)),
            ("y", json!(0.750)),
            ("bore", json!(0.375)),
            ("depth", json!(0.100)),
            ("units", json!("mm")),
        ],
    );
    assert!(t.contains("The bands propose Silver"), "{t}");
    assert!(
        t.contains("Out of band: length_x, width_y, bore_diameter, bore_depth"),
        "{t}"
    );
}

#[test]
fn unknown_values_and_missing_options_are_refused_without_a_link() {
    let (app, _) = app_with(b"");
    let t = ask(&app, &[]);
    assert!(t.contains("Pick the post and the machine"), "{t}");
    let t = ask(
        &app,
        &[
            ("post", json!("Nope post")),
            ("machine", json!("Tormach 770MX")),
        ],
    );
    assert!(t.contains("No post named"), "{t}");
    assert!(!t.contains("http"), "{t}");
    let t = ask(
        &app,
        &[
            ("post", json!("Tormach PathPilot")),
            ("machine", json!("Nope 9000")),
        ],
    );
    assert!(t.contains("not a machine on the list"), "{t}");
    assert!(!t.contains("http"), "{t}");
    let t = ask(
        &app,
        &[
            ("post", json!("Tormach PathPilot")),
            ("machine", json!("Tormach 770MX")),
            ("x", json!(1.250)),
        ],
    );
    assert!(t.contains("four measured numbers"), "{t}");
    assert!(!t.contains("http"), "{t}");
}

#[test]
fn the_machine_is_found_by_the_form_spelling_and_is_ephemeral_unless_asked() {
    let (app, _) = app_with(b"");
    let t = ask(
        &app,
        &[
            ("post", json!("tormach pathpilot")),
            ("machine", json!("Tormach | Tormach 770MX")),
            ("x", json!(1.250)),
            ("y", json!(0.750)),
            ("bore", json!(0.375)),
            ("depth", json!(0.100)),
        ],
    );
    assert!(t.contains("tier=Gold"), "{t}");
    let body = json!({ "type": 2, "guild_id": "g1",
                       "member": { "user": { "id": "u1", "username": "machinist_1",
                                             "global_name": "Jane D" } },
                       "data": { "name": "report", "options": options(&[
                           ("post", json!("Tormach PathPilot")), ("machine", json!("Tormach 770MX")),
                           ("x", json!(1.250)), ("y", json!(0.750)), ("bore", json!(0.375)),
                           ("depth", json!(0.100)), ("post_to_channel", json!(true))]) } });
    let r = send(&app, &body, 0);
    assert_eq!(r.status, 200);
    let v: Value = serde_json::from_str(&r.body).expect("json");
    assert!(v.get("data").and_then(|d| d.get("flags")).is_none(), "{v}");
    assert!(r.body.contains("tester=machinist_1"), "{:?}", r.body);
}

#[test]
fn the_autocomplete_offers_posts_and_machines() {
    let (app, _) = app_with(b"");
    let body = json!({ "type": 4, "data": { "name": "report",
        "options": [{ "name": "post", "value": "tormach", "focused": true, "type": 3 }] } });
    assert!(send(&app, &body, 0).body.contains("Tormach PathPilot"));
    let body = json!({ "type": 4, "data": { "name": "report",
        "options": [{ "name": "machine", "value": "770", "focused": true, "type": 3 }] } });
    assert!(send(&app, &body, 0).body.contains("Tormach 770MX"));
}

/// The text of the form field `id`: from its `id:` line to the next field.
fn field(form: &str, id: &str) -> String {
    let start = form
        .find(&format!("\n    id: {id}\n"))
        .unwrap_or_else(|| panic!("no field {id}"));
    let rest = &form[start + 1..];
    let end = rest.find("\n  - type:").unwrap_or(rest.len());
    rest[..end].to_string()
}

#[test]
fn every_prefilled_value_is_an_option_of_the_form() {
    let (app, _) = app_with(b"");
    let form = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../.github/ISSUE_TEMPLATE/support-report.yml"),
    )
    .expect("read form");
    let (post, machine) = (field(&form, "post"), field(&form, "model"));
    let machine_type = field(&form, "machine_type");
    let control = field(&form, "control");
    let (feature, tier) = (field(&form, "feature"), field(&form, "tier"));
    let (evidence, material) = (field(&form, "evidence"), field(&form, "material"));
    let g = app.report.grade(&REAL, "inch");
    let m = app
        .report
        .find_machine("Tormach 770MX")
        .expect("on the list");
    let (name, sha) = app.report.find_post("Tormach PathPilot").expect("shipped");
    let notes = app.report.notes_text(name, &m.model, &g, "");
    for (key, value) in app.report.link_params(m, name, sha, &g, "x", &notes) {
        let block = match key {
            "post" => &post,
            "model" => &machine,
            "machine_type" => &machine_type,
            "control" => &control,
            "feature" => &feature,
            "tier" => &tier,
            "evidence" => &evidence,
            "material" => &material,
            _ => continue, // vendor, release, post_hash, tester, notes are free text
        };
        assert!(
            block.contains(&format!("\"{value}\"")),
            "{key}={value} is not a form option"
        );
    }
}
