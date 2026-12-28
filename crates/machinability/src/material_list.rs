//! The material list for people (CamCraftLabs#289): the groups in a fixed order, each from the
//! easiest to the hardest to cut, the shop names a search finds, and the checks of the table.
//! The same list feeds `machinability materials`, MCP `list_materials` and the page.
//! Provenance: our own code; the data and its sources are in data/machinability/materials.json.

use crate::material::{Material, Table};
use crate::rules::Rules;
use crate::text::{f0, t, tr};
use findings::letters::search_key;
use serde::Serialize;

/// The list groups, in the order the list shows them (CamCraftLabs#289): the words of
/// materials.json, so no texts of the catalog.
pub const GROUPS: [&str; 8] = [
    "Aluminium",
    "Copper alloys",
    "Steel",
    "Stainless",
    "Cast iron",
    "Titanium and nickel alloys",
    "Plastics",
    "Wood and composites",
];

/// One material of the list, in the list's order.
#[derive(Debug, Clone, Serialize)]
pub struct Entry {
    pub id: String,
    /// The list group (one of [`GROUPS`]).
    pub group: String,
    /// True for the material used when none is named.
    pub default: bool,
    #[serde(flatten)]
    pub material: Material,
}

/// Every material, group by group in the order of [`GROUPS`], each group from the easiest to
/// the hardest to cut.
pub fn list() -> Result<Vec<Entry>, String> {
    let table = crate::material::table()?;
    let mut out = Vec::new();
    for g in &table.list {
        for id in &g.ids {
            let m = table
                .materials
                .get(id)
                .ok_or_else(|| tr!("material.list.unknown", group = g.group, id = id))?;
            out.push(Entry {
                id: id.clone(),
                group: g.group.clone(),
                default: *id == table.default,
                material: m.clone(),
            });
        }
    }
    Ok(out)
}

/// The id of the material whose name or shop name (`also`) is `asked`, as the rating dialog
/// shows it (CamCraftLabs#1503); none when nothing matches.
pub fn by_name(asked: &str) -> Option<String> {
    let key = asked.to_ascii_lowercase();
    let same = |w: &str| w.to_ascii_lowercase() == key;
    list()
        .ok()?
        .into_iter()
        .find(|e| same(&e.material.name) || e.material.also.iter().any(|a| same(a)))
        .map(|e| e.id)
}

