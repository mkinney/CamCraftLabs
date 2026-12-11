//! What SolidCraft's install dialog and menus show of the manifest (CamCraftLabs#307): the
//! summary, the folder request, the entries' names and texts and the ribbon tab.

use machinability_plugin::WORK_GRANT;
use machinability_plugin::manifest::{
    COMMANDS, DESCRIPTION, ENTRIES, FIX_BUTTONS, RIBBON_TAB, entry_text, manifest,
};
use serde_json::Value;

fn m() -> Value {
    manifest("1.2.3").expect("manifest")
}

fn entries() -> Vec<Value> {
    m()["runtime"]["entries"]
        .as_array()
        .expect("entries")
        .clone()
}

#[test]
fn the_summary_says_what_it_does_what_fix_does_and_the_privacy_line_last() {
    assert_eq!(m()["description"], DESCRIPTION);
    let sentences: Vec<&str> = DESCRIPTION.split_inclusive(". ").map(str::trim).collect();
    assert_eq!(
        sentences,
        [
            "Rates how easy the open design is to mill on a 3-axis mill: a score, the setups and each finding on its faces.",
            "Fix rounds sharp inside corners to your tool radius, as normal undoable fillets.",
            "Runs on your computer; no network access.",
        ]
    );
    // SolidCraft 0.60.2: at most 240 printable characters, no line break.
    assert!(DESCRIPTION.chars().count() <= 240, "{}", DESCRIPTION.len());
    assert!(!DESCRIPTION.chars().any(char::is_control));
    // The old run-on tail is gone.
    assert!(!DESCRIPTION.contains("CamCraftLabs"));
}

/// The dialog shows a folder request as `<name> (read and write)` and nothing else of it, so the
/// name is the plugin's only words beside the folder box.
#[test]
fn the_folder_request_is_named_for_what_it_is_for() {
    let files = &m()["runtime"]["permissions"]["files"];
    assert_eq!(files.as_array().map(Vec::len), Some(1));
    assert_eq!(files[0]["name"], WORK_GRANT);
    for word in ["work", "folder", "step"] {
        assert!(WORK_GRANT.contains(word), "{WORK_GRANT}");
    }
    // SolidCraft's grant id: 1 to 64 lowercase letters, digits and dashes, no dash at an end.
    assert!((1..=64).contains(&WORK_GRANT.len()));
    assert!(
        WORK_GRANT
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    );
    assert!(!WORK_GRANT.starts_with('-') && !WORK_GRANT.ends_with('-'));
    // A grant has only name, read and write in SolidCraft 0.60.2 (no reason, no default path).
    let keys: Vec<&String> = files[0].as_object().expect("grant").keys().collect();
    assert_eq!(keys, ["name", "read", "write"]);
}

#[test]
fn every_entry_has_a_human_name_and_a_one_line_text() {
    let all = entries();
    assert_eq!(all.len(), ENTRIES.len());
    for (e, (name, title, text)) in all.iter().zip(ENTRIES) {
        assert_eq!(e["name"], name);
        assert_eq!(e["input_schema"]["title"], title, "{name}");
        assert_eq!(e["input_schema"]["description"], text, "{name}");
        assert!(!title.is_empty() && title.len() <= 80, "{name}");
        assert!(text.ends_with('.') && !text.contains('\n'), "{name}");
        assert!(text.len() <= 160, "{name}: {}", text.len());
    }
    let titles: Vec<&str> = ENTRIES.iter().map(|(_, t, _)| *t).collect();
    for want in [
        "Rate this design",
        "Show a finding",
        "Settings",
        "Fix this corner",
        "Fix all like this",
        "Fix all sharp corners",
    ] {
        assert!(titles.contains(&want), "{want}");
    }
    let mut unique = titles.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), titles.len(), "two entries share a name");
}

