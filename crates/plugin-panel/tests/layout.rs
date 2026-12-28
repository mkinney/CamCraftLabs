//! The shared layout (CamCraftLabs#575): the panel's declarations as plugin.json holds them, and
//! the WIT glue macros expanded against stand-ins of the WIT records SolidCraft's
//! `craft:plugin/ui` and `craft:plugin/types` interfaces generate.
//! Provenance: our own tests.

use plugin_panel::text::as_written;
use plugin_panel::{Cell, Widget as W, Workspace, declarations, table};
use serde_json::json;

const BUTTONS: [(&str, &str); 2] = [("check", "Check again"), ("settings", "Settings")];
const FIX: [(&str, &str); 1] = [("fix", "Fix it")];
const SEW: [Workspace; 1] = [Workspace {
    id: "demo",
    name: "Demo",
    icon: "ws_design",
    groups: &[("Save", &["report", "log"]), ("Set up", &["settings"])],
    on_enter: "changed",
    on_exit: "leave",
}];
const LAYOUT: [W; 7] = [
    W::Group(&[1, 2, 3, 5, 6]),
    W::Toolbar(&BUTTONS),
    table("/summary", "Summary"),
    W::Tabs(&[("Findings", 4)]),
    W::Table {
        bind: "/findings",
        label: "Findings: click one",
        on_select: Some("show"),
    },
    W::Switched(&FIX),
    W::List { bind: "/status" },
];

#[test]
fn declarations_write_every_node() {
    let d = declarations("demo", "Demo results", 720.0, &LAYOUT, &[], as_written);
    let p = &d["panels"][0];
    assert_eq!(d["ui_version"], 1);
    assert_eq!(d["workspaces"], json!([]));
    assert_eq!(p["id"], "demo");
    assert_eq!(p["title"], "Demo results");
    assert_eq!(p["zones"], json!(["right", "bottom"]));
    assert_eq!(p["default_height"], 720.0);
    // Else SolidCraft opens it in the workspace of another plugin after a restart, and in Design before
    // anything was pressed (CamCraftLabs#1498).
    assert_eq!(p["initially_visible"], false);
    assert_eq!(p["layout"]["root"], 0);
    let nodes = &p["layout"]["nodes"];
    assert_eq!(nodes[0], json!({"widget": {"group": [1, 2, 3, 5, 6]}}));
    assert_eq!(
        nodes[1],
        json!({"widget": {"toolbar": [
            {"label": "Check again", "icon": null, "entry": "check"},
            {"label": "Settings", "icon": null, "entry": "settings"}]}})
    );
    assert_eq!(
        nodes[2],
        json!({"widget": {"table": {"bind": "/summary", "row_id": "id",
            "columns": [{"key": "text", "label": "Summary", "unit": null}],
            "select": "none", "on_select": null, "on_edit": null}}})
    );
    assert_eq!(
        nodes[3],
        json!({"widget": {"tabs": [{"label": "Findings", "child": 4}]}})
    );
    assert_eq!(nodes[4]["widget"]["table"]["select"], "single");
    assert_eq!(nodes[4]["widget"]["table"]["on_select"], "show");
    assert_eq!(
        nodes[5],
        json!({"widget": {"toolbar": [{"label": "Fix it", "icon": null, "entry": "fix",
            "enabled": {"bind": "/on/fix"}}]}})
    );
    assert_eq!(
        nodes[6],
        json!({"widget": {"item-list": {"bind": "/status", "on_select": null}}})
    );
}

#[test]
fn a_workspace_has_its_ribbon_and_the_panel() {
    let d = declarations("results", "Results", 720.0, &LAYOUT, &SEW, as_written);
    assert_eq!(
        d["workspaces"],
        json!([{"id": "demo", "name": "Demo", "icon": "ws_design",
            "applies_to": ["part", "assembly"],
            "ribbon": [{"name": "Demo", "groups": [
                {"name": "Save", "entries": ["report", "log"]},
                {"name": "Set up", "entries": ["settings"]}]}],
            "panels": [["right", ["results"]]], "builtin_panels": ["browser"], "on_enter": "changed",
            "on_exit": "leave"}])
    );
    let w = &glue::describe(&LAYOUT, &SEW).workspaces[0];
    assert_eq!((w.id.as_str(), w.name.as_str()), ("demo", "Demo"));
    assert_eq!(w.icon, "ws_design");
    assert_eq!(
        w.applies_to,
        [wit::DesignKind::Part, wit::DesignKind::Assembly]
    );
    assert_eq!(w.ribbon.len(), 1);
    assert_eq!(w.ribbon[0].name, "Demo");
    let groups = w.ribbon[0].groups.iter();
    let groups: Vec<_> = groups.map(|g| (g.name.as_str(), g.entries.len())).collect();
    assert_eq!(groups, [("Save", 2), ("Set up", 1)]);
    assert_eq!(w.panels, [(wit::DockZone::Right, vec!["demo".to_string()])]);
    assert_eq!(w.builtin_panels, ["browser"]);
    assert_eq!(
        (w.on_enter.as_deref(), w.on_exit.as_deref()),
        (Some("changed"), Some("leave"))
    );
}

