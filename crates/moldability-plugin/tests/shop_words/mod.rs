//! Words that name a shop term beside those of the glossary, for the test of the plugin's shop terms
//! (CamCraftLabs#1107): the molding sense that `scripts/plugin-text/senses/<tag>.json` gives, which
//! the translators' rules put before the glossary, and forms whose stem changes in the plural.
//! Provenance: our own list.

/// Language, term, and the start of the word in lower case.
const WORDS: [(&str, &str, &str); 32] = [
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
