//! Tidy history (CamCraftLabs#989): a plan that gives each step with a default name ("Extrude7",
//! "Sketch12") a name from the body it makes or changes ("Table, cut 3"), puts each run of steps
//! of one body that follow each other in a timeline folder named after the body, and lists the
//! steps with a warning, with what to do about it. Names the user gave, existing folders, steps
//! after the timeline marker, and linked or imported parts are left as they are; nothing is
//! reordered and no shape changes.
//!
//! How it reads the design: `document.inspect` (`timeline: "summary"` gives each step's id, name,
//! type and warning, and `timeline_folders`; `bodies: true` gives the step that made each body)
//! and `timeline.inspect` of each step that is not a sketch (its `definition` names the bodies it
//! changes and the sketch it uses). The plan is applied with `timeline.rename` and
//! `timeline.group` (tidy_check.rs keeps it between the preview and Apply, and checks the
//! bodies after it).
//! Provenance: our own code against SolidCraft's command schemas (`document.inspect`,
//! `timeline.inspect`, `timeline.rename`, `timeline.group`; Apache-2.0), v0.67.0 to v0.68.0.

use crate::tidy_check::{Advice, advice};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

/// The most steps that one preview reads with `timeline.inspect`, and the most renames and
/// folders of one Apply: with the dozen other calls of a run it stays below the 256 calls that
/// SolidCraft allows ([`crate::manifest::HOST_CALLS`]). A larger design is refused with the reason.
pub const MAX_TIDY: usize = 230;
/// SolidCraft's longest feature and folder name (its `NewName` and `FolderName`), characters.
pub const MAX_NAME: usize = 128;
/// The longest body name a new name keeps, so that the step's word and number still fit.
const BODY_CHARS: usize = 96;

/// Step types that are linked or imported parts, or not part features: left alone.
const LEFT_ALONE: [&str; 6] = [
    "Import",
    "Link",
    "Insert",
    "Component",
    "BodyTransfer",
    "Newer",
];

/// One step of the timeline as the plan sees it.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub id: u64,
    pub name: String,
    /// The type as `document.inspect` gives it (`ExtrudeFeature`, `Sketch`).
    pub kind: String,
    pub warning: Option<String>,
    /// In a timeline folder already.
    pub in_folder: bool,
    /// After the timeline marker.
    pub rolled_back: bool,
}

impl Step {
    pub fn is_sketch(&self) -> bool {
        self.kind == "Sketch"
    }
    /// A step that sets up a later one: a sketch or construction geometry.
    pub fn is_setup(&self) -> bool {
        self.is_sketch()
            || ["Construction", "Plane", "Axis", "Point"]
                .iter()
                .any(|w| self.kind.contains(w))
    }
    /// Linked or imported parts, which the plan leaves as they are.
    pub fn left_alone(&self) -> bool {
        LEFT_ALONE.iter().any(|w| self.kind.contains(w))
    }
    /// A step the plan may rename or put in a folder.
    fn movable(&self) -> bool {
        !self.in_folder && !self.rolled_back && !self.left_alone()
    }
}

/// The steps of a `document.inspect` reply with `timeline: "summary"`, in timeline order.
pub fn steps(doc: &Value) -> Vec<Step> {
    let foldered: HashSet<u64> = doc
        .get("timeline_folders")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|f| f.get("features").and_then(Value::as_array))
        .flatten()
        .filter_map(Value::as_u64)
        .collect();
    let rows = doc.get("timeline").and_then(Value::as_array);
    rows.into_iter()
        .flatten()
        .filter_map(|r| {
            let id = r.get("id")?.as_u64()?;
            let text = |k: &str| r.get(k).and_then(Value::as_str).map(String::from);
            Some(Step {
                id,
                name: text("name")?,
                kind: text("type").unwrap_or_default(),
                warning: text("warning").filter(|w| !w.trim().is_empty()),
                in_folder: foldered.contains(&id),
                rolled_back: r.get("rolled_back").and_then(Value::as_bool) == Some(true),
            })
        })
        .collect()
}

/// The `timeline.inspect` calls of a preview: one per step that is not a sketch, is not after the
/// marker and is not left alone. `Err` with the count when there are more than [`MAX_TIDY`].
pub fn inspect_calls(steps: &[Step]) -> Result<Vec<Value>, usize> {
    let calls: Vec<Value> = steps
        .iter()
        .filter(|s| !s.is_sketch() && !s.rolled_back && !s.left_alone())
        .map(|s| json!({"feature": s.id}))
        .collect();
    if calls.len() > MAX_TIDY {
        return Err(calls.len());
    }
    Ok(calls)
}

