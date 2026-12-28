//! The component glue that both plugins' `ui-provider` share (CamCraftLabs#575): the layout's
//! constants and the panel's cells copied into SolidCraft's WIT records. Each plugin generates
//! its own WIT types with `wit_bindgen::generate!`, so the glue is a macro that a plugin expands
//! where those types are in scope; this crate itself needs no wit-bindgen.
//! Provenance: our own code against SolidCraft's WIT (Apache-2.0), v0.75.0.

/// Defines `fn table`, `fn widget(&plugin_panel::Widget, Lookup) -> Widget` and
/// `fn declarations(id, title, &[plugin_panel::Widget], &[plugin_panel::Workspace], Lookup) ->
/// Declarations`, the panel as `ui-provider.describe` returns it: one panel docked right or bottom,
/// node 0 the root, and the plugin's workspaces.
/// The `Lookup` gives the text of the title and of each label (`plugin_panel::text`).
///
/// Expand it where the WIT types `Declarations`, `PanelSpec`, `DockZone`, `Layout`, `Node`,
/// `Widget`, `Tab`, `ButtonSpec`, `BindableBool`, `TableSpec`, `Column`, `ListSpec`,
/// `SelectionMode`, `WorkspaceSpec`, `RibbonTab`, `RibbonGroup` and `DesignKind` are in scope (the
/// `craft:plugin/ui-v2` interface, whose buttons can be off).
#[macro_export]
macro_rules! wit_ui {
    () => {
        /// A table of one text column as the WIT record.
        fn table(
            bind: &str,
            label: &'static str,
            on_select: Option<&str>,
            text: $crate::text::Lookup,
        ) -> Widget {
            Widget::Table(TableSpec {
                bind: bind.into(),
                row_id: "id".into(),
                columns: vec![Column {
                    key: "text".into(),
                    label: text(label).into(),
                    unit: None,
                }],
                select: match on_select {
                    Some(_) => SelectionMode::Single,
                    None => SelectionMode::None,
                },
                on_select: on_select.map(String::from),
                on_edit: None,
            })
        }

        /// The buttons as the WIT record; with `switched` each is off until its flag turns it on.
        fn toolbar(
            buttons: &[(&'static str, &'static str)],
            switched: bool,
            text: $crate::text::Lookup,
        ) -> Widget {
            Widget::Toolbar(
                buttons
                    .iter()
                    .map(|&(entry, label)| ButtonSpec {
                        label: text(label).into(),
                        icon: None,
                        entry: entry.into(),
                        enabled: switched.then(|| BindableBool::Bind($crate::switch::path(entry))),
                    })
                    .collect(),
            )
        }

        /// The workspace `w` with the panel `panel`.
        fn workspace(
            w: &$crate::Workspace,
            panel: &str,
            text: $crate::text::Lookup,
        ) -> WorkspaceSpec {
            let group = |&(name, entries): &(&'static str, &[&str])| RibbonGroup {
                name: text(name).into(),
                entries: entries.iter().map(|&e| e.into()).collect(),
            };
            WorkspaceSpec {
                id: w.id.into(),
                name: w.name.into(),
                icon: w.icon.into(),
                applies_to: vec![DesignKind::Part, DesignKind::Assembly],
                ribbon: vec![RibbonTab {
                    name: w.name.into(),
                    groups: w.groups.iter().map(group).collect(),
                }],
                panels: vec![(DockZone::Right, vec![panel.into()])],
                builtin_panels: vec!["browser".into()],
                on_enter: Some(w.on_enter.into()),
                on_exit: Some(w.on_exit.into()),
            }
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
                $crate::Widget::Toolbar(buttons) => toolbar(buttons, false, text),
                $crate::Widget::Switched(buttons) => toolbar(buttons, true, text),
                $crate::Widget::Table {
                    bind,
                    label,
                    on_select,
                } => table(bind, label, on_select, text),
                $crate::Widget::List { bind } => Widget::ItemList(ListSpec {
                    bind: bind.into(),
                    on_select: None,
                }),
            }
        }

        /// The panel `id` titled `title` with `layout`'s nodes, as plugin.json's `runtime.ui`
        /// has it (without the opening height and whether it is shown at first, which the WIT
        /// records do not carry).
        fn declarations(
            id: &str,
            title: &'static str,
            layout: &[$crate::Widget],
            workspaces: &[$crate::Workspace],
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
                workspaces: workspaces.iter().map(|w| workspace(w, id, text)).collect(),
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
                        $crate::Cell::Flag(on) => WitValue::Flag(on),
                    },
                })
                .collect()
        }
    };
}
