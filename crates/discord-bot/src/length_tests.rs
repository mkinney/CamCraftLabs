//! Tests of long answers: an answer that does not fit in one Discord message still ends with
//! the advice line, still says that the file was not kept, shows whole findings only, and
//! counts the ones that it left out. Also `/ncfact` with facts under two spellings.

use serde_json::{Value, json};

use crate::cmd_help::{ASK_TYPES, Ask};
use crate::cmd_support::{FEATURES, Row};
use crate::reply::{ADVICE, MAX_CHARS, Reply, list};
use crate::tests::{app_with, command, content, options, send};

const CDN: &str = "https://cdn.discordapp.com/attachments/1/2/p.nc";

fn nclint(control: &str) -> Value {
    let o = options(&[("file", json!("a1")), ("control", json!(control))]);
    let mut c = command("nclint", o);
    c["data"]["resolved"] =
        json!({ "attachments": { "a1": { "url": CDN, "size": 400, "filename": "p.nc" } } });
    c
}

/// The number between `before` and `after` in `t`.
fn number(t: &str, before: &str, after: &str) -> usize {
    let rest = &t[t.find(before).expect(before) + before.len()..];
    rest[..rest.find(after).expect(after)]
        .parse()
        .expect("a number")
}

#[test]
fn a_long_nclint_answer_keeps_the_advice_and_counts_what_it_left_out() {
    // Eight whole values without a decimal point: more findings than one message holds.
    let mut program = "%\nO0001\nG90 G54\n".to_string();
    for i in 1..=8 {
        program.push_str(&format!("G01 X{i} Y5. F100.\n"));
    }
    program.push_str("M30\n%\n");
    let (app, _) = app_with(program.as_bytes());
    let t = content(&send(&app, &nclint("haas-ngc-mill"), 0));
    assert!(t.chars().count() <= MAX_CHARS, "{}", t.chars().count());
    assert!(
        t.ends_with(&format!(
            "The file was checked in memory and was not kept.\n{ADVICE}"
        )),
        "{t}"
    );
    let total = number(&t, "**: ", " finding(s)");
    let shown = t.matches("\n  - where: ").count();
    assert!(shown >= 1 && total >= 8, "{t}");
    assert_eq!(number(&t, "... and ", " more.") + shown, total, "{t}");
    // Whole findings only: each one that is shown has its source.
    assert_eq!(t.matches("\n  - source: ").count(), shown, "{t}");
}

#[test]
fn a_list_shows_whole_items_while_they_fit() {
    let items: Vec<String> = (0..5)
        .map(|i| format!("- item {i}\n  - {}\n", "x".repeat(600)))
        .collect();
    let t = list("Head.\n", &items, 9, "End.");
    assert!(t.chars().count() <= MAX_CHARS);
    assert!(t.contains("- item 2\n") && !t.contains("- item 3\n"), "{t}");
    assert!(t.ends_with("... and 6 more.\nEnd."), "{t}");
    // All of them fit: nothing is counted.
    assert_eq!(
        list("H\n", &items[..1], 1, "E"),
        format!("H\n{}E", items[0])
    );
    // One item that is longer than a message is cut, and the end stays.
    let one = [format!("- big\n  - {}\n", "y".repeat(3000))];
    let t = list("Head.\n", &one, 2, "End.");
    assert!(t.chars().count() <= MAX_CHARS);
    assert!(t.starts_with("Head.\n- big\n... (cut"), "{t}");
    assert!(t.ends_with("... and 1 more.\nEnd."), "{t}");
}

#[test]
fn a_cut_answer_keeps_its_closing_lines() {
    let body: String = (0..300).map(|i| format!("line number {i}\n")).collect();
    let r = Reply::new(body).ending("Keep this.\nAnd this.");
    for v in [
        r.to_json()["data"]["content"].clone(),
        r.to_followup()["content"].clone(),
    ] {
        let t = v.as_str().expect("text");
        assert!(t.chars().count() <= MAX_CHARS, "{}", t.chars().count());
        assert!(
            t.ends_with("(cut: the answer was too long)\nKeep this.\nAnd this."),
            "{t}"
        );
    }
    let short = Reply::new("a\n").ending("b").to_json();
    assert_eq!(short["data"]["content"], "a\nb");
}

