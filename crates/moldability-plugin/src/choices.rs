//! The machines and materials that the `check` dialog offers (options.rs).
//! Provenance: our own lists, read from the tables of the `mold` crate (data/mold).

/// The injection machines of data/mold/machines.json, as `(id, title)`.
pub fn machines() -> Result<Vec<(String, String)>, String> {
    let table = mold::data::machines()?;
    Ok(table
        .rows
        .iter()
        .filter(|(_, r)| r.kind == "machine")
        .map(|(id, _)| (id.clone(), name_of(&table, id)))
        .collect())
}

/// The materials of the dialog: the plastics of injection (those of rotational molding marked),
/// then the metals of each casting process, each once, then the rubber of the rubber process,
/// as `(id, title)`.
pub fn materials() -> Result<Vec<(String, String)>, String> {
    let table = mold::data::materials()?;
    let mut out: Vec<(String, String)> = Vec::new();
    let roto = mold::rotational::materials()?;
    for id in mold::material::ids(&table) {
        let also = if roto.contains(&id) {
            ", rotational"
        } else {
            ""
        };
        out.push((
            id.clone(),
            format!("{} (injection{also})", name_of(&table, &id)),
        ));
    }
    for p in mold::cast::CASTING {
        for id in mold::cast::metals(p)? {
            if !out.iter().any(|(have, _)| *have == id) {
                out.push((id.clone(), format!("{} (casting)", name_of(&table, &id))));
            }
        }
    }
    for id in mold::rubber::materials_of()? {
        out.push((id.clone(), format!("{} (rubber)", name_of(&table, &id))));
    }
    Ok(out)
}

fn name_of(table: &mold::data::Table, id: &str) -> String {
    table
        .rows
        .get(id)
        .map(|r| r.name.clone())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| id.to_string())
}
