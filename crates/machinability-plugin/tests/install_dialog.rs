//! What SolidCraft's install dialog and menus show of the manifest (CamCraftLabs#307): the
//! summary, the folder request, the entries' names and texts and the ribbon tab.

use machinability::holefix::Action;
use machinability_plugin::manifest::{
    COMMANDS, ENTRIES, FIX_BUTTONS, HOLE_BUTTONS, PART_BUTTONS, RIBBON_TAB, STEP_BUTTONS, STEP_FIX,
    TOP_BUTTONS, description, entry_text, manifest,
};
use machinability_plugin::text::t;
use machinability_plugin::{WORK_GRANT, fixmore, ways};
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
    let text = description();
    assert_eq!(m()["description"], text);
    let sentences: Vec<&str> = text.split_inclusive(". ").map(str::trim).collect();
    assert_eq!(
        sentences,
        [
            "Rates how easy the open design is to mill on a 3-axis mill: a score, the setups and each finding on its faces.",
            "Fix rounds sharp corners and fixes holes and small radii, as normal undoable edits.",
            "Runs on your computer; no network access.",
        ]
    );
    // SolidCraft 0.60.2: at most 240 printable characters, no line break.
    assert!(text.chars().count() <= 240, "{}", text.len());
    assert!(!text.chars().any(char::is_control));
    // The old run-on tail is gone.
    assert!(!text.contains("CamCraftLabs"));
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
        let (title, text) = (t(title), t(text));
        assert_eq!(e["name"], name);
        // The form of `rate` is what **Settings** opens, and its title says so (CamCraftLabs#1505).
        let form = if name == "rate" {
            t("entry.settings.title")
        } else {
            title
        };
        assert_eq!(e["input_schema"]["title"], form, "{name}");
        assert_eq!(e["input_schema"]["description"], text, "{name}");
        assert!(!title.is_empty() && title.len() <= 80, "{name}");
        assert!(text.ends_with('.') && !text.contains('\n'), "{name}");
        assert!(text.len() <= 160, "{name}: {}", text.len());
    }
    // The names of CamCraftLabs#307, in its order of the entries, with `rate` under the one name
    // of the check (CamCraftLabs#1505). `fix` is the one that differs: the issue has "Fix this
    // corner", but both finding numbers of its dialog default to 0, which is every sharp corner
    // (CamCraftLabs#309, item (d)).
    for (entry, title) in [
        ("rate", "Check part"),
        ("show", "Show a finding"),
        ("settings", "Settings"),
        ("fix", "Fix sharp corners"),
        ("fix-row", "Fix the chosen row"),
        ("fix-like", "Fix all like this"),
        ("fix-all", "Fix all sharp corners"),
        ("fix-relieve-diagonal", "Relieve the corners"),
        ("fix-relieve-side", "Relieve to one side"),
    ] {
        assert_eq!(entry_text(entry).map(|(t, _)| t), Some(title), "{entry}");
    }
    let fix = all.iter().find(|e| e["name"] == "fix").expect("fix");
    for number in ["finding", "like"] {
        assert_eq!(fix["input_schema"]["properties"][number]["default"], 0);
    }
    let titles: Vec<&str> = ENTRIES.iter().map(|(_, id, _)| t(id)).collect();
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
        // A fix that **Fix this** or **Fix chosen** calls has no button of its own: `host_ui` keeps it
        // out of the menus (CamCraftLabs#1498).
        // `fix-finding` is hidden too, but scripts and agents call it. They call `rate` too, and the
        // form of `settings` runs it (CamCraftLabs#1546).
        let hidden = e["host_ui"] == false && name != "fix-finding";
        let named = name != "rate" && named_by_panel.iter().any(|n| n == name);
        let only = (hidden || named) && slots == 0;
        assert_eq!(text.starts_with("Panel only: "), only, "{name}: {text}");
        if only {
            panel_only.push(name.to_string());
        }
    }
    assert_eq!(
        panel_only,
        [
            "show",
            "fix-row",
            "fix-like",
            "fix-all",
            "fix-relieve-diagonal",
            "fix-relieve-side",
            "show-all",
            "step-back",
            "step-next",
            "step-why",
            "step-other",
            "fix-through",
            "fix-shorten",
            "fix-smaller-drill",
            "fix-larger-drill",
            "fix-grow-radius",
            "fix-chamfer-edge",
            "fix-widen-slot",
            "make-it-ask"
        ]
    );
}