/// The body each step makes or changes, by step id: the first body it made (`bodies`), else the
/// first that its definition names; a sketch takes the body of the first later step that uses
/// it. A step with none: a set-up step (sketch, plane, axis, point) takes the body of the next
/// step that has one, any other step (a fillet that names no body) the body of the step before
/// it; what is left takes the next body, else the one before.
pub fn bodies_of(doc: &Value, steps: &[Step], details: &[Value]) -> HashMap<u64, String> {
    let mut made: HashMap<u64, String> = HashMap::new();
    for b in doc
        .get("bodies")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if let (Some(f), Some(n)) = (
            b.get("feature").and_then(Value::as_u64),
            b.get("name").and_then(Value::as_str),
        ) {
            made.entry(f).or_insert_with(|| n.to_string());
        }
    }
    let defs: HashMap<u64, &Value> = details
        .iter()
        .filter_map(|d| Some((d.get("id")?.as_u64()?, d.get("definition")?)))
        .collect();
    let mut body: HashMap<u64, String> = HashMap::new();
    for s in steps {
        let named = defs.get(&s.id).and_then(|d| named_body(d));
        if let Some(b) = made.get(&s.id).cloned().or(named) {
            body.insert(s.id, b);
        }
    }
    for s in steps.iter().filter(|s| s.is_sketch()) {
        let user = steps.iter().find(|u| {
            defs.get(&u.id)
                .and_then(|d| d.get("sketch"))
                .is_some_and(|k| k.as_u64() == Some(s.id) || k.as_str() == Some(&s.name))
        });
        if let Some(b) = user.and_then(|u| body.get(&u.id)).cloned() {
            body.insert(s.id, b);
        }
    }
    fill(steps, &mut body, true, &Step::is_setup);
    fill(steps, &mut body, false, &|s: &Step| !s.is_setup());
    fill(steps, &mut body, true, &|_: &Step| true);
    fill(steps, &mut body, false, &|_: &Step| true);
    body
}

/// Gives each step that `which` picks and that has no body the body of the nearest step after it
/// (`from_next`) or before it that has one.
fn fill(
    steps: &[Step],
    body: &mut HashMap<u64, String>,
    from_next: bool,
    which: &dyn Fn(&Step) -> bool,
) {
    let order: Box<dyn Iterator<Item = &Step>> = if from_next {
        Box::new(steps.iter().rev())
    } else {
        Box::new(steps.iter())
    };
    let mut carry: Option<String> = None;
    for s in order {
        match body.get(&s.id) {
            Some(b) => carry = Some(b.clone()),
            None if which(s) => {
                if let Some(b) = &carry {
                    body.insert(s.id, b.clone());
                }
            }
            None => {}
        }
    }
}

/// The first body a feature's definition names: `body`, `target` (when it is a body name),
/// `targets`, `target_bodies`, `bodies`, `tool_bodies`, `body_names`.
fn named_body(def: &Value) -> Option<String> {
    let one = |k: &str| def.get(k).and_then(Value::as_str).map(String::from);
    let first = |k: &str| {
        def.get(k)
            .and_then(Value::as_array)
            .and_then(|a| a.iter().find_map(Value::as_str))
            .map(String::from)
    };
    one("body")
        .or_else(|| one("target"))
        .or_else(|| first("targets"))
        .or_else(|| first("target_bodies"))
        .or_else(|| first("bodies"))
        .or_else(|| first("tool_bodies"))
        .or_else(|| first("body_names"))
        .filter(|b| !b.trim().is_empty())
}

/// The type without `Feature`, in words: `RectangularPatternFeature` is "rectangular pattern".
pub fn type_words(kind: &str) -> String {
    let stem = kind.strip_suffix("Feature").unwrap_or(kind);
    let mut out = String::new();
    for c in stem.chars() {
        if c.is_uppercase() && !out.is_empty() {
            out.push(' ');
        }
        out.extend(c.to_lowercase());
    }
    out
}

/// Whether `name` is SolidCraft's default name for a step of type `kind`: its default prefix (the
/// type without `Feature`, or its first or last CamelCase word, such as `Plane` of
/// `ConstructionPlane`) and a number. A part of a word (`E1` for an extrude) is a name the user
/// gave, so it stays.
pub fn is_default_name(name: &str, kind: &str) -> bool {
    let letters = name.trim_end_matches(|c: char| c.is_ascii_digit());
    if letters.len() == name.len() || letters.is_empty() {
        return false;
    }
    if !letters.chars().all(|c| c.is_ascii_alphabetic()) {
        return false;
    }
    let stem = kind.strip_suffix("Feature").unwrap_or(kind);
    let upper = || {
        stem.char_indices()
            .filter(|(_, c)| c.is_uppercase())
            .map(|(i, _)| i)
    };
    let first_end = upper().find(|i| *i > 0).unwrap_or(stem.len());
    let last_start = upper().next_back().unwrap_or(0);
    [stem, &stem[..first_end], &stem[last_start..]]
        .iter()
        .any(|w| w.eq_ignore_ascii_case(letters))
}

