//! The material list for people (CamCraftLabs#289): the groups in a fixed order, each from the
//! easiest to the hardest to cut, the shop names a search finds, and the checks of the table.
//! The same list feeds `machinability materials`, MCP `list_materials` and the page.
//! Provenance: our own code; the data and its sources are in data/machinability/materials.json.

use crate::material::{Material, Table};
use crate::rules::Rules;
use serde::Serialize;

/// The list groups, in the order the list shows them (CamCraftLabs#289).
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
    let t = crate::material::table()?;
    let mut out = Vec::new();
    for g in &t.list {
        for id in &g.ids {
            let m = t.materials.get(id).ok_or(format!(
                "materials.json: list group {} names {id}, which is not a material",
                g.group
            ))?;
            out.push(Entry {
                id: id.clone(),
                group: g.group.clone(),
                default: *id == t.default,
                material: m.clone(),
            });
        }
    }
    Ok(out)
}

fn words(t: &str) -> Vec<String> {
    t.to_lowercase()
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

/// True when every word of `query` is in the name (with its shop names), the id, the group or
/// one of the other names (`also`): "crs" finds cold-rolled 1018, "delrin" finds acetal.
pub fn matches(e: &Entry, query: &str) -> bool {
    let hay = format!(
        "{} {} {} {}",
        e.material.name,
        e.id,
        e.group,
        e.material.also.join(" ")
    )
    .to_lowercase();
    words(query).iter().all(|w| hay.contains(w.as_str()))
}

/// The materials that match `query` (all for an empty query), in the list's order.
pub fn search(query: &str) -> Result<Vec<Entry>, String> {
    Ok(list()?.into_iter().filter(|e| matches(e, query)).collect())
}

/// One line of `machinability materials`.
pub fn line(e: &Entry) -> String {
    let rating = match e.material.rating {
        Some(r) => format!("rating {r:.0} % of B1112"),
        None => "no B1112 rating".to_string(),
    };
    format!(
        "  {:<22} {}{}: {rating}",
        e.id,
        e.material.name,
        if e.default { " (default)" } else { "" }
    )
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
    match crate::material::table() {
        Ok(t) => check(&t, rules),
        Err(e) => vec![e],
    }
}

/// The problems of the table `t` (see [`check_table`]).
pub fn check(t: &Table, rules: &Rules) -> Vec<String> {
    let mut problems = Vec::new();
    let names: Vec<&str> = t.list.iter().map(|g| g.group.as_str()).collect();
    if names != GROUPS {
        problems.push(format!("list groups {names:?}, want {GROUPS:?}"));
    }
    let mut seen: Vec<&str> = Vec::new();
    for g in &t.list {
        let mut last: Option<(f64, &str)> = None;
        for id in &g.ids {
            if seen.contains(&id.as_str()) {
                problems.push(format!("{id} is listed twice"));
            }
            seen.push(id);
            let Some(m) = t.materials.get(id) else {
                problems.push(format!("{id} (group {}) is not a material", g.group));
                continue;
            };
            if let (Some(r), Some((before, prev))) = (m.rating, last)
                && r > before
            {
                problems.push(format!(
                    "{}: {id} (rating {r}) comes after {prev} (rating {before}); a group goes from the easiest to the hardest",
                    g.group
                ));
            }
            if let Some(r) = m.rating {
                last = Some((r, id));
            }
        }
    }
    for id in t.materials.keys() {
        if !seen.contains(&id.as_str()) {
            problems.push(format!("{id} is in no list group"));
        }
    }
    if !t.materials.contains_key(&t.default) {
        problems.push(format!("the default {} is not a material", t.default));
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
            out.push(format!("{id} bend_k row {}: bad factors", i + 1));
        }
        let rises = match (i.checked_sub(1).and_then(|p| m.bend_k.get(p)), k.up_to) {
            (Some(p), Some(u)) => p.up_to.is_some_and(|before| u > before),
            (Some(p), None) => p.up_to.is_some(),
            (None, u) => u.is_none_or(|u| u > 0.0),
        };
        if !rises {
            out.push(format!("{id} bend_k row {}: thickness not rising", i + 1));
        }
    }
    match &m.bend_source {
        Some(s) => {
            let known = sources_of(rules, "MACH-SHEET-BEND");
            if !s.contains("p. ") || !known.iter().any(|(n, _)| s.starts_with(n.as_str())) {
                out.push(format!(
                    "{id} bend_source: '{s}' is not a source of MACH-SHEET-BEND with its page"
                ));
            }
        }
        None if !m.bend_k.is_empty() => out.push(format!("{id}: bend_k without bend_source")),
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
            None => out.push(format!(
                "{id} {field}: '{part}' does not start with a source of MACH-MATERIAL ({})",
                known
                    .iter()
                    .map(|(n, _)| n.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
            Some((name, true)) if !part.contains("p. ") => out.push(format!(
                "{id} {field}: '{part}' cites the book {name} without its printed page (p. or pp.)"
            )),
            Some(_) => {}
        }
    }
    out
}
