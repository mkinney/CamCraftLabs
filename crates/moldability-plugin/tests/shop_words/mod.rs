//! Words that name a shop term beside those of the glossary, for the test of the plugin's shop terms
//! (CamCraftLabs#1107): the molding sense that `scripts/plugin-text/senses/<tag>.json` gives, which
//! the translators' rules put before the glossary, and forms whose stem changes in the plural.
//! Provenance: our own list.

/// Language, term, and the start of the word in lower case.
const WORDS: [(&str, &str, &str); 52] = [
    // The molding sense of senses/<tag>.json.
    ("es", "gate", "entrada"),
    ("es", "undercut", "contrasalida"),
    ("fr", "gate", "seuil"),
    ("ja", "plane", "パーティング面"),
    ("zh-CN", "plane", "分型面"),
    // An ejector pin, and the parts of "hollow parts".
    ("ro", "ejector", "aruncăto"),
    ("zh-CN", "ejector", "顶杆"),
    ("zh-CN", "part", "中空件"),
    // Another stem: față, fețe; degajare, degajări; înclinare, înclinării; yta, ytor; ribba.
    ("ro", "face", "feț"),
    ("ro", "undercut", "degajăr"),
    ("ro", "draft", "înclinăr"),
    ("sv", "face", "ytor"),
    ("sv", "face", "yt-id"),
    ("sv", "rib", "ribb"),
    // Russian: an inflection changes the first word of the two-word gate, and the glossary's own
    // note gives the short word; rib has two stems (ребро, рёбра); ejector is a выталкивание.
    ("ru", "gate", "впуск"),
    ("ru", "rib", "ребр"),
    ("ru", "rib", "рёбр"),
    ("ru", "ejector", "выталкив"),
    // Korean: the glossary's ejector is the phrase 이젝터 장치, and the plugin says 이젝터;
    // the glossary's plane is 평면, and a parting plane is 분형면, as the senses say.
    ("ko", "ejector", "이젝터"),
    ("ko", "plane", "분형면"),
    // Czech: an inflection changes the first word of vtokové ústí and hlavní vtok, and the
    // glossary's ejector is the whole system, where the plugin names the pin.
    ("cs", "gate", "ústí"),
    ("cs", "sprue", "hlavní vtok"),
    ("cs", "ejector", "vyhazov"),
    // Polish: the glossary's face is ściana, one letter from ścianka, a wall (docs/decisions/
    // 1106-polish.md), its ejector is the whole system, and płaszczyzna has a second stem.
    ("pl", "face", "powierzchn"),
    ("pl", "ejector", "wypychacz"),
    ("pl", "plane", "płaszczyź"),
    // Hungarian: the draft of a wall is the word of the Machinability catalog, where the glossary has
    // the CAD command; its ejector is the whole system, and the plugin names the pin.
    ("hu", "draft", "oldalferdeség"),
    ("hu", "ejector", "kidob"),
    // Portuguese: the glossary's face is the cut that flattens the top, and its undercut the word of
    // the EU's termbase; both plugins say face and contrassaída.
    ("pt", "face", "face"),
    ("pt", "undercut", "contrassaíd"),
    // Turkish: the draft of a wall is the short form of the Machinability catalog (kalıptan çıkma açısı,
    // where the glossary's draft is the CAD command); its ejector is the whole system, and the plugin
    // names the pin.
    ("tr", "draft", "çıkma açı"),
    ("tr", "ejector", "itici"),
    // Finnish: the draft of a wall, the boss and the part are the words of the Machinability catalog,
    // where the glossary's draft is hellitys, its boss a pin and its part SolidCraft's body; its ejector is the whole system, and the plugin
    // names the pin. The others are second stems: pinta, pinnat; portti, portin; ripa, rivat; säde, säteet.
    ("fi", "draft", "päästö"),
    ("fi", "boss", "korok"),
    ("fi", "part", "osa"),
    ("fi", "part", "osi"),
    ("fi", "ejector", "ulostyön"),
    ("fi", "face", "pinn"),
    ("fi", "gate", "porti"),
    ("fi", "rib", "riv"),
    ("fi", "radius", "säte"),
    ("fi", "thread", "kiert"),
    // Ukrainian: an inflection changes the first word of впускний ливник and центральний ливник, and the
    // glossary's ejector is the whole system, where the plugin names the pin.
    ("uk", "gate", "впускн"),
    ("uk", "sprue", "центральн"),
    ("uk", "ejector", "виштовхувач"),
    // Danish: the boss is the word of the Machinability catalog, where the glossary has a screw boss.
    ("da", "boss", "knast"),
    // Bulgarian: the glossary's gate, sprue and runner are phrases whose first word an inflection
    // changes, and its ejector is the whole system, where the plugin names the pin.
    ("bg", "gate", "впуск"),
    ("bg", "sprue", "леяк"),
    ("bg", "runner", "разпределителн"),
    ("bg", "ejector", "изтласквач"),
    // Hindi: the plural of the glossary's thread changes its last vowel, and its plane is the CAD
    // plane, where the plugin names the parting plane.
    ("hi", "thread", "चूड़ि"),
    ("hi", "plane", "प्लेन"),
];