fn words(t: &str) -> Vec<String> {
    search_key(t)
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

/// True when every word of `query` is in the name (with its shop names), the id, the group or
/// one of the other names (`also`): "crs" finds cold-rolled 1018, "delrin" finds acetal.
pub fn matches(e: &Entry, query: &str) -> bool {
    let hay = search_key(&format!(
        "{} {} {} {}",
        e.material.name,
        e.id,
        e.group,
        e.material.also.join(" ")
    ));
    words(query).iter().all(|w| hay.contains(w.as_str()))
}

/// The materials that match `query` (all for an empty query), in the list's order.
pub fn search(query: &str) -> Result<Vec<Entry>, String> {
    Ok(list()?.into_iter().filter(|e| matches(e, query)).collect())
}

/// One line of `machinability materials`.
pub fn line(e: &Entry) -> String {
    let rating = match e.material.rating {
        Some(r) => tr!("material.slow.measure", rating = f0(r)),
        None => t("material.list.no_rating").to_string(),
    };
    let name = if e.default {
        tr!("material.list.default", material = e.material.name)
    } else {
        e.material.name.clone()
    };
    format!("  {:<22} {name}: {rating}", e.id)
}

/// The text of `machinability materials`: each group as a heading with its materials under it.
pub fn text(list: &[Entry]) -> String {
    let mut out = String::new();
    let mut last = "";
    for e in list {
        if e.group != last {
            out.push_str(&e.group);
            out.push('\n');
            last = &e.group;
        }
        out.push_str(&line(e));
        out.push('\n');
    }
    out
}

/// The problems of the material table: each material in exactly one list group, the groups in
/// the order of [`GROUPS`], the rated materials of a group from the easiest to the hardest, the
/// default in the list, and each source of a rating or a note named by the MACH-MATERIAL rule
/// (a book with its printed page). Empty when the table is good.
pub fn check_table(rules: &Rules) -> Vec<String> {
    match crate::material::table_as_written() {
        Ok(t) => check(&t, rules),
        Err(e) => vec![e],
    }
}

/// The problems of the table `t` (see [`check_table`]).
pub fn check(t: &Table, rules: &Rules) -> Vec<String> {
    let mut problems = Vec::new();
    let names: Vec<&str> = t.list.iter().map(|g| g.group.as_str()).collect();
    if names != GROUPS {
        let (found, want) = (format!("{names:?}"), format!("{GROUPS:?}"));
        problems.push(tr!("material.check.groups", found = found, want = want));
    }
    let mut seen: Vec<&str> = Vec::new();
    for g in &t.list {
        let mut last: Option<(f64, &str)> = None;
        for id in &g.ids {
            if seen.contains(&id.as_str()) {
                problems.push(tr!("material.check.twice", id = id));
            }
            seen.push(id);
            let Some(m) = t.materials.get(id) else {
                problems.push(tr!("material.check.unknown", id = id, group = g.group));
                continue;
            };
            if let (Some(r), Some((before, prev))) = (m.rating, last)
                && r > before
            {
                problems.push(tr!(
                    "material.check.order",
                    group = g.group,
                    id = id,
                    rating = r,
                    before = prev,
                    before_rating = before,
                ));
            }
            if let Some(r) = m.rating {
                last = Some((r, id));
            }
        }
    }
    for id in t.materials.keys() {
        if !seen.contains(&id.as_str()) {
            problems.push(tr!("material.check.no_group", id = id));
        }
    }
    if !t.materials.contains_key(&t.default) {
        problems.push(tr!("material.check.default", id = t.default));
    }
    for (id, m) in &t.materials {
        problems.extend(source_problems(
            rules,
            id,
            "rating_source",
            &m.rating_source,
        ));
        if let Some(n) = &m.note_source {
            problems.extend(source_problems(rules, id, "note_source", n));
        }
        problems.extend(bend_problems(rules, id, m));
    }
    problems
}

/// The bend table of a sheet metal: factors that are numbers of 0 or more (along the grain not
/// under across), the thickness steps rising with only the last one open, and a source of the
/// MACH-SHEET-BEND rule with its page.
fn bend_problems(rules: &Rules, id: &str, m: &Material) -> Vec<String> {
    let mut out = Vec::new();
    let ok = |k: f64| k.is_finite() && k >= 0.0;
    for (i, k) in m.bend_k.iter().enumerate() {
        if !ok(k.across) || k.along.is_some_and(|a| !ok(a) || a < k.across) {
            out.push(tr!("material.check.bend_factors", id = id, row = i + 1));
        }
        let rises = match (i.checked_sub(1).and_then(|p| m.bend_k.get(p)), k.up_to) {
            (Some(p), Some(u)) => p.up_to.is_some_and(|before| u > before),
            (Some(p), None) => p.up_to.is_some(),
            (None, u) => u.is_none_or(|u| u > 0.0),
        };
        if !rises {
            out.push(tr!("material.check.bend_rising", id = id, row = i + 1));
        }
    }
    match &m.bend_source {
        Some(s) => {
            let known = sources_of(rules, "MACH-SHEET-BEND");
            if !s.contains("p. ") || !known.iter().any(|(n, _)| s.starts_with(n.as_str())) {
                out.push(tr!("material.check.bend_source", id = id, source = s));
            }
        }
        None if !m.bend_k.is_empty() => out.push(tr!("material.check.bend_no_source", id = id)),
        None => {}
    }
    out
}

/// The short names of the sources of the MACH-MATERIAL rule ("Bralla", "Rolled Alloys", ...), each
/// with true for a book (no URL).
pub fn rule_sources(rules: &Rules) -> Vec<(String, bool)> {
    sources_of(rules, "MACH-MATERIAL")
}

fn sources_of(rules: &Rules, rule: &str) -> Vec<(String, bool)> {
    let Some(r) = rules.rules.get(rule) else {
        return Vec::new();
    };
    r.source
        .split("; ")
        .map(|s| {
            let head = s.split(',').next().unwrap_or(s);
            let short = head.split(" (").next().unwrap_or(head).trim().to_string();
            (short, !crate::rules::is_web(s))
        })
        .collect()
}

/// Each `; ` part of a material's source starts with a source of the MACH-MATERIAL rule; a book
/// part gives its printed page (`p.` or `pp.`).
fn source_problems(rules: &Rules, id: &str, field: &str, text: &str) -> Vec<String> {
    let known = rule_sources(rules);
    let mut out = Vec::new();
    for part in text.split("; ") {
        match known
            .iter()
            .find(|(name, _)| part.starts_with(name.as_str()))
        {
            None => {
                let names: Vec<&str> = known.iter().map(|(n, _)| n.as_str()).collect();
                out.push(tr!(
                    "material.check.source",
                    id = id,
                    field = field,
                    part = part,
                    sources = names.join(", "),
                ));
            }
            Some((name, true)) if !part.contains("p. ") => out.push(tr!(
                "material.check.book_page",
                id = id,
                field = field,
                part = part,
                book = name,
            )),
            Some(_) => {}
        }
    }
    out
}
