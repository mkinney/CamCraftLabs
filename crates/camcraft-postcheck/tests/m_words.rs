//! M codes that share a block: two of one modal group (LinuxCNC Documentation 2.9.7, pp. 920 and 924;
//! Tormach Knowledge Base, Programming 1100MX, pp. 1 and 4), and how many a block may hold (the same
//! pages; Haas 96-8210, p. 467; FANUC B-64697EN/01, p. 257). Our own programs. CamCraftLabs#663.

use camcraft_postcheck::{Binding, Category, Cite, Report, Severity, check};

const ALL: [&str; 4] = [
    "linuxcnc",
    "tormach-pathpilot",
    "haas-ngc-mill",
    "fanuc-0if-mc",
];

fn run(control: &str, body: &str) -> Report {
    let binding = Binding::builtin(control).expect("binding");
    check(body, &binding, None).expect("check")
}

/// `(line, message, page)` of each finding with this check id; each is an error.
fn hits(r: &Report, id: &str, category: Category) -> Vec<(usize, String, u32)> {
    r.findings
        .iter()
        .filter(|f| f.check == id)
        .map(|f| {
            assert_eq!(f.category, category);
            assert_eq!(f.severity, Severity::Error);
            let page = match &f.cite {
                Cite::Fact { fact, .. } => fact.page,
                other => panic!("not a fact: {other:?}"),
            };
            (f.line, f.message.clone(), page)
        })
        .collect()
}

fn counts(control: &str, body: &str) -> Vec<(usize, String, u32)> {
    hits(&run(control, body), "m-words", Category::MWords)
}

fn groups(control: &str, body: &str) -> Vec<(usize, String, u32)> {
    hits(&run(control, body), "modal-group", Category::ModalGroups)
}

#[test]
fn haas_takes_one_m_code_in_a_block() {
    assert_eq!(
        counts("haas-ngc-mill", "S1000 M3\nM3 M8\ng0 x1 m09m5\n"),
        [
            (
                2,
                "M3, M8 in one block: 2 M codes, the control takes at most 1".into(),
                467
            ),
            (
                3,
                "M9, M5 in one block: 2 M codes, the control takes at most 1".into(),
                467
            ),
        ]
    );
}

#[test]
fn fanuc_names_the_parameter_that_allows_three() {
    assert_eq!(
        counts("fanuc-0if-mc", "M3\nM3 M8\nM3 M8 M10 M11\n"),
        [
            (
                2,
                "M3, M8 in one block: 2 M codes, the control takes 1, or 3 when a parameter is set"
                    .into(),
                257
            ),
            (
                3,
                "M3, M8, M10, M11 in one block: 4 M codes, the control takes at most 3".into(),
                257
            ),
        ]
    );
}

#[test]
fn linuxcnc_and_pathpilot_take_four() {
    for (control, page) in [("linuxcnc", 920), ("tormach-pathpilot", 1)] {
        let r = counts(control, "T1 M6 M3 M8 M48\nT1 M6 M3 M8 M48 M64 P0\n");
        assert_eq!(r.len(), 1, "{control}: {r:?}");
        assert_eq!((r[0].0, r[0].2), (2, page), "{control}");
        assert!(r[0].1.ends_with("5 M codes, the control takes at most 4"));
    }
}

#[test]
fn two_m_codes_of_one_group_are_refused_on_linuxcnc() {
    for (pair, group) in [
        ("M0 M30", "M4 (stopping)"),
        ("M1 M60", "M4 (stopping)"),
        ("M62 M65 P0", "M5 (I/O pins)"),
        ("T1 M6 M6", "M6 (toolchange)"),
        ("M3 M5", "M7 (spindle)"),
        ("M04 M03", "M7 (spindle)"),
        ("M7 M9", "M8 (coolant)"),
        ("M7 M8", "M8 (coolant)"),
        ("M8 M9", "M8 (coolant)"),
        ("M48 M49", "M9 (override switches)"),
    ] {
        let r = groups("linuxcnc", pair);
        assert_eq!(r.len(), 1, "{pair}: {r:?}");
        assert_eq!(r[0].2, 920, "{pair}");
        assert!(
            r[0].1.ends_with(&format!("both in modal group {group}")),
            "{r:?}"
        );
    }
}

#[test]
fn coolant_off_with_coolant_on_is_refused_on_pathpilot() {
    for pair in ["M7 M9", "M08 M09", "G0 X1 M9 M8"] {
        let r = groups("tormach-pathpilot", pair);
        assert_eq!(r.len(), 1, "{pair}: {r:?}");
        assert_eq!(r[0].2, 1, "{pair}");
    }
}

#[test]
fn mist_and_flood_can_both_be_on() {
    // From two blocks on LinuxCNC (rs274 refuses them in one). No run has settled one block on PathPilot.
    assert!(groups("linuxcnc", "M7\nM8").is_empty());
    for body in ["M7\nM8", "M7 M8"] {
        assert!(groups("tormach-pathpilot", body).is_empty(), "{body}");
        assert!(counts("tormach-pathpilot", body).is_empty(), "{body}");
    }
}

#[test]
fn ordinary_blocks_pass() {
    for control in ["linuxcnc", "tormach-pathpilot"] {
        for body in ["T1 M6 S1000 M3", "S1000 M3 M8", "M5 M9", "G0 Z1 M5 M9 M48"] {
            assert!(groups(control, body).is_empty(), "{control} {body}");
            assert!(counts(control, body).is_empty(), "{control} {body}");
        }
    }
    for control in ALL {
        for body in [
            "M3\nM8",
            "M3 (M8)",
            "S1000 M3 ; M8",
            "G0 X1 M8",
            "M30",
            "G65 P1000 M14 M15",
        ] {
            assert!(counts(control, body).is_empty(), "{control} {body}");
        }
    }
}

#[test]
fn every_control_covers_the_category_and_lists_what_it_cannot_read() {
    for control in ALL {
        assert!(
            run(control, "M3")
                .not_covered()
                .all(|c| c != Category::MWords),
            "{control}"
        );
        for body in ["M3 M#1", "M3 M", "#1=2 M3 M8"] {
            let r = run(control, body);
            assert!(
                hits(&r, "m-words", Category::MWords).is_empty(),
                "{control} {body}"
            );
            assert_eq!(r.skipped_total, 1, "{control} {body}: {:?}", r.skipped);
        }
    }
}