/// The words of `lang` for `term` that the glossary does not have.
pub fn more(lang: &str, term: &str) -> impl Iterator<Item = String> {
    WORDS
        .iter()
        .filter(move |(l, t, _)| (*l, *t) == (lang, term))
        .map(|(_, _, word)| (*word).to_string())
}

/// The English without the names of programs: a command-line tool is no tool of a machine.
pub fn without_programs(english: &str) -> String {
    english.replace("command-line tool", "")
}

/// The English without the labels the panel shows: a label of `plugin.json` is a fixed English
/// name, as a program name is, and names no shop term of the text of a language
/// (CamCraftLabs#1533).
pub fn without_labels(english: &str, labels: &[String]) -> String {
    let mut out = english.to_string();
    for label in labels {
        out = out.replace(label, " ");
    }
    out
}

/// The glossary's native words for `term` in `lang`, lower case, each without its ending (a plural
/// or a case changes it) in the scripts with upper and lower case.
pub fn glossary(lang: &str, term: &str) -> Vec<String> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/glossary");
    let mut out = Vec::new();
    for part in [
        "",
        "-books",
        "-books-2",
        "-solidcraft",
        "-products-agent",
        "-vendor-2",
        "-gaps-agent",
    ] {
        let Ok(tsv) = std::fs::read_to_string(dir.join(format!("{lang}{part}.tsv"))) else {
            continue;
        };
        for line in tsv.lines().filter(|l| !l.starts_with('#')) {
            let cells: Vec<&str> = line.split('\t').collect();
            // The draft of a mold has a row of its own: in Dutch the word of the CAD command for
            // `draft` (aanzet) means feed, as the note of that row says.
            let named = cells.get(1).copied().unwrap_or_default();
            if named != term && (term, named) != ("draft", "draft angle") {
                continue;
            }
            let word = cells.get(4).copied().unwrap_or_default().to_lowercase();
            let letters = word.chars().count();
            let cut = match letters {
                _ if !word.chars().any(char::is_lowercase) => 0,
                0..=3 => 0,
                4 => 1,
                _ => 2,
            };
            let stem: String = word.chars().take(letters - cut).collect();
            if !stem.is_empty() {
                out.push(stem);
            }
        }
    }
    out
}

/// The labels the panel shows — the ids of `button.`, `ribbon.`, `entry.*.title` and `panel.tab.` —
/// in lower case, longest first: they are fixed English names, as code and options are, and name no
/// shop term of the text of a language (CamCraftLabs#1533).
pub fn shown_labels(entries: &[(&str, &str)]) -> Vec<String> {
    let mut out: Vec<String> = entries
        .iter()
        .filter(|(id, _)| {
            id.starts_with("button.")
                || id.starts_with("ribbon.")
                || (id.starts_with("entry.") && id.ends_with(".title"))
                || id.starts_with("panel.tab.")
        })
        .map(|(_, en)| en.to_lowercase())
        .collect();
    out.sort_by_key(|label| std::cmp::Reverse(label.len()));
    out
}
