//! The saved page (CamCraftLabs#1415): its order, every text escaped, no script and nothing from
//! the net, and rules for the dark, the phone and the paper.
//! Provenance: our own tests.

use findings::{Fix, Section, Severity, ShopItem, ShopReport};
use plugin_panel::page::{Block, Page, Part, Picture, esc, html};
use plugin_panel::page_list::{Words, all, face_list, sections};

const BAD: &str = "<script>alert('1')</script>\"&";

fn words() -> Words {
    Words {
        faces: "Faces: {faces}",
        more: "{faces} and {n} more",
        no_faces: "Faces: not named",
        fix: "Fix: {fix}",
        not_safe: "No safe fix: {why}",
        not_offered: "Fix: none offered",
        severity: |id| if id == "note" { "Note" } else { "Must" },
    }
}

fn item(rule: &str, severity: Severity, faces: &[&str], fix: Fix) -> ShopItem {
    ShopItem {
        severity,
        rule_id: rule.into(),
        what: format!("what {rule}"),
        faces: faces.iter().map(|f| f.to_string()).collect(),
        fix,
    }
}

fn report(items: Vec<ShopItem>) -> ShopReport {
    ShopReport {
        tool: "Tool".into(),
        part: "Part".into(),
        verdict: "Verdict.".into(),
        settings: Vec::new(),
        sections: Vec::new(),
        items,
        closing: Vec::new(),
    }
}

/// A page with the bad text in every place that a text can stand.
fn page(text: &str) -> Page {
    let s = || text.to_string();
    Page {
        language: s(),
        title: s(),
        answer: [s(), s()],
        open: vec![s()],
        verdict: s(),
        notice: Some(s()),
        picture: Some(Picture {
            svg: "<svg></svg>".into(),
            caption: s(),
        }),
        parts: vec![Part {
            title: s(),
            said: vec![s()],
            blocks: vec![Block {
                head: s(),
                must: true,
                lines: vec![s()],
            }],
            list: vec![s()],
        }],
        settings: (s(), vec![(s(), s())]),
        foot: vec![s()],
    }
}

#[test]
fn every_text_is_escaped() {
    assert_eq!(
        esc("<a b='1' c=\"2\">&"),
        "&lt;a b=&#39;1&#39; c=&quot;2&quot;&gt;&amp;"
    );
    let out = html(&page(BAD));
    assert!(
        !out.contains("<script") && !out.contains("alert('1')"),
        "{out}"
    );
    // CamCraftLabs#1106: each text can get the marks of a right-to-left page.
    assert!(findings::bidi::unmarked(&out).is_empty(), "{out}");
    let plain = html(&page("mark"));
    let count = plain.matches("mark").count();
    assert_eq!(out.matches(&esc(BAD)).count(), count);
    assert_eq!(count, 18, "each field once, and the title twice");
}

#[test]
fn nothing_runs_and_nothing_is_loaded() {
    let out = html(&page("x"));
    for no in [
        "<script", "http:", "https:", "src=", "href=", "@import", "url(", "<link", " on",
    ] {
        assert!(!out.contains(no), "{no}");
    }
    assert!(out.contains("default-src 'none'"));
    for has in [
        "prefers-color-scheme:dark",
        "@media print",
        "@page",
        "width=device-width",
    ] {
        assert!(out.contains(has), "{has}");
    }
}

/// CamCraftLabs#1106: an Arabic page goes from right to left, and a value in it does not.
#[test]
fn a_right_to_left_page_keeps_its_values_in_order() {
    let arabic = |language: &str| {
        let mut p = page("العمق -0.375 mm");
        p.language = language.into();
        html(&p)
    };
    let out = arabic("ar");
    assert!(out.contains("<html lang=\"ar\" dir=\"rtl\">"));
    let marked = "العمق <bdi dir=\"ltr\">-0.375 mm</bdi>";
    assert_eq!(
        out.matches(marked).count(),
        16,
        "each text but the page title"
    );
    let plain = arabic("de");
    assert!(plain.contains("<html lang=\"de\">") && !plain.contains("<bdi"));
    // The style names no left and no right side, so it turns with the page.
    let style = out.split("</style>").next().unwrap_or_default();
    assert!(!style.contains("-left") && !style.contains("-right"));
}