/// The panel's buttons read as their entries, except **Fix chosen**, **Fix all like it** and
/// the top row's **Check part**, which have the panel's own words (CamCraftLabs#309).
#[test]
fn the_panel_buttons_read_as_their_entries() {
    let shown = |(entry, label): (&'static str, &'static str)| (entry, t(label));
    assert_eq!(shown(FIX_BUTTONS[0]), ("fix-row", "Fix chosen"));
    assert_eq!(shown(FIX_BUTTONS[1]), ("fix-like", "Fix all like it"));
    // CamCraftLabs#1386: Fix this calls `fix`, whose dialog rounds corners.
    assert_eq!(shown(STEP_FIX[0]), ("fix", "Fix this"));
    // **Fix all corners** is short: two buttons fit in a row of the panel (CamCraftLabs#1498).
    let same = PART_BUTTONS[1..].iter().chain(&HOLE_BUTTONS);
    for (entry, label) in same.chain(&STEP_BUTTONS) {
        assert_eq!(entry_text(entry).map(|(t, _)| t), Some(t(label)), "{entry}");
    }
    // The top row's entries, in order, are checked in tests/tapped.rs (CamCraftLabs#616).
    assert_eq!(t(TOP_BUTTONS[0].1), "Check part");
    // CamCraftLabs#312: one entry per hole or radius action, `fix-<id>`, named as the action, then
    // the two corner reliefs (CamCraftLabs#1285).
    let reliefs = [ways::DIAGONAL, ways::SIDE];
    assert_eq!(HOLE_BUTTONS.len() + reliefs.len(), Action::ALL.len());
    for ((entry, label), a) in HOLE_BUTTONS.into_iter().zip(Action::ALL) {
        assert_eq!(entry, fixmore::entry(a));
        assert_eq!(t(label), a.title());
        assert_eq!(fixmore::action_of_entry(entry), Some(a));
    }
    for (entry, a) in reliefs.into_iter().zip(&Action::ALL[HOLE_BUTTONS.len()..]) {
        assert_eq!(entry, fixmore::entry(*a));
        assert_eq!(fixmore::action_of_entry(entry), Some(*a));
    }
    assert_eq!(fixmore::action_of_entry("fix-row"), None);
    // No drill-point button: its cone cut does not read back (CamCraftLabs#355 review).
    assert_eq!(fixmore::action_of_entry("fix-drill-point"), None);
    assert_eq!(entry_text("fix-drill-point"), None);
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
            with_slots.push((
                e["name"].as_str().expect("name").to_string(),
                s["label"].as_str().expect("label").to_string(),
            ));
        }
    }
    // Short ribbon labels (CamCraftLabs#309, #384); the menu and dialog keep the full names.
    assert_eq!(
        with_slots,
        [
            ("settings".to_string(), "Check part".to_string()),
            ("fix".to_string(), "Fix corners".to_string()),
            ("intent-edit".to_string(), "Intent".to_string())
        ]
    );
    assert_eq!(entry_text("rate").map(|(t, _)| t), Some("Check part"));
    assert_eq!(entry_text("fix").map(|(t, _)| t), Some("Fix sharp corners"));
}

/// SolidCraft gives every entry a button in the Model tab's Plugins group, except the entries
/// only the panel names and those with `model_group: false`; with no ribbon slot label the button
/// shows the entry's id (`docs/plugins.md`, "Button and menu labels"). `fix-finding` has no button
/// (CamCraftLabs#1498): it asks for a finding's number, which the panel never shows.
#[test]
fn no_button_shows_an_entry_id() {
    let m = m();
    let rt = &m["runtime"];
    let panel = serde_json::to_string(&rt["ui"]).expect("ui");
    let mut buttons = Vec::new();
    for e in entries() {
        let name = e["name"].as_str().expect("name");
        let slots = e["slots"].as_array().cloned().unwrap_or_default();
        let only_panel = panel.contains(&format!("\"{name}\"")) && slots.is_empty();
        if only_panel || e["model_group"] == false || e["host_ui"] == false {
            continue;
        }
        let label = slots
            .iter()
            .find(|s| s["kind"] == "ribbon")
            .and_then(|s| s["label"].as_str())
            .unwrap_or(name);
        assert_ne!(label, name, "the button of `{name}` shows its id");
        assert!(!label.contains('-') && label.len() <= 80, "{label}");
        buttons.push(label.to_string());
    }
    // `set-intent` and `intent` have `model_group: false` (CamCraftLabs#395); **Intent** is
    // `intent-edit`, which opens `set-intent` filled with the design's intent (CamCraftLabs#396).
    assert_eq!(buttons, ["Check part", "Fix corners", "Intent"]);
    let all = entries();
    let finding = all.iter().find(|e| e["name"] == "fix-finding");
    let finding = finding.expect("agents still call it");
    assert_eq!(finding["host_ui"], false);
    assert!(finding.get("slots").is_none(), "{finding}");
    // The dialog of the install keeps the entry's full name.
    assert_eq!(
        entry_text("fix-finding").map(|(t, _)| t),
        Some("Fix a hole or a small radius")
    );
}

/// The guide's Install section: it explains what the dialog cannot (CamCraftLabs#307).
const GUIDE: &str = include_str!("../../../docs/machinability-plugin.md");

/// The rows of the guide table whose header line is `header`, each as its cells; the first cell
/// is a code span, given without its backticks. Only that one table is read, so an entry and a
/// command of the same name cannot be mixed up.
fn guide_table(header: &str) -> Vec<Vec<&'static str>> {
    let mut lines = GUIDE.lines().skip_while(|l| *l != header).skip(2);
    let mut rows = Vec::new();
    while let Some(l) = lines.next().filter(|l| l.starts_with('|')) {
        let cells: Vec<&str> = l.trim_matches('|').split(" | ").map(str::trim).collect();
        rows.push(cells);
    }
    assert!(!rows.is_empty(), "no guide table `{header}`");
    for r in &mut rows {
        r[0] = r[0].trim_matches('`');
    }
    rows
}

