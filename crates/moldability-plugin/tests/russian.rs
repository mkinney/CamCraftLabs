//! The Russian catalogs of Moldability say what the English says where a reading found that they did
//! not (CamCraftLabs#1107): the limits, units and prohibitions, one word for one thing, and the form
//! of a noun after a count. tests/marks compares numbers and codes; it cannot see these faults.
//! Provenance: our own tests; the words are those of data/glossary and scripts/plugin-text/senses.

mod all_texts;

use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

/// `(crate, id, English, Russian)` of each text, the counted forms with the English of `x.other`.
fn texts() -> Vec<(&'static str, String, String, String)> {
    let mut out = Vec::new();
    for (name, english) in all_texts::all() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../{name}/locales/ru.json"));
        let file = std::fs::read_to_string(path).expect("ru.json");
        let own: BTreeMap<String, Value> = serde_json::from_str(&file).expect("JSON");
        for (id, entry) in own.iter().filter(|(id, _)| !id.starts_with('_')) {
            let base = id.strip_suffix(".few").or_else(|| id.strip_suffix(".many"));
            let en = english
                .get(id)
                .or_else(|| english.get(&format!("{}.other", base?)));
            let en = en.unwrap_or_else(|| panic!("{id} has no English"));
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

/// True when `text` has a word that starts with one of `stems` (lower case).
fn has(text: &str, stems: &[&str]) -> bool {
    text.to_lowercase()
        .split(|c: char| !c.is_alphabetic())
        .any(|word| stems.iter().any(|stem| word.starts_with(stem)))
}

/// Texts whose meaning was once wrong, with the words that carry the meaning.
const SAYS: [(&str, &str); 22] = [
    // A limit, a unit, a prohibition.
    (
        "mold.rule.MOLD-THREAD.numbers",
        "Не мельче 32 ниток на дюйм",
    ),
    (
        "mold.rule.MOLD-BLOCK.numbers",
        "1.5 диаметра в бериллиевой бронзе",
    ),
    ("mold.rule.CAST-DRY.numbers", "не должна попадать на металл"),
    (
        "mold.rule.CAST-GATING.numbers",
        "естественная система Campbell 1:1.2:1.4",
    ),
    ("mold.rule.EPOXY-LIMITS.numbers", "(Mini-Jector)"),
    // The height of the lowest point is a position, not the distance of the raise.
    ("check.parting.raised", "лежащей на высоте {from} mm"),
    // What is done, and to what.
    ("epoxy.frame.what", "Заключите эпоксидный блок"),
    ("mold.rule.MOLD-RUNNER.numbers", "в центре усилий"),
    (
        "mold.rule.MOLD-SIDE-ACTION.numbers",
        "полностью выйти из самого глубокого поднутрения",
    ),
    (
        "mold.rule.CAST-JUNCTION.numbers",
        "добавляйте его как продолжение сечения",
    ),
    (
        "mold.rule.MOLD-DRAFT-TEXTURE.why",
        "на текстуре появляются задиры",
    ),
    ("mcp.input.hardness", "только для процесса rubber"),
    ("mcp.check_part.about", "а также номинальную стенку"),
    // The severity of a weld line on a load face, as mold::weld gives it.
    ("mcp.input.load_faces", "«Нельзя изготовить как задумано»"),
    // Steel is left on the mold, to be cut away after the trial.
    (
        "mold.rule.MOLD-SHRINK.suggestions.66b8002d.fix",
        "оставляя на форме запас стали",
    ),
    (
        "mold.rule.MOLD-SHRINK-ANISO.suggestions.7d84f57e.fix",
        "оставляя на форме запас стали",
    ),
    // Square.
    ("layout_cast.basin_note", "квадратный"),
    ("layout_cast.gates_note", "квадратного сечения"),
    ("mold.rule.MOLD-GATE-TAB.numbers", "квадратный"),
    ("thread.pitch.limit", "32 нитки на дюйм"),
    // The count stands alone, so that the noun fits each number.
    ("summary.bodies.many", "тел: {n}"),
    ("check.part.casting", "отливка"),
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
const NEVER: [&str; 13] = [
    "недолитьв",
    "запокро",
    "во котор",
    "по которых",
    "рассек её",
    "по {epoxy}",
    "по отвердителе",
    "в {half}",
    // A design area, for the projected area.
    "проектн",
    // Pewter is an alloy; crosslinked PE is сшитый; rotational molding is ротационное.
    "олово",
    "поперечной связкой",
    "вращательного формования",
    "формование под давлением",
];

#[test]
fn a_broken_word_does_not_come_back() {
    let mut wrong = Vec::new();
    for (name, id, _, text) in texts() {
        for never in NEVER {
            // hint.weld.pp: "not a design value" is проектное значение.
            if text.to_lowercase().contains(never) && !text.contains("не проектное значение")
            {
                wrong.push(format!("{name}: {id}: «{never}»: {text}"));
            }
        }
    }
    assert_none(wrong);
}

#[test]
fn a_count_of_two_to_four_has_the_case_of_its_sentence() {
    let mut wrong = Vec::new();
    for (_, id, _, text) in texts() {
        // «углы 2 замечаний», «для 2 замечаний»: the count is in the genitive.
        let genitive = id.starts_with("fix.") && id.ends_with(".few");
        if genitive && !text.contains("{n} замечаний") {
            wrong.push(format!("{id}: {text}"));
        }
        if id == "fit.where.few" && !text.contains("{n} полости,") {
            wrong.push(format!("{id}: {text}"));
        }
        if id == "fit.where.many" && !text.contains("{n} полостей,") {
            wrong.push(format!("{id}: {text}"));
        }
    }
    assert_none(wrong);
}

#[test]
fn one_thing_has_one_word() {
    let mut wrong = Vec::new();
    for (name, id, en, text) in texts() {
        // An option and a parameter keep their English name in both.
        let en = en.replace("--cosmetic", "").replace("cosmetic_faces", "");
        let mut check = |good: bool, why: &str| {
            if !good {
                wrong.push(format!("{name}: {id}: {why}\n  {en}\n  {text}"));
            }
        };
        if has(&en, &["cosmetic"]) || en.to_lowercase().contains("show face") {
            check(has(&text, &["лицев"]), "a cosmetic (show) face is лицевая");
        }
        if has(&en, &["gusset"]) {
            check(has(&text, &["косын"]), "a gusset is косынка, a rib ребро");
        }
        let web_page = ["web page", "web overview"].iter().any(|w| en.contains(w));
        if en
            .split(|c: char| !c.is_alphabetic())
            .any(|w| w == "web" || w == "Web")
            && !web_page
        {
            let good = has(&text, &["стенк"]) && !has(&text, &["ребр", "рёбр"]);
            check(good, "the web of a hinge or beside a hole is стенка");
        }
        let casting = id.starts_with("cast_") || id.starts_with("mold.rule.CAST-");
        if casting {
            check(
                !has(&text, &["пуансон"]),
                "the core of a casting is стержень",
            );
        }
        if en.contains("projected area") {
            check(
                text.contains("лощад") && text.contains("проекции"),
                "площадь проекции",
            );
        }
    }
    assert_none(wrong);
}

/// The option lines of a usage text start a line, and no line has a gap in it that English lacks.
#[test]
fn a_usage_text_keeps_its_lines() {
    let options = |text: &str| -> Vec<String> {
        let lines = text.lines().map(str::trim).filter(|l| l.starts_with("[--"));
        lines.map(str::to_string).collect()
    };
    let gaps = |text: &str| {
        let lines = text.lines().map(str::trim);
        lines.filter(|l| l.contains("    ")).count()
    };
    let mut wrong = Vec::new();
    for (name, id, en, text) in texts().into_iter().filter(|t| t.2.contains('\n')) {
        if options(&en) != options(&text) || gaps(&en) != gaps(&text) {
            wrong.push(format!("{name}: {id}: a line break is lost\n{text}"));
        }
    }
    assert_none(wrong);
}