#[test]
fn the_page_is_read_from_the_answer_to_the_version() {
    let part = |title: &str| Part {
        title: title.into(),
        said: vec!["said".into()],
        ..Part::default()
    };
    let p = Page {
        title: "TITLE".into(),
        answer: ["ANSWER".into(), "COUNTS".into()],
        open: vec!["OPEN".into()],
        verdict: "VERDICT".into(),
        parts: vec![
            part("STEPS"),
            part("LIST"),
            Part {
                title: "EMPTY".into(),
                ..Part::default()
            },
        ],
        settings: ("SETTINGS".into(), vec![("name".into(), "value".into())]),
        foot: vec!["VERSION".into()],
        ..Page::default()
    };
    let out = html(&p);
    let order = [
        "<h1>TITLE",
        "ANSWER",
        "COUNTS",
        "OPEN",
        "VERDICT",
        "STEPS",
        "LIST",
        "SETTINGS",
        "VERSION",
    ];
    let at: Vec<usize> = order
        .iter()
        .map(|t| out.find(t).unwrap_or_else(|| panic!("{t}")))
        .collect();
    assert!(at.is_sorted(), "{at:?}");
    assert!(
        !out.contains("EMPTY"),
        "a part that says nothing is left out"
    );
}

#[test]
fn the_full_list_has_each_finding_the_worst_first() {
    let found = report(vec![
        item("R-NOTE", Severity::Note, &[], Fix::NotOffered),
        item(
            "R-BAD",
            Severity::WillFail,
            &["F1", "F2"],
            Fix::Do("more".into()),
        ),
        item(
            "R-SAFE",
            Severity::WillFail,
            &["F3"],
            Fix::NotSafe("why".into()),
        ),
    ]);
    let p = all(&found, "All", "None.", &words());
    let heads: Vec<&str> = p.blocks.iter().map(|b| b.head.as_str()).collect();
    assert_eq!(
        heads,
        ["1. Must · R-BAD", "2. Must · R-SAFE", "3. Note · R-NOTE"]
    );
    assert_eq!(
        p.blocks[0].lines,
        ["what R-BAD", "Faces: F1, F2", "Fix: more"]
    );
    assert_eq!(p.blocks[1].lines[2], "No safe fix: why");
    assert_eq!(
        p.blocks[2].lines[1..],
        ["Faces: not named", "Fix: none offered"]
    );
    assert_eq!([p.blocks[0].must, p.blocks[2].must], [true, false]);
    assert!(p.said.is_empty());
    let clean = all(&report(Vec::new()), "All", "None.", &words());
    assert_eq!(
        (clean.said, clean.blocks.len()),
        (vec!["None.".to_string()], 0)
    );
    let many: Vec<String> = (0..findings::MAX_FACES + 2)
        .map(|n| format!("F{n}"))
        .collect();
    assert!(face_list(&many, &words()).ends_with(" and 2 more"));
    let s = [Section {
        title: "Taps".into(),
        lines: vec!["M6".into()],
    }];
    let of: Vec<Part> = sections(&s).collect();
    assert_eq!((of[0].title.as_str(), of[0].list.len()), ("Taps", 1));
}

/// The notice of a machine translation (CamCraftLabs#1633): after the verdict, escaped like every
/// other text, and left out of a page that has none.
#[test]
fn the_notice_stands_after_the_verdict_and_is_escaped() {
    let p = Page {
        verdict: "VERDICT".into(),
        notice: Some(BAD.into()),
        ..Page::default()
    };
    let out = html(&p);
    let notice = format!("<p class=\"notice\" dir=\"ltr\">{}</p>", esc(BAD));
    assert!(out.contains(&notice), "{out}");
    let (verdict, at) = (
        out.find("VERDICT").expect("verdict"),
        out.find(&notice).expect("notice"),
    );
    assert!(verdict < at, "the notice stands after the verdict");
    let quiet = html(&Page {
        verdict: "VERDICT".into(),
        ..Page::default()
    });
    // The class of the CSS stays; the paragraph of a page without a notice does not.
    assert!(!quiet.contains("<p class=\"notice\""), "{quiet}");
}
