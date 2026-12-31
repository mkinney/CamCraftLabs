//! The advice of MACH-DRAFT for a draft that is not needed: a wall without draft is parallel to the
//! tool axis, not square to it as a floor is (CamCraftLabs#1313), in English and in each language.
//! No native speaker wrote or read the words below.
//! Provenance: our own tests.

mod data_ids;

use machinability::text::CATALOGS;

/// (language, its word for parallel to an axis, the words for square that it had or could get).
const WORDS: &[(&str, &str, &[&str])] = &[
    ("ar", "بالتوازي مع", &["عمودي", "قائمة"]),
    ("bg", "успоредни на", &["перпендикуляр", "прав ъгъл"]),
    ("cs", "rovnoběžné s", &["kolm"]),
    ("da", "parallelle med", &["vinkelret"]),
    ("de", "parallel zur", &["senkrecht", "rechtwinklig"]),
    ("es", "paralelas al", &["escuadr", "perpendicular"]),
    ("fi", "suuntais", &["kohtisuor", "suorakulm"]),
    ("fr", "parallèles à", &["perpendiculaire", "équerre"]),
    ("hi", "के समानांतर", &["समकोण", "लंबवत"]),
    ("hu", "párhuzamos", &["merőleges", "derékszög"]),
    ("it", "parallele all", &["perpendicolar"]),
    ("ja", "平行", &["直角", "垂直"]),
    ("ko", "나란하게", &["직각", "수직"]),
    ("nl", "evenwijdig aan", &["haaks", "loodrecht"]),
    ("no", "parallelle med", &["vinkelrett", "loddrett"]),
    ("pl", "równoległe do", &["prostopad"]),
    ("pt", "paralelas ao", &["perpendicular", "esquadro"]),
    ("ro", "paraleli cu", &["perpendicular"]),
    ("ru", "параллельными", &["перпендикуляр"]),
    ("sv", "parallella med", &["vinkelrät", "raka mot"]),
    ("tr", "paralel", &["dik"]),
    ("uk", "паралельн", &["перпендикуляр", "прямим кутом"]),
    ("zh-cn", "平行", &["垂直", "直角"]),
];

#[test]
fn a_wall_without_draft_is_parallel_to_the_tool_axis() {
    let advice: Vec<(String, String)> = data_ids::all()
        .into_iter()
        .filter(|(id, en)| {
            id.starts_with("machinability.rule.MACH-DRAFT.suggestions.")
                && id.ends_with(".fix")
                && en.contains("draft is not needed")
        })
        .collect();
    let [(id, english)] = advice.as_slice() else {
        panic!("one advice for a draft that is not needed: {advice:?}");
    };
    assert!(
        english.contains("walls parallel to the tool axis"),
        "{english}"
    );
    assert!(!english.contains("square"), "{english}");

    // A new language needs its row here.
    let listed: Vec<&str> = CATALOGS.others.iter().map(|(tag, _)| *tag).collect();
    let checked: Vec<&str> = WORDS.iter().map(|(tag, _, _)| *tag).collect();
    assert_eq!(checked, listed);
    for (tag, parallel, square) in WORDS {
        let text = CATALOGS.own(tag, id).unwrap_or("");
        assert!(text.contains(parallel), "{tag}: {text}");
        for word in *square {
            assert!(!text.contains(word), "{tag}, {word}: {text}");
        }
    }
}