/// SolidCraft leaves an entry that the panel names and that has no menu or ribbon slot out of
/// the Plugins menu and the Model tab's Plugins group; its text says it is the panel's.
#[test]
fn the_panel_only_entries_say_so() {
    let m = m();
    let mut named_by_panel = Vec::new();
    for n in m["runtime"]["ui"]["panels"][0]["layout"]["nodes"]
        .as_array()
        .expect("nodes")
    {
        for b in n["widget"]["toolbar"].as_array().into_iter().flatten() {
            named_by_panel.push(b["entry"].as_str().expect("entry").to_string());
        }
        if let Some(s) = n["widget"]["table"]["on_select"].as_str() {
            named_by_panel.push(s.to_string());
        }
    }
    let mut panel_only = Vec::new();
    for e in entries() {
        let name = e["name"].as_str().expect("name");
        let slots = e["slots"].as_array().map_or(0, Vec::len);
        let text = e["input_schema"]["description"].as_str().expect("text");
        let only = named_by_panel.iter().any(|n| n == name) && slots == 0;
        assert_eq!(text.starts_with("Panel only: "), only, "{name}: {text}");
        if only {
            panel_only.push(name.to_string());
        }
    }
    assert_eq!(
        panel_only,
        ["show", "settings", "fix-row", "fix-like", "fix-all"]
    );
}

#[test]
fn the_panel_buttons_read_as_their_entries() {
    for (entry, label) in FIX_BUTTONS {
        assert_eq!(entry_text(entry).map(|(t, _)| t), Some(label), "{entry}");
    }
    assert_eq!(entry_text("nothing"), None);
}

/// The Design tab names of SolidCraft 0.60.2's `docs/plugins.md`, "Menu and ribbon entries": a
/// ribbon slot named for one of them is a group in that tab; any other name goes to the Plugins
/// tab. The dialog's "(unrecognized tabs appear under Plugins)" is SolidCraft's fixed text after
/// every ribbon line, whatever the tab.
#[test]
fn the_ribbon_buttons_are_in_a_tab_solidcraft_knows() {
    const DESIGN_TABS: [&str; 10] = [
        "Model",
        "Surface",
        "Assemble",
        "Insert",
        "Inspect",
        "Manage",
        "View",
        "Sketch",
        "Sheet Metal",
        "Weldments",
    ];
    assert!(DESIGN_TABS.contains(&RIBBON_TAB));
    // The Model tab is where every plugin entry already has a button: not a group of its own.
    assert_ne!(RIBBON_TAB, "Model");
    let mut with_slots = Vec::new();
    for e in entries() {
        for s in e["slots"].as_array().into_iter().flatten() {
            assert_eq!(s["kind"], "ribbon");
            assert_eq!(s["name"], RIBBON_TAB);
            assert_eq!(s["label"], e["input_schema"]["title"]);
            with_slots.push(e["name"].as_str().expect("name").to_string());
        }
    }
    assert_eq!(with_slots, ["rate", "fix"]);
}

/// The guide's Install section: it explains what the dialog cannot (CamCraftLabs#307).
const GUIDE: &str = include_str!("../../../docs/machinability-plugin.md");

/// The first two cells of each guide table row whose first cell is a code span.
fn guide_rows() -> Vec<(&'static str, &'static str)> {
    GUIDE
        .lines()
        .filter_map(|l| {
            let (id, rest) = l.strip_prefix("| `")?.split_once("` | ")?;
            Some((id, rest.split(" | ").next()?))
        })
        .collect()
}

#[test]
fn the_guide_names_each_entry_as_the_manifest_does() {
    let rows = guide_rows();
    for (name, title, _) in ENTRIES {
        let found: Vec<&str> = rows
            .iter()
            .filter(|(id, _)| *id == name)
            .map(|(_, n)| *n)
            .collect();
        assert_eq!(found, [title], "guide entries row of `{name}`");
    }
}

#[test]
fn the_guide_gives_a_reason_for_each_requested_command() {
    let rows = guide_rows();
    let m = m();
    let listed: Vec<&str> = m["runtime"]["commands"]
        .as_array()
        .expect("commands")
        .iter()
        .map(|c| c.as_str().expect("command"))
        .collect();
    assert_eq!(listed, COMMANDS);
    for command in COMMANDS {
        let why: Vec<&str> = rows
            .iter()
            .filter(|(id, _)| *id == command)
            .map(|(_, w)| *w)
            .collect();
        assert_eq!(why.len(), 1, "guide commands row of `{command}`");
        assert!(why[0].len() > 10, "`{command}`: {}", why[0]);
    }
    assert!(GUIDE.contains(&format!("A folder `{WORK_GRANT}`, read and write.")));
}
