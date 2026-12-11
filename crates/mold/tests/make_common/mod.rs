//! The stored mold cases of `mold make` (CamCraftLabs#234), shared by the make tests. The same
//! cases are in tools/mold-make/make.sh, which makes their SolidCraft output.
#![allow(dead_code)]

use machinability::brep::Brep;
use machinability::reader;
use mold::make::{Made, MakeSettings, make};
use mold::settings::Settings;

/// name, test part, machine (or the gravity casting process, CamCraftLabs#235), material, add
/// the offered draft.
pub const CASES: [(&str, &str, &str, &str, bool); 5] = [
    ("clean-morgan", "clean", "morgan-g100t", "pp", false),
    ("draft-tormach", "draft", "tormach", "abs", true),
    ("boss-pim", "boss", "pim-150a", "ps", false),
    (
        "thick-permanent",
        "thick",
        "gravity-permanent",
        "aluminium-a356",
        false,
    ),
    ("thick-zamak", "thick", "zamak-gravity", "zamak-3", false),
];

pub fn data(name: &str) -> String {
    format!("{}/../../data/mold/{name}", env!("CARGO_MANIFEST_DIR"))
}

pub fn part(name: &str) -> Brep {
    reader::load(&data(&format!("parts/{name}.brep.json"))).expect("test part")
}

pub fn settings(part: &str, machine: &str, material: &str, add_draft: bool) -> MakeSettings {
    let casting = mold::cast::MAKE.contains(&machine);
    MakeSettings {
        check: Settings {
            material: material.into(),
            process: if casting { machine } else { "injection" }.into(),
            ..Settings::default()
        },
        machine: if casting { "" } else { machine }.into(),
        crucible: None,
        crucible_cm3: None,
        add_draft,
        shrink_pct: None,
        part_body: part.into(),
    }
}

/// The mold of a test part, made as make.sh makes it (from the reader output of the part).
pub fn made(part_name: &str, machine: &str, material: &str, add_draft: bool) -> Made {
    let file = format!("{part_name}.brep.json");
    make(
        &file,
        &part(part_name),
        &settings(part_name, machine, material, add_draft),
    )
    .unwrap_or_else(|e| panic!("{part_name} on {machine}: {e}"))
}

/// The mold script and the part script of a made mold, as make.sh writes them.
pub fn scripts(m: &Made, add_draft: bool) -> (serde_json::Value, serde_json::Value) {
    let draft = if add_draft {
        m.check.draft_script.as_ref()
    } else {
        None
    };
    (
        mold::make_script::script(&m.plan, draft),
        mold::make_script::part_script(&m.plan, draft),
    )
}