/// The word of a step in its new name: "cut" for an extrude or revolve that cuts, else its type.
fn word(s: &Step, def: Option<&Value>) -> String {
    let op = def
        .and_then(|d| d.get("operation"))
        .and_then(Value::as_str)
        .unwrap_or_default();
    if op.eq_ignore_ascii_case("cut") {
        return "cut".into();
    }
    type_words(&s.kind)
}

/// A rename of the plan.
#[derive(Debug, Clone, PartialEq)]
pub struct Rename {
    pub feature: u64,
    pub from: String,
    pub to: String,
}

/// A new folder of the plan.
#[derive(Debug, Clone, PartialEq)]
pub struct Folder {
    pub name: String,
    pub features: Vec<u64>,
}

/// The whole plan of a design.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Plan {
    pub renames: Vec<Rename>,
    pub folders: Vec<Folder>,
    pub warnings: Vec<Advice>,
}

fn clip(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// The new names: "<body>, <word> <n>", numbered per body and word in timeline order, never the
/// name of another step (in any letter case).
fn renames(
    steps: &[Step],
    body: &HashMap<u64, String>,
    defs: &HashMap<u64, &Value>,
) -> Vec<Rename> {
    let mut taken: HashSet<String> = steps.iter().map(|s| s.name.to_lowercase()).collect();
    let mut count: HashMap<(String, String), usize> = HashMap::new();
    let mut out = Vec::new();
    for s in steps.iter().filter(|s| !s.rolled_back && !s.left_alone()) {
        let Some(b) = body.get(&s.id) else { continue };
        let w = word(s, defs.get(&s.id).copied());
        let n = count.entry((b.clone(), w.clone())).or_insert(0);
        *n += 1;
        if !is_default_name(&s.name, &s.kind) {
            continue;
        }
        let to = loop {
            let name = clip(&format!("{}, {w} {n}", clip(b, BODY_CHARS)), MAX_NAME);
            if taken.insert(name.to_lowercase()) {
                break name;
            }
            *n += 1;
        };
        out.push(Rename {
            feature: s.id,
            from: s.name.clone(),
            to,
        });
    }
    out
}

/// The folders: each run of two or more steps of one body that follow each other and that the
/// plan may move, when the design has steps of more than one body. A body with more than one run
/// gets "<body> (2)", "<body> (3)". A name of a folder the user has (`users`, lower case) is
/// skipped the same way.
fn folders(steps: &[Step], body: &HashMap<u64, String>, users: &HashSet<String>) -> Vec<Folder> {
    let distinct: HashSet<&String> = steps.iter().filter_map(|s| body.get(&s.id)).collect();
    if distinct.len() < 2 {
        return Vec::new();
    }
    let mut runs: Vec<(String, Vec<u64>)> = Vec::new();
    let mut open = false;
    for s in steps {
        let b = body.get(&s.id).filter(|_| s.movable());
        match (b, runs.last_mut()) {
            (Some(b), Some((rb, ids))) if open && rb == b => ids.push(s.id),
            (Some(b), _) => {
                runs.push((b.clone(), vec![s.id]));
                open = true;
            }
            (None, _) => open = false,
        }
    }
    let mut seen: HashMap<String, usize> = HashMap::new();
    runs.into_iter()
        .filter(|(_, ids)| ids.len() >= 2)
        .map(|(b, features)| {
            let k = seen.entry(b.clone()).or_insert(0);
            let name = loop {
                *k += 1;
                let name = if *k == 1 {
                    clip(&b, MAX_NAME)
                } else {
                    format!("{} ({k})", clip(&b, BODY_CHARS))
                };
                if !users.contains(&name.to_lowercase()) {
                    break name;
                }
            };
            Folder { name, features }
        })
        .collect()
}

/// The names of the folders the design has, in lower case.
fn user_folders(doc: &Value) -> HashSet<String> {
    let folders = doc.get("timeline_folders").and_then(Value::as_array);
    folders
        .into_iter()
        .flatten()
        .filter_map(|f| f.get("name").and_then(Value::as_str))
        .map(str::to_lowercase)
        .collect()
}

/// The plan of a design from its `document.inspect` reply (summary timeline, bodies) and the
/// `timeline.inspect` replies of [`inspect_calls`].
pub fn plan(doc: &Value, details: &[Value]) -> Plan {
    let steps = steps(doc);
    let body = bodies_of(doc, &steps, details);
    let defs: HashMap<u64, &Value> = details
        .iter()
        .filter_map(|d| Some((d.get("id")?.as_u64()?, d.get("definition")?)))
        .collect();
    let warnings = steps
        .iter()
        .filter_map(|s| Some(advice(&s.name, s.warning.as_deref()?)))
        .collect();
    Plan {
        renames: renames(&steps, &body, &defs),
        folders: folders(&steps, &body, &user_folders(doc)),
        warnings,
    }
}
