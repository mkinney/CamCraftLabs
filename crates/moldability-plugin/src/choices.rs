//! The machines and materials that the `check` dialog offers (options.rs).
//! Provenance: our own lists, read from the tables of the `mold` crate (data/mold).

use crate::text::{language, t, tf};
use findings::catalog::Catalogs;

/// The names of the materials and processes, which build.rs takes from data/mold and from the `mold`
/// crate's translations: plain tables, so that one name costs one search.
mod names {
    include!(concat!(env!("OUT_DIR"), "/row_names.rs"));
}

const NAMES: Catalogs = Catalogs {
    english: names::ENGLISH,
    others: names::OTHERS,
};

/// The name of the row `id` of `table` (`materials` or `processes`) in the user's language, the same
/// as `mold::data` gives. The `design.changed` listener calls it (CamCraftLabs#1515): reading a data
/// file, or unpacking the `mold` crate's texts, takes more than its fixed fuel.
pub fn row_name(table: &str, id: &str) -> Option<&'static str> {
    let key = format!("{table}.{id}");
    NAMES.own(language(), &key).or_else(|| {
        let at = NAMES.english.binary_search_by(|(k, _)| (*k).cmp(&key));
        at.ok().and_then(|at| NAMES.english.get(at)).map(|e| e.1)
    })
}

/// The injection machines of data/mold/machines.json, as `(id, title)`. A machine whose data
/// gives no nozzle seat says so in its title, before the press (CamCraftLabs#1503).
pub fn machines() -> Result<Vec<(String, String)>, String> {
    let table = mold::data::machines()?;
    Ok(table
        .rows
        .iter()
        .filter(|(_, r)| r.kind == "machine")
        .map(|(id, r)| {
            let name = name_of(&table, id);
            let title = if mold::make_feed::has_seat(r) {
                name
            } else {
                tf("choice.machine.noseat", &[("name", &name)])
            };
            (id.clone(), title)
        })
        .collect())
}

/// The title of `process` in the dialog. A casting process has its name of processes.json
/// (CamCraftLabs#1503); the others have a short title.
pub fn process_title(process: &str) -> Result<String, String> {
    Ok(match process {
        "injection" => t("choice.process.injection").into(),
        mold::rotational::PROCESS => t("choice.process.rotational").into(),
        mold::rubber::PROCESS => t("choice.process.rubber").into(),
        _ => name_of(&mold::data::processes()?, process),
    })
}

/// The materials of the dialog: the plastics of injection (those of rotational molding marked),
/// then the metals of each casting process, each once, then the rubber of the rubber process,
/// then what is cast in a silicone mold (CamCraftLabs#961), as `(id, title)`.
pub fn materials() -> Result<Vec<(String, String)>, String> {
    let table = mold::data::materials()?;
    let mut out: Vec<(String, String)> = Vec::new();
    let roto = mold::rotational::materials()?;
    let titled = |text, id: &str| tf(text, &[("name", &name_of(&table, id))]);
    for id in mold::material::ids(&table) {
        let text = if roto.contains(&id) {
            "choice.material.rotational"
        } else {
            "choice.material.injection"
        };
        out.push((id.clone(), titled(text, &id)));
    }
    for p in mold::cast::CASTING {
        for id in mold::cast::metals(p)? {
            if !out.iter().any(|(have, _)| *have == id) {
                out.push((id.clone(), titled("choice.material.casting", &id)));
            }
        }
    }
    for id in mold::rubber::materials_of()? {
        out.push((id.clone(), titled("choice.material.rubber", &id)));
    }
    for id in mold::silicone_check::CAST {
        let name = mold::silicone_check::cast_name(&table, id);
        let title = tf("choice.material.silicone", &[("name", &name)]);
        out.push((id.to_string(), title));
    }
    Ok(out)
}

/// The name of the material `id` in the table.
pub fn material_name(id: &str) -> Result<String, String> {
    // The user's own resin and filled mix have a name and no row (CamCraftLabs#961).
    Ok(mold::silicone_check::cast_name(
        &mold::data::materials()?,
        id,
    ))
}

/// The name of the process `id` in the table, for the lines a user reads; the id itself when
/// the table does not name it (CamCraftLabs#1512).
pub fn process_name(id: &str) -> String {
    mold::data::processes()
        .map(|table| name_of(&table, id))
        .unwrap_or_else(|_| id.to_string())
}

fn name_of(table: &mold::data::Table, id: &str) -> String {
    table
        .rows
        .get(id)
        .map(|r| r.name.clone())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| id.to_string())
}
