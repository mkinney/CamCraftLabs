//! The shared layout (CamCraftLabs#575): the panel's declarations as plugin.json holds them, and
//! the WIT glue macros expanded against stand-ins of the WIT records SolidCraft's
//! `craft:plugin/ui` and `craft:plugin/types` interfaces generate.
//! Provenance: our own tests.

use plugin_panel::text::as_written;
use plugin_panel::{Cell, Widget as W, declarations, table};
use serde_json::json;

const BUTTONS: [(&str, &str); 2] = [("check", "Check again"), ("settings", "Settings")];
const COLUMNS: [(&str, &str); 2] = [("problem", "Problem"), ("fix", "Fix")];
const LAYOUT: [W; 6] = [
    W::Group(&[1, 2, 3, 5]),
    W::Toolbar(&BUTTONS),
    table("/summary", "Summary"),
    W::Tabs(&[("Findings", 4)]),
    W::Table {
        bind: "/findings",
        label: "Findings: click one",
        on_select: Some("show"),
    },
    W::Columns {
        bind: "/overview",
        columns: &COLUMNS,
        on_select: Some("show"),
    },
];

#[test]
fn declarations_write_every_node() {
    let d = declarations("demo", "Demo results", 720.0, &LAYOUT, as_written);
    let p = &d["panels"][0];
    assert_eq!(d["ui_version"], 1);
    assert_eq!(d["workspaces"], json!([]));
    assert_eq!(p["id"], "demo");
    assert_eq!(p["title"], "Demo results");
    assert_eq!(p["zones"], json!(["right", "bottom"]));
    assert_eq!(p["default_height"], 720.0);
    assert_eq!(p["layout"]["root"], 0);
    let nodes = &p["layout"]["nodes"];
    assert_eq!(nodes[0], json!({"widget": {"group": [1, 2, 3, 5]}}));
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
        json!({"widget": {"table": {"bind": "/overview", "row_id": "id",
            "columns": [{"key": "problem", "label": "Problem", "unit": null},
                {"key": "fix", "label": "Fix", "unit": null}],
            "select": "single", "on_select": "show", "on_edit": null}}})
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
        pub workspaces: Vec<String>,
    }
    #[derive(Debug, PartialEq)]
    pub enum WitValue {
        #[allow(dead_code)]
        None,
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
        ButtonSpec, Column, Datum, Declarations, DockZone, Layout, Node, PanelSpec, SelectionMode,
        Tab, TableSpec, Widget, WitValue,
    };
    plugin_panel::wit_ui!();
    plugin_panel::wit_data!();

    pub fn describe(layout: &[plugin_panel::Widget]) -> Declarations {
        declarations(
            "demo",
            "Demo results",
            layout,
            plugin_panel::text::as_written,
        )
    }

    pub fn data(cells: Vec<(String, plugin_panel::Cell)>) -> Vec<Datum> {
        to_wit(cells)
    }
}

#[test]
fn wit_ui_copies_the_layout_into_the_records() {
    use wit::{ButtonSpec, Column, DockZone, SelectionMode, Tab, TableSpec, Widget};
    let d = glue::describe(&LAYOUT);
    assert_eq!(d.ui_version, 1);
    assert!(d.workspaces.is_empty());
    let p = &d.panels[0];
    assert_eq!((p.id.as_str(), p.title.as_str()), ("demo", "Demo results"));
    assert_eq!(p.zones, vec![DockZone::Right, DockZone::Bottom]);
    assert_eq!(p.layout.root, 0);
    let w: Vec<&Widget> = p.layout.nodes.iter().map(|n| &n.widget).collect();
    assert_eq!(*w[0], Widget::Group(vec![1, 2, 3, 5]));
    assert_eq!(
        *w[1],
        Widget::Toolbar(vec![
            ButtonSpec {
                label: "Check again".into(),
                icon: None,
                entry: "check".into()
            },
            ButtonSpec {
                label: "Settings".into(),
                icon: None,
                entry: "settings".into()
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
    match w[5] {
        Widget::Table(t) => {
            let columns = t.columns.iter().map(|c| (c.key.as_str(), c.label.as_str()));
            assert_eq!(columns.collect::<Vec<_>>(), COLUMNS);
            assert_eq!(t.select, SelectionMode::Single);
            assert_eq!(t.on_select.as_deref(), Some("show"));
        }
        other => panic!("not a table: {other:?}"),
    }
}

#[test]
fn wit_ui_and_json_agree_on_every_node() {
    // The host checks that `describe` and plugin.json agree: the same node count and kinds.
    let json = declarations("demo", "Demo results", 720.0, &LAYOUT, as_written);
    let wit = glue::describe(&LAYOUT);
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
        ]
    );
}
