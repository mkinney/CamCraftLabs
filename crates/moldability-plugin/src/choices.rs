//! The machines and materials that the `check` dialog offers (options.rs).
//! Provenance: our own lists, read from the tables of the `mold` crate (data/mold).

use crate::text::{t, tf};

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
/// as `(id, title)`.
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
    Ok(out)
}

/// The name of the material `id` in the table.
pub fn material_name(id: &str) -> Result<String, String> {
    Ok(name_of(&mold::data::materials()?, id))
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
