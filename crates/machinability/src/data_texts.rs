//! The data files of the machinability tool, and which of their fields a user reads
//! (CamCraftLabs#711, on `findings::data_text`): a rule's title, explanation, fixes and
//! trade-offs, a material's name, list group, coolant reason and notes, the words of the
//! surface finish table, and the material words of the 3D finishing feeds. Their ids start with
//! `machinability.`; the files stay the English text.
//! The other files hold sources, ids and numbers only; tests/data_text.rs refuses a text field
//! that is in no list here.
//! Provenance: our own code.

use crate::text::{CATALOGS, language, tr};
use findings::data_text::DataTexts;
use std::collections::BTreeMap;

/// One file per rule in data/machinability/rules/.
pub const RULE: DataTexts = DataTexts {
    catalogs: CATALOGS,
    prefix: "machinability.rule",
    shown: &["title", "why", "fix", "trade_off"],
    // `cites` and `pages` are the books; `pages_open` and `seeded_by` are for maintainers; `when`,
    // `first_when` and `severity` are ids.
    not_shown: &[
        "source",
        "cites",
        "pages",
        "pages_open",
        "seeded_by",
        "severity",
        "when",
        "first_when",
    ],
    matched: &[],
};

/// data/machinability/materials.json.
pub const MATERIALS: DataTexts = DataTexts {
    catalogs: CATALOGS,
    prefix: "machinability.materials",
    shown: &["name", "group", "why", "note", "bend_note"],
    // `also` holds the other names that a search finds; `need` and `thread_engage` are ids.
    not_shown: &[
        "note",
        "source",
        "rating_source",
        "note_source",
        "bend_source",
        "also",
        "default",
        "ids",
        "need",
        "thread_engage",
    ],
    // A material's `group` is an id that the code matches (`freeform::Table::feed`, the ISO
    // letters of `material::group_text`); the `group` of the list is a heading, shown.
    matched: &["plastic", "composite", "wood"],
};

/// data/machinability/finish.json.
pub const FINISH: DataTexts = DataTexts {
    catalogs: CATALOGS,
    prefix: "machinability.finish",
    shown: &["ra", "like", "use", "work", "name", "does", "not_for"],
    not_shown: &[
        "note",
        "source",
        "ra_source",
        "grades_source",
        "kinds",
        "severity",
    ],
    matched: &[],
};

/// data/machinability/freeform.json: the material word of each feed row, which the texts
/// `freeform.time`, `freeform.feed.small` and `speed.what` take.
pub const FREEFORM: DataTexts = DataTexts {
    catalogs: CATALOGS,
    prefix: "machinability.freeform",
    shown: &["material"],
    // `groups` holds the material ids and groups that the code matches (`freeform::Table::feed`).
    not_shown: &["note", "source", "rz_source", "ball_source", "groups"],
    matched: &[],
};

/// data/machinability/hold-ways.json: the name of each way to hold a setup and the one thing to
/// watch (CamCraftLabs#1084).
pub const HOLD_WAYS: DataTexts = DataTexts {
    catalogs: CATALOGS,
    prefix: "machinability.holdways",
    shown: &["name", "watch"],
    // `suits` is for the people who keep the table; `id` and `when` are ids.
    not_shown: &["note", "id", "when", "suits", "source", "pages"],
    matched: &[],
};

/// data/machinability/worksheet.json: why each material of the Make it page, its finish and what
/// the finish does (CamCraftLabs#1295).
pub const WORKSHEET: DataTexts = DataTexts {
    catalogs: CATALOGS,
    prefix: "machinability.worksheet",
    shown: &["reason", "care", "finish", "finish_effect"],
    not_shown: &[
        "note",
        "source",
        "reason_source",
        "drill_source",
        "slot_source",
        "finish_source",
        "start_source",
    ],
    matched: &[],
};

/// data/machinability/machines.json: a machine is named by its maker and model, the same in every
/// language; its notes are for the people who keep the table (the page shows them in English).
pub const MACHINES: DataTexts = DataTexts {
    catalogs: CATALOGS,
    prefix: "machinability.machines",
    shown: &[],
    not_shown: &[
        "about",
        "maker",
        "model",
        "published",
        "source",
        "note",
        "why",
        "research",
        "id",
        "kind",
        "units",
        "camcraft_check",
        "camcraft_commit",
        "camcraft_file",
    ],
    matched: &[],
};

/// The files with sources, ids and numbers only: rules.json, counterbores.json and threads.json.
pub const PLAIN: DataTexts = DataTexts {
    catalogs: CATALOGS,
    prefix: "machinability",
    shown: &[],
    not_shown: &["note", "source", "pipe_source", "series", "unit", "kind"],
    matched: &[],
};

/// The file `key` (a rule id, or "" for a file that is one table) of the kind `texts`, as `T`,
/// with its texts in the user's language.
pub fn parse<T: serde::de::DeserializeOwned>(
    texts: &DataTexts,
    key: &str,
    json: &str,
) -> Result<T, serde_json::Error> {
    texts.parse(language(), key, json)
}

/// [`crate::rules::fill`] for a table whose entries have texts of the kind `texts`.
pub fn fill<T: serde::de::DeserializeOwned>(
    what: &str,
    table: &mut BTreeMap<String, T>,
    files: &[(&str, &str)],
    texts: &DataTexts,
) -> Result<(), String> {
    if let Some(id) = table.keys().next() {
        return Err(tr!("data.own_file", table = what, id = id));
    }
    for (id, json) in files {
        let entry = parse(texts, id, json)
            .map_err(|e| tr!("data.file", table = what, id = id, error = e))?;
        table.insert((*id).to_string(), entry);
    }
    Ok(())
}
