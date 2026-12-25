//! What the reviews of the Korean catalog found (CamCraftLabs#1241): meanings that were turned
//! round, words that are not Korean, two words for one thing, and the register of the reports.
//! No native speaker wrote or read this list.
//! Provenance: our own tests, after the reviews of CamCraftLabs#1241.

mod data_ids;

use machinability::text::CATALOGS;

/// Every Korean text of the crate and of the data files, with its id.
fn korean() -> Vec<(String, &'static str)> {
    let mut ids: Vec<String> = data_ids::all().into_iter().map(|(id, _)| id).collect();
    ids.extend(CATALOGS.english.iter().map(|(id, _)| (*id).to_string()));
    let texts: Vec<_> = ids
        .into_iter()
        .filter_map(|id| CATALOGS.own("ko", &id).map(|text| (id, text)))
        .collect();
    assert!(texts.len() > 1200, "{} texts", texts.len());
    texts
}

/// True when the syllable ends in a vowel, None for another character.
fn open(c: char) -> Option<bool> {
    ('가'..='힣')
        .contains(&c)
        .then(|| (c as u32 - '가' as u32).is_multiple_of(28))
}

/// Each row: the id, what the text must say, and what it said before, which means something else.
#[test]
fn a_text_says_what_the_english_says() {
    for (id, says, wrong) in [
        // "We did not look for problems" was the headline of a clean report.
        ("summary.no_problems", "발견된 문제가 없습니다", "찾지 않"),
        // The part is turned over for the side, not machined on a lathe.
        ("round.turned_counted", "돌려 놓습니다", "선삭"),
        ("round.turned_extra", "돌려 놓습니다", "선삭"),
        ("engage.limit.hard", "단단한", "경직"),
        // The book names Nimonic 80 and does not name Inconel.
        (
            "machinability.finish.processes.3dcf5b57.does",
            "Nimonic 80 등은 있지만 Inconel은 없음",
            "지정하지 않고",
        ),
        (
            "machinability.finish.processes.e6f67a65.not_for",
            "단련강",
            "연강",
        ),
        (
            "machinability.finish.grades.6719fd95.like",
            "거의 보이지 않음",
            "거의 보임",
        ),
        (
            "machinability.rule.MACH-CLOSED-FOLD.suggestions.0ea1919b.trade_off",
            "더 무겁고",
            "무르고",
        ),
        // None of the three: a sealing face with no bearing load keeps its finish.
        (
            "machinability.rule.MACH-FINISH.suggestions.abdf88c2.fix",
            "밀봉, 슬라이드, 베어링 지지 중 어느 것도 하지 않는",
            "거나",
        ),
        (
            "machinability.rule.MACH-HOLE-CROSS.suggestions.5c1e0344.trade_off",
            "단속 절삭",
            "중단",
        ),
        (
            "machinability.rule.MACH-FREEFORM-FINISH.suggestions.ee0c5693.fix",
            "측면 절삭",
            "이면",
        ),
        ("bend.why.given", "압연 결을 가로지르면", "결과"),
        ("bend.why.no_along", "압연 결을 가로지르면", "결과"),
        ("material.slow.limit", "감점 없음", "줄이지"),
        // "Down to {r}" is the smallest radius found, not the largest.
        ("sheet.corner.what.one", "가장 작은 반경이", "까지인"),
        ("sheet.corner.what.other", "가장 작은 반경이", "까지인"),
        // The name of a side is 왼쪽 or 오른쪽 already, so no second 쪽 follows it.
        ("round.stock.why", "{side}에서", "{side} 쪽"),
        ("chamfer.tool", "{side}에서", "{side} 쪽"),
        ("mcp.error.tool", "도구", "공구"),
    ] {
        let text = CATALOGS.own("ko", id).unwrap_or("");
        assert!(text.contains(says), "{id} does not say {says}: {text}");
        assert!(!text.contains(wrong), "{id} still says {wrong}: {text}");
    }
}

/// Words that are not Korean or are the wrong word altogether, and the second word for a thing
/// that has one word: 쾌삭 (free-cutting), 블라인드 홀, 관통 구멍, 표면 거칠기, 내부 코너, 회전축.
#[test]
fn no_text_has_a_word_that_a_review_threw_out() {
    let mut found = Vec::new();
    for (id, text) in korean() {
        for word in [
            "홀에서심",
            "감이 생김",
            "감처럼",
            "토는지",
            "토름",
            "무뚝뚝",
            "공짐",
            "취사",
            "드립니다",
            "드릴십시오",
            "어기게",
            "소정",
            "구부린이나",
            "미치식",
            "마이크인치",
            "속도로에서",
            "프셔",
            "착석",
            "가철",
            "헴(헴",
            "목이 잘린",
            "태깅",
            "커습",
            "자유삭",
            "자동삭",
            "절삭성",
            "막힌 홀",
            "관통 홀",
            "표면거칠기",
            "안쪽 코너",
            "안쪽 반경",
            "로터리 축",
        ] {
            if text.contains(word) {
                found.push(format!("{id}: {word}"));
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// 나 and not 이나 after a vowel, a space before 또는, and no double space in a sentence.
#[test]
fn particles_and_spaces_are_right() {
    let mut found = Vec::new();
    for (id, text) in korean() {
        for (at, _) in text.match_indices("이나 ") {
            if text[..at].chars().next_back().and_then(open) == Some(true) {
                found.push(format!("{id}: 이나 after a vowel"));
            }
        }
        for (at, _) in text.match_indices("또는 ") {
            let before = text[..at].chars().next_back();
            if before.is_some_and(|c| !c.is_whitespace() && c != '(') {
                found.push(format!("{id}: no space before 또는"));
            }
        }
        // The usage of the command line and the head of a report line up with spaces.
        if !["cli.usage", "report.head", "worksheet.usage"].contains(&id.as_str())
            && text.contains("  ")
        {
            found.push(format!("{id}: a double space"));
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// The decision record gives full sentences the -습니다 of a manual: the `why`, the fixes and
/// the trade-offs of every rule.
#[test]
fn the_reason_of_every_rule_has_one_register() {
    let mut rules = 0;
    for (id, text) in korean() {
        if !id.starts_with("machinability.rule.") || id.ends_with(".title") {
            continue;
        }
        if id.ends_with(".why") {
            rules += 1;
            assert!(text.ends_with("니다."), "{id}: {text}");
        }
        for end in ["함.", "음.", "임.", "됨.", "짐."] {
            assert!(!text.contains(end), "{id} has a sentence in {end}: {text}");
        }
    }
    assert!(rules > 40, "{rules} rules");
}

/// The word list of the next translation job does not bring the thrown-out words back.
#[test]
fn the_word_list_has_the_words_of_the_catalog() -> Result<(), Box<dyn std::error::Error>> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/plugin-text/words/ko.json"
    );
    let words = std::fs::read_to_string(path)?;
    for word in ["태깅", "커습", "자유삭"] {
        assert!(!words.contains(word), "the word list has {word}");
    }
    for word in ["태핑", "스캘럽", "쾌삭", "표면 거칠기", "구성인선"] {
        assert!(words.contains(word), "the word list lacks {word}");
    }
    Ok(())
}