#[test]
fn long_support_and_helpwanted_answers_keep_their_warnings() {
    // Made-up reports and asks, because no answer from the committed data is long enough to be
    // cut: each material name and each group of asks is longer than one message.
    let (mut app, _) = app_with(b"");
    let row = |post: &str, machine: &str, feature: &str| Row {
        post: post.into(),
        machine: machine.into(),
        feature: feature.into(),
        tier: "Bronze".into(),
        materials: vec!["m".repeat(MAX_CHARS)],
        older: false,
    };
    let mut rows = Vec::new();
    for f in FEATURES {
        rows.extend(app.support.posts.iter().map(|p| row(p, "", f)));
        rows.extend(app.machines.list.iter().map(|m| row(&m.post, &m.model, f)));
    }
    app.support.rows = rows;
    app.help.asks.clear();
    for p in &app.support.posts {
        for k in ASK_TYPES {
            app.help.asks.extend((0..5).map(|i| Ask {
                id: format!("made-up-{i}"),
                post: p.clone(),
                kind: k.into(),
                who: "w".repeat(600),
                time: "5 minutes".into(),
                machine: None,
                control: None,
                capability: None,
            }));
        }
    }
    let was_cut = |t: &str| t.contains("(cut: the answer was too long)\n");
    let mut now = 0;
    let mut ask = |name: &str, pairs: &[(&str, Value)]| {
        now += 61; // a minute apart: the rate limit never answers instead
        content(&send(&app, &command(name, options(pairs)), now))
    };
    let tier = format!("for one feature of one post.\n{ADVICE}");
    let mut machines_cut = 0;
    for m in &app.machines.list {
        let t = ask(
            "support",
            &[("vendor", json!(m.vendor)), ("model", json!(m.model))],
        );
        assert!(t.ends_with(&tier), "{}: {t}", m.model);
        assert!(t.chars().count() <= MAX_CHARS, "{}", m.model);
        // A machine without a post or a tested capability has a short answer.
        machines_cut += usize::from(was_cut(&t));
    }
    assert!(machines_cut > 0, "no machine answer was long");
    for p in &app.support.posts {
        let t = ask("support", &[("post", json!(p))]);
        assert!(was_cut(&t) && t.ends_with(&tier), "{p}: {t}");
        assert!(t.chars().count() <= MAX_CHARS, "{p}");
        for k in ASK_TYPES {
            let t = ask("helpwanted", &[("control", json!(p)), ("type", json!(k))]);
            assert!(
                was_cut(&t)
                    && t.contains("A first run is always an air cut")
                    && t.ends_with(ADVICE),
                "{p} {k}: {t}"
            );
            assert!(t.chars().count() <= MAX_CHARS, "{p} {k}");
        }
    }
}

#[test]
fn ncfact_counts_the_facts_of_both_spellings_of_a_code() {
    let (app, _) = app_with(b"");
    let control = "dynapath-delta";
    let n = |s: &str| app.facts.by_subject(control, s).count();
    let (short, long) = (n("G1"), n("G01"));
    assert!(short > 0 && long > 0, "the data has both: {short}, {long}");
    for (code, both) in [("G1", "G1 / G01"), ("g01", "G01 / G1")] {
        let o = options(&[("control", json!(control)), ("code", json!(code))]);
        let t = content(&send(&app, &command("ncfact", o), 0));
        assert!(
            t.contains(&format!(": {} verified fact(s)", short + long)),
            "{code}: {t}"
        );
        assert!(
            t.starts_with(&format!("**{control} {both}**")),
            "{code}: {t}"
        );
        assert!(t.ends_with(ADVICE), "{code}: {t}");
        assert!(t.chars().count() <= MAX_CHARS);
    }
}

#[test]
fn the_longest_ncfact_answers_end_with_the_advice() {
    // The 30 codes of the data with the most fact text, as a person would ask for them.
    let (app, _) = app_with(b"");
    let mut text = std::collections::BTreeMap::new();
    for f in app.facts.iter() {
        *text
            .entry((f.control.as_str(), f.subject.as_str()))
            .or_insert(0) += f.object.len() + f.qualifier.len() + f.source.len();
    }
    let mut most: Vec<_> = text.into_iter().collect();
    most.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    assert!(most[0].1 > MAX_CHARS, "the data has a long answer");
    for (i, ((control, code), _)) in (0u64..).zip(most.into_iter().take(30)) {
        let o = options(&[("control", json!(control)), ("code", json!(code))]);
        let t = content(&send(&app, &command("ncfact", o), i * 61));
        assert!(t.ends_with(ADVICE), "{control} {code}: {t}");
        assert!(t.chars().count() <= MAX_CHARS, "{control} {code}");
    }
}