fn guide_entries() -> Vec<Vec<&'static str>> {
    guide_table("| Entry | Name | What it does |")
}

fn guide_commands() -> Vec<Vec<&'static str>> {
    guide_table("| Command | Why |")
}

/// The cells of the row of `id`, which must be the only one.
fn row<'a>(rows: &'a [Vec<&'static str>], id: &str) -> &'a [&'static str] {
    let found: Vec<&Vec<&str>> = rows.iter().filter(|r| r[0] == id).collect();
    assert_eq!(found.len(), 1, "guide row of `{id}`");
    found[0]
}

#[test]
fn the_guide_names_each_entry_as_the_manifest_does() {
    let rows = guide_entries();
    assert_eq!(rows.len(), ENTRIES.len());
    for (name, title, _) in ENTRIES {
        let title = t(title);
        assert_eq!(row(&rows, name)[1], title, "guide entries row of `{name}`");
    }
}

/// SolidCraft 0.60.2 (`docs/plugins.md`, "Menu and ribbon entries") lists every entry in the
/// Plugins menu except one that a docked panel names and that has no slot; `model_group: false`
/// keeps only the Model tab's button away. So the guide says "Plugins menu" for every entry that
/// is not panel-only (the `changed` listener too) and never "no menu row" (#317 review).
#[test]
fn the_guide_says_which_entries_are_in_the_plugins_menu() {
    let rows = guide_entries();
    for e in entries() {
        let name = e["name"].as_str().expect("name");
        let text = row(&rows, name)[2];
        let panel_only = e["input_schema"]["description"]
            .as_str()
            .expect("text")
            .starts_with("Panel only: ");
        assert_eq!(
            text.starts_with("Panel only: "),
            panel_only,
            "{name}: {text}"
        );
        // `fix-finding` is for agents and scripts: `host_ui: false` keeps it out (#1498).
        // `rate` is for them too; the form of `settings` runs it, and the panel names it (#1546).
        let in_menu = !panel_only && e["host_ui"] != false && name != "rate";
        assert_eq!(text.contains("Plugins menu"), in_menu, "{name}: {text}");
        assert!(!text.contains("no menu row"), "{name}: {text}");
    }
    let changed = entries()
        .into_iter()
        .find(|e| e["name"] == "changed")
        .expect("changed");
    assert_eq!(changed["model_group"], false);
    assert!(changed.get("slots").is_none());
}

#[test]
fn the_guide_gives_a_reason_for_each_requested_command() {
    let rows = guide_commands();
    assert_eq!(rows.len(), COMMANDS.len());
    // The install line's count is the manifest's: it must not drift when a command is added
    // (CamCraftLabs#1085 found the line one behind the manifest).
    assert!(
        GUIDE.contains(&format!(
            "**Use of {} SolidCraft commands**",
            COMMANDS.len()
        )),
        "the guide's install line counts the manifest's commands"
    );
    let m = m();
    let listed: Vec<&str> = m["runtime"]["commands"]
        .as_array()
        .expect("commands")
        .iter()
        .map(|c| c.as_str().expect("command"))
        .collect();
    assert_eq!(listed, COMMANDS);
    for command in COMMANDS {
        let why = row(&rows, command)[1];
        // A reason is a phrase of its own, not the command's name again.
        assert!(why.split_whitespace().count() >= 4, "`{command}`: {why}");
        assert!(!why.contains(command), "`{command}`: {why}");
    }
    assert!(GUIDE.contains(&format!("A folder `{WORK_GRANT}`, read and write.")));
}

/// The guide holds the words the dialog cannot: the summary quoted word for word, the work
/// folder's reason and a suggested folder, and the Install from URL path with the build that
/// added it and the sourced Mac App Store exception (CamCraftLabs#307: the manifest format has
/// no field for a folder's reason or a default path, the summary is at most 240 characters on
/// one line, and the #407 review asked for the install line's version gate and App Store
/// clause to carry their sources).
#[test]
fn the_guide_quotes_the_summary_and_explains_the_folder() {
    assert!(
        GUIDE.contains(description()),
        "the guide quotes the summary word for word"
    );
    assert!(
        GUIDE.contains("it exports the open design to a STEP file here and rates it"),
        "the guide gives the work folder's reason"
    );
    assert!(
        GUIDE.contains("Documents/SolidCraft/machinability-work"),
        "the guide suggests a folder to pick"
    );
    assert!(
        GUIDE.contains("Install from URL"),
        "the guide names the Install from URL path"
    );
    // The form is older than every build the plugin supports, and the App Store exception has
    // a source, so the line cannot drift back to an unsourced version gate.
    assert!(
        GUIDE.contains("0.52.0"),
        "the guide names the first build with the form"
    );
    assert!(
        GUIDE.contains("from_addresses()"),
        "the guide cites the source of the Mac App Store exception"
    );
}
