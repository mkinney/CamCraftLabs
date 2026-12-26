//! The component glue that both plugins' `ui-provider` share (CamCraftLabs#575): the layout's
//! constants and the panel's cells copied into SolidCraft's WIT records. Each plugin generates
//! its own WIT types with `wit_bindgen::generate!`, so the glue is a macro that a plugin expands
//! where those types are in scope; this crate itself needs no wit-bindgen.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.60.2.

/// Defines `fn table`, `fn widget(&plugin_panel::Widget, Lookup) -> Widget` and
/// `fn declarations(id, title, &[plugin_panel::Widget], Lookup) -> Declarations`, the panel as
/// `ui-provider.describe` returns it: one panel docked right or bottom, node 0 the root.
/// The `Lookup` gives the text of the title and of each label (`plugin_panel::text`).
///
/// Expand it where the WIT types `Declarations`, `PanelSpec`, `DockZone`, `Layout`, `Node`,
/// `Widget`, `Tab`, `ButtonSpec`, `TableSpec`, `Column` and `SelectionMode` are in scope (the
/// `craft:plugin/ui` interface).
#[macro_export]
macro_rules! wit_ui {
    () => {
        /// A table as the WIT record, with its (key, label) columns.
        fn table(
            bind: &str,
            columns: &[(&'static str, &'static str)],
            on_select: Option<&str>,
            text: $crate::text::Lookup,
        ) -> Widget {
            Widget::Table(TableSpec {
                bind: bind.into(),
                row_id: "id".into(),
                columns: columns
                    .iter()
                    .map(|&(key, label)| Column {
                        key: key.into(),
                        label: text(label).into(),
                        unit: None,
                    })
                    .collect(),
                select: match on_select {
                    Some(_) => SelectionMode::Single,
                    None => SelectionMode::None,
                },
                on_select: on_select.map(String::from),
                on_edit: None,
            })
        }

        /// One layout node as the WIT record, copied from the constants: no JSON, because
        /// SolidCraft calls `describe` before every entry, the listener's too, on its fixed fuel
        /// (CamCraftLabs#384).
        fn widget(w: &$crate::Widget, text: $crate::text::Lookup) -> Widget {
            match *w {
                $crate::Widget::Group(children) => Widget::Group(children.to_vec()),
                $crate::Widget::Tabs(tabs) => Widget::Tabs(
                    tabs.iter()
                        .map(|&(label, child)| Tab {
                            label: text(label).into(),
                            child,
                        })
                        .collect(),
                ),
                $crate::Widget::Toolbar(buttons) => Widget::Toolbar(
                    buttons
                        .iter()
                        .map(|&(entry, label)| ButtonSpec {
                            label: text(label).into(),
                            icon: None,
                            entry: entry.into(),
                        })
                        .collect(),
                ),
                $crate::Widget::Table {
                    bind,
                    label,
                    on_select,
                } => table(bind, &[("text", label)], on_select, text),
                $crate::Widget::Columns {
                    bind,
                    columns,
                    on_select,
                } => table(bind, columns, on_select, text),
            }
        }

        /// The panel `id` titled `title` with `layout`'s nodes, as plugin.json's `runtime.ui`
        /// has it (without the opening height, which the WIT records do not carry).
        fn declarations(
            id: &str,
            title: &'static str,
            layout: &[$crate::Widget],
            text: $crate::text::Lookup,
        ) -> Declarations {
            Declarations {
                ui_version: 1,
                panels: vec![PanelSpec {
                    id: id.into(),
                    title: text(title).into(),
                    zones: vec![DockZone::Right, DockZone::Bottom],
                    layout: Layout {
                        root: 0,
                        nodes: layout
                            .iter()
                            .map(|w| Node {
                                widget: widget(w, text),
                            })
                            .collect(),
                    },
                }],
                workspaces: Vec::new(),
            }
        }
    };
}

/// Defines `fn to_wit(Vec<(String, plugin_panel::Cell)>) -> Vec<Datum>`: the panel's cells as
/// `ui.set-data` takes them. Expand it where the WIT types `Datum` and `WitValue` (the
/// `craft:plugin/types` `value`) are in scope.
#[macro_export]
macro_rules! wit_data {
    () => {
        /// The panel's cells as the WIT records of `ui.set-data`.
        fn to_wit(cells: Vec<(String, $crate::Cell)>) -> Vec<Datum> {
            cells
                .into_iter()
                .map(|(path, c)| Datum {
                    path,
                    value: match c {
                        $crate::Cell::Text(t) => WitValue::Text(t),
                        $crate::Cell::Number(x) => WitValue::Number(x),
                        $crate::Cell::Integer(n) => WitValue::Integer(n),
                    },
                })
                .collect()
        }
    };
}