/// Stand-ins with the shapes wit-bindgen generates for SolidCraft's WIT (wit/plugin.wit of the
/// machinability plugin): the macros must compile against them as they do against the real ones.
mod wit {
    #[derive(Debug, PartialEq)]
    pub enum Widget {
        Group(Vec<u32>),
        Tabs(Vec<Tab>),
        Toolbar(Vec<ButtonSpec>),
        Table(TableSpec),
        ItemList(ListSpec),
        #[allow(dead_code)]
        Text(String),
    }
    #[derive(Debug, PartialEq)]
    pub struct Tab {
        pub label: String,
        pub child: u32,
    }
    #[derive(Debug, PartialEq)]
    pub struct ButtonSpec {
        pub label: String,
        pub icon: Option<String>,
        pub entry: String,
        pub enabled: Option<BindableBool>,
    }
    #[derive(Debug, PartialEq)]
    pub enum BindableBool {
        #[allow(dead_code)]
        Literal(bool),
        Bind(String),
    }
    #[derive(Debug, PartialEq)]
    pub enum DesignKind {
        Part,
        Assembly,
    }
    #[derive(Debug, PartialEq)]
    pub struct RibbonGroup {
        pub name: String,
        pub entries: Vec<String>,
    }
    #[derive(Debug, PartialEq)]
    pub struct RibbonTab {
        pub name: String,
        pub groups: Vec<RibbonGroup>,
    }
    #[derive(Debug, PartialEq)]
    pub struct WorkspaceSpec {
        pub id: String,
        pub name: String,
        pub icon: String,
        pub applies_to: Vec<DesignKind>,
        pub ribbon: Vec<RibbonTab>,
        pub panels: Vec<(DockZone, Vec<String>)>,
        pub builtin_panels: Vec<String>,
        pub on_enter: Option<String>,
        pub on_exit: Option<String>,
    }
    #[derive(Debug, PartialEq)]
    pub struct Column {
        pub key: String,
        pub label: String,
        pub unit: Option<String>,
    }
    #[derive(Debug, PartialEq)]
    pub enum SelectionMode {
        None,
        Single,
        #[allow(dead_code)]
        Multi,
    }
    #[derive(Debug, PartialEq)]
    pub struct TableSpec {
        pub bind: String,
        pub row_id: String,
        pub columns: Vec<Column>,
        pub select: SelectionMode,
        pub on_select: Option<String>,
        pub on_edit: Option<String>,
    }
    #[derive(Debug, PartialEq)]
    pub struct ListSpec {
        pub bind: String,
        pub on_select: Option<String>,
    }
    #[derive(Debug, PartialEq)]
    pub struct Node {
        pub widget: Widget,
    }
    #[derive(Debug, PartialEq)]
    pub struct Layout {
        pub root: u32,
        pub nodes: Vec<Node>,
    }
    #[derive(Debug, PartialEq)]
    pub enum DockZone {
        Right,
        Bottom,
    }
    #[derive(Debug, PartialEq)]
    pub struct PanelSpec {
        pub id: String,
        pub title: String,
        pub zones: Vec<DockZone>,
        pub layout: Layout,
    }
    #[derive(Debug, PartialEq)]
    pub struct Declarations {
        pub ui_version: u32,
        pub panels: Vec<PanelSpec>,
        pub workspaces: Vec<WorkspaceSpec>,
    }
    #[derive(Debug, PartialEq)]
    pub enum WitValue {
        #[allow(dead_code)]
        None,
        Flag(bool),
        Integer(i64),
        Number(f64),
        Text(String),
    }
    #[derive(Debug, PartialEq)]
    pub struct Datum {
        pub path: String,
        pub value: WitValue,
    }
}

mod glue {
    use super::wit::{
        BindableBool, ButtonSpec, Column, Datum, Declarations, DesignKind, DockZone, Layout,
        ListSpec, Node, PanelSpec, RibbonGroup, RibbonTab, SelectionMode, Tab, TableSpec, Widget,
        WitValue, WorkspaceSpec,
    };
    plugin_panel::wit_ui!();
    plugin_panel::wit_data!();

