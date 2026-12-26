//! The Korean catalogs of Moldability say what the English says where the reads of CamCraftLabs#1107
//! found that they did not: a reversed comparison, a dropped "only" or "more than", a word of another
//! trade (도르개 for a crucible, 좌석 for a seat), and a digit the English writes as a word.
//! tests/marks compares numbers and codes; it cannot see these faults.
//! Provenance: our own tests; the words are those of data/glossary and scripts/plugin-text/senses.

mod all_texts;

use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

/// `(crate, id, English, Korean)` of each text. Korean has no count forms of its own.
fn texts() -> Vec<(&'static str, String, String, String)> {
    let mut out = Vec::new();
    for (name, english) in all_texts::all() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../{name}/locales/ko.json"));
        let file = std::fs::read_to_string(path).expect("ko.json");
        let own: BTreeMap<String, Value> = serde_json::from_str(&file).expect("JSON");
        for (id, entry) in own.iter().filter(|(id, _)| !id.starts_with('_')) {
            let en = english
                .get(id)
                .unwrap_or_else(|| panic!("{id} has no English"));
            let text = entry["text"].as_str().expect("text");
            out.push((name, id.clone(), en.clone(), text.to_string()));
        }
    }
    out
}

/// Fails with every line of `wrong`.
fn assert_none(wrong: Vec<String>) {
    assert!(
        wrong.is_empty(),
        "{} wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// Texts whose meaning a read corrected, with the words that carry the meaning.
const SAYS: [(&str, &str); 18] = [
    // A comparison, a negation or a prohibition that was once reversed or dropped.
    ("stretch.measure", "통과시킬 수 있어야"),
    ("mold.rule.RUBBER-UNDERCUT.why", "더 단단한"),
    ("layout_cast.low_side", "겨우"),
    ("epoxy.mold.softens.what", "같거나 높습니다"),
    (
        "mold.table.processes.rows.gravity-plaster.values.freezing.text",
        "네 배 이상",
    ),
    ("check.parting.raised", "분형면이"),
    ("cli.stretch.limits", "수치"),
    ("mold.rule.CAST-COAT.why", "수증기"),
    // One word for one thing, as the senses file says.
    ("mold.rule.MOLD-ALIGN.numbers", "금형의 절반"),
    ("mold.machine.pim-150a.values.seat_none.text", "시트"),
    ("mold.machine.gingery.values.nozzle.text", "시트"),
    ("feed_check.no_crucible", "도가니"),
    ("gate.weld.why", "전면"),
    ("mcp.input.texture_depth", "텍스처"),
    ("mold.rule.ROTO-TAPER.why", "테이퍼"),
    ("mold.rule.RESIN-STRETCH.why", "연신률"),
    ("stretch.unsquare.why", "실리콘"),
    ("text.raised.what", "양각 문자"),
];

#[test]
fn a_corrected_meaning_stays() {
    let all = texts();
    let mut wrong = Vec::new();
    for (id, words) in SAYS {
        match all.iter().find(|(_, own, _, _)| own == id) {
            Some((_, _, _, text)) if text.contains(words) => {}
            Some((_, _, en, text)) => wrong.push(format!("{id}: no «{words}»\n  {en}\n  {text}")),
            None => wrong.push(format!("{id}: no such text")),
        }
    }
    assert_none(wrong);
}

/// Words that do not exist, and phrases that are broken or mean another thing.
const NEVER: [&str; 16] = [
    // A crucible is 도가니, the mold's halves are its 절반, a seat is 시트.
    "도르개",
    "크루시블",
    "절화",
    "좌석",
    // A number is 수치, and a particle is not written after a comma.
    "수도를",
    "패드,는",
    "전면을(를)",
    // 붙든 채로 is not a form of 붙들다; their is not their in the singular.
    "붙든 채로",
    "그들의",
    "그들을",
    // 상면 was added where the English says only "over" or "on face".
    "상면",
    // A digit the English writes as a word: half a degree, per foot, a fraction, one use,
    // the first inch, per cm, and the "in" of "1.5 in beryllium copper".
    "0.5도",
    "1피트",
    "3분의",
    "1회",
    "1인치",
];

#[test]
fn a_broken_word_does_not_come_back() {
    let mut wrong = Vec::new();
    for (name, id, _, text) in texts() {
        for never in NEVER {
            if text.contains(never) {
                wrong.push(format!("{name}: {id}: «{never}»: {text}"));
            }
        }
    }
    assert_none(wrong);
}

/// The word of one thing stays one in every text that names it. An option and a parameter keep
/// their English name, and a placeholder keeps the English name of its value.
#[test]
fn one_thing_has_one_word() {
    let mut wrong = Vec::new();
    let plain = |s: &str| -> String {
        let held = s.replace("--crucible", "");
        let mut out = String::new();
        let mut rest: &str = &held;
        while let Some((before, after)) = rest.split_once('{') {
            out.push_str(before);
            rest = match after.split_once('}') {
                Some((_, tail)) => tail,
                None => "",
            };
        }
        out.push_str(rest);
        out
    };
    for (name, id, en, text) in texts() {
        let en = plain(&en);
        let words: Vec<&str> = en.split(|c: char| !c.is_alphabetic() && c != '_').collect();
        if words.iter().any(|w| w.trim_end_matches('s') == "crucible") && !text.contains("도가니")
        {
            wrong.push(format!(
                "{name}: {id}: a crucible is 도가니\n  {en}\n  {text}"
            ));
        }
    }
    assert_none(wrong);
}
