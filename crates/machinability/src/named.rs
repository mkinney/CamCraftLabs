//! Finds the row of a list that a user or an agent means (CamCraftLabs#1503): by its id, by the
//! name that the lists and the refusals show, or by another name of it. The one rule of the
//! materials here and of the materials, processes and machines of the `mold` crate, so a name that
//! a refusal offers is taken when it is typed back.
//! Provenance: our own rule.

/// A row of a list with what it can be asked by.
pub struct Named<'a> {
    pub id: &'a str,
    /// The name that the lists and the refusals show.
    pub name: &'a str,
    /// Other names (trade and shop names); two rows may share one.
    pub also: &'a [String],
}

/// What [`find`] found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Found {
    /// The id of the one row.
    One(String),
    /// The ids of the rows that share the name, in the order of the list: the caller refuses it.
    Several(Vec<String>),
    Nothing,
}

/// The form in which ids and names are compared: lower case, with one `-` for each run of spaces
/// and underscores and none at the ends.
pub fn key(text: &str) -> String {
    text.to_lowercase()
        .split(|c: char| c.is_whitespace() || c == '_')
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// The row that `asked` names. An id comes before a shown name, and a shown name before the other
/// names, so an id always means its own row.
pub fn find(asked: &str, rows: &[Named]) -> Found {
    let asked = key(asked);
    let same = |text: &str| key(text) == asked;
    let by_id = |r: &Named| same(r.id);
    let by_name = |r: &Named| same(r.name);
    let by_other = |r: &Named| r.also.iter().any(|a| same(a));
    let ways: [&dyn Fn(&Named) -> bool; 3] = [&by_id, &by_name, &by_other];
    for way in ways {
        let mut ids: Vec<String> = rows
            .iter()
            .filter(|r| way(r))
            .map(|r| r.id.to_string())
            .collect();
        match ids.len() {
            0 => {}
            1 => return Found::One(ids.remove(0)),
            _ => return Found::Several(ids),
        }
    }
    Found::Nothing
}