    pub fn describe(
        layout: &[plugin_panel::Widget],
        workspaces: &[plugin_panel::Workspace],
    ) -> Declarations {
        declarations(
            "demo",
            "Demo results",
            layout,
            workspaces,
            plugin_panel::text::as_written,
        )
    }

    pub fn data(cells: Vec<(String, plugin_panel::Cell)>) -> Vec<Datum> {
        to_wit(cells)
    }
}

#[test]
fn wit_ui_copies_the_layout_into_the_records() {
    use wit::{ButtonSpec, Column, DockZone, ListSpec, SelectionMode, Tab, TableSpec, Widget};
    let d = glue::describe(&LAYOUT, &[]);
    assert_eq!(d.ui_version, 1);
    assert!(d.workspaces.is_empty());
    let p = &d.panels[0];
    assert_eq!((p.id.as_str(), p.title.as_str()), ("demo", "Demo results"));
    assert_eq!(p.zones, vec![DockZone::Right, DockZone::Bottom]);
    assert_eq!(p.layout.root, 0);
    let w: Vec<&Widget> = p.layout.nodes.iter().map(|n| &n.widget).collect();
    assert_eq!(*w[0], Widget::Group(vec![1, 2, 3, 5, 6]));
    assert_eq!(
        *w[1],
        Widget::Toolbar(vec![
            ButtonSpec {
                label: "Check again".into(),
                icon: None,
                entry: "check".into(),
                enabled: None,
            },
            ButtonSpec {
                label: "Settings".into(),
                icon: None,
                entry: "settings".into(),
                enabled: None,
            },
        ])
    );
    let summary = TableSpec {
        bind: "/summary".into(),
        row_id: "id".into(),
        columns: vec![Column {
            key: "text".into(),
            label: "Summary".into(),
            unit: None,
        }],
        select: SelectionMode::None,
        on_select: None,
        on_edit: None,
    };
    assert_eq!(*w[2], Widget::Table(summary));
    assert_eq!(
        *w[3],
        Widget::Tabs(vec![Tab {
            label: "Findings".into(),
            child: 4
        }])
    );
    match w[4] {
        Widget::Table(t) => {
            assert_eq!(t.select, SelectionMode::Single);
            assert_eq!(t.on_select.as_deref(), Some("show"));
        }
        other => panic!("not a table: {other:?}"),
    }
    assert_eq!(
        *w[5],
        Widget::Toolbar(vec![ButtonSpec {
            label: "Fix it".into(),
            icon: None,
            entry: "fix".into(),
            enabled: Some(wit::BindableBool::Bind("/on/fix".into())),
        }])
    );
    let status = ListSpec {
        bind: "/status".into(),
        on_select: None,
    };
    assert_eq!(*w[6], Widget::ItemList(status));
}

#[test]
fn wit_ui_and_json_agree_on_every_node() {
    // The host checks that `describe` and plugin.json agree: the same node count and kinds.
    let json = declarations("demo", "Demo results", 720.0, &LAYOUT, &[], as_written);
    let wit = glue::describe(&LAYOUT, &[]);
    let nodes = json["panels"][0]["layout"]["nodes"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert_eq!(nodes.len(), wit.panels[0].layout.nodes.len());
    for (j, n) in nodes.iter().zip(&wit.panels[0].layout.nodes) {
        let kind = j["widget"]
            .as_object()
            .and_then(|o| o.keys().next().cloned());
        let want = match n.widget {
            wit::Widget::Group(_) => "group",
            wit::Widget::Tabs(_) => "tabs",
            wit::Widget::Toolbar(_) => "toolbar",
            wit::Widget::Table(_) => "table",
            // SolidCraft v0.75.0 `craft-plugin` `ui.rs` names the widgets in kebab case.
            wit::Widget::ItemList(_) => "item-list",
            wit::Widget::Text(_) => "text",
        };
        assert_eq!(kind.as_deref(), Some(want));
    }
}

#[test]
fn wit_data_copies_each_cell() {
    use wit::{Datum, WitValue};
    let got = glue::data(vec![
        ("/a".into(), Cell::Text("t".into())),
        ("/b".into(), Cell::Number(1.5)),
        ("/c".into(), Cell::Integer(-2)),
        ("/on/fix".into(), Cell::Flag(true)),
    ]);
    assert_eq!(
        got,
        vec![
            Datum {
                path: "/a".into(),
                value: WitValue::Text("t".into())
            },
            Datum {
                path: "/b".into(),
                value: WitValue::Number(1.5)
            },
            Datum {
                path: "/c".into(),
                value: WitValue::Integer(-2)
            },
            Datum {
                path: "/on/fix".into(),
                value: WitValue::Flag(true)
            },
        ]
    );
}
