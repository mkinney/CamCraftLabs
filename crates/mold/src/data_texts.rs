//! The data files of the mold tool, and which of their fields a user reads (CamCraftLabs#711, on
//! `findings::data_text`): a rule's title, explanation, numbers, fixes and trade-offs, and the
//! names and worded values of the processes, materials, machines and crucibles. Their ids start
//! with `mold.`; the files stay the English text. The other files hold sources, questions for
//! maintainers and ids; tests/data_text.rs refuses a text field that is in no list here.
//! Provenance: our own code.

use crate::catalog::CATALOGS;
use findings::data_text::DataTexts;

/// One file per rule in data/mold/rules/.
pub const RULE: DataTexts = DataTexts {
    catalogs: CATALOGS,
    prefix: "mold.rule",
    shown: &["title", "why", "numbers", "fix", "trade_off"],
    // `open` names an open question; `seeded_by` is for maintainers.
    not_shown: &[
        "source",
        "pages",
        "processes",
        "open",
        "seeded_by",
        "severity",
    ],
    matched: &[],
};

/// The fields of a table row (processes.json, materials.json, crucibles.json, machines/): its
/// name and the words of a value (`aluminium or steel halves, ...`, `vise`).
const ROW_SHOWN: &[&str] = &["name", "text"];
/// The words of a value that the code matches (`cast_part::show`) keep no id.
const ROW_MATCHED: &[&str] = &["under", "about"];
const ROW_NOT_SHOWN: &[&str] = &[
    "note",
    "page",
    "src",
    "open",
    "kind",
    "unit",
    "family",
    "materials",
    "mold_materials",
    "refused",
    "default",
    "default_open",
];

/// processes.json, materials.json and crucibles.json, each with its name as the key.
pub const TABLE: DataTexts = DataTexts {
    catalogs: CATALOGS,
    prefix: "mold.table",
    shown: ROW_SHOWN,
    not_shown: ROW_NOT_SHOWN,
    matched: ROW_MATCHED,
};

/// One file per machine in data/mold/machines/; machines.json keeps only its note.
pub const MACHINE: DataTexts = DataTexts {
    catalogs: CATALOGS,
    prefix: "mold.machine",
    shown: ROW_SHOWN,
    not_shown: ROW_NOT_SHOWN,
    matched: ROW_MATCHED,
};

/// rules.json (its service tips are checked against the rules, and no output shows them),
/// sources/, open_questions/ and score.json: sources and questions for maintainers.
pub const PLAIN: DataTexts = DataTexts {
    catalogs: CATALOGS,
    prefix: "mold",
    shown: &[],
    not_shown: &[
        "note",
        "source",
        "page",
        "rules",
        "tip",
        "numbers",
        "cite",
        "kind",
        "needs",
        "question",
        "default_open",
    ],
    matched: &[],
};
