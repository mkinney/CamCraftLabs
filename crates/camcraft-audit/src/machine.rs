//! `audit_project` rules that read the machine the project mounts: spindle
//! speed, axis feed and tool-number range. Provenance: our own checks on the
//! project's own machine data; the file layout is read from CamCraft's catalog
//! projects (`machine.machine` with `spindle_min`, `spindle_max`, `axes`,
//! `max_tool_number`). The tool-number limit is `max_tool_number`, the
//! machine file's `tooling.max_tool_number` - the highest number the
//! control's tool table holds (CamCraft #4087, recorded in #5614); the
//! machine's `tool_count` is the changer's capacity, not the number range,
//! and the audit does not read it. A project that mounts no machine, or a
//! machine that states no limit, is left alone: the limit is never guessed.

use std::collections::BTreeMap;

use findings::{Finding, Severity};
use serde_json::Value;

use crate::audit_project::{Spec, build, is_cutter, number};

/// The machine limits a project states, when it states any.
#[derive(Debug, Clone, Default)]
pub struct Machine {
    spindle_min: Option<f64>,
    spindle_max: Option<f64>,
    max_tool_number: Option<i64>,
    linear_feed: Option<f64>,
    plunge_feed: Option<f64>,
}

impl Machine {
    /// Reads the machine of a project document. `None` when the document
    /// mounts no machine object at all.
    pub fn from_doc(doc: &Value) -> Option<Machine> {
        let machine = &doc["machine"]["machine"];
        if !machine.is_object() {
            return None;
        }
        let mut linear_feed = None;
        let mut plunge_feed = None;
        if let Some(axes) = machine["axes"].as_array() {
            for axis in axes {
                let name = axis["name"].as_str().unwrap_or("");
                let feed = number(axis, "feed");
                if matches!(name, "X" | "Y" | "Z" | "U" | "V" | "W") {
                    linear_feed = max_option(linear_feed, feed);
                }
                if name == "Z" {
                    plunge_feed = feed;
                }
            }
        }
        Some(Machine {
            spindle_min: number(machine, "spindle_min"),
            spindle_max: number(machine, "spindle_max"),
            max_tool_number: machine["max_tool_number"].as_i64(),
            linear_feed,
            plunge_feed,
        })
    }

    /// The tool number and spindle speed of every tool against the machine.
    pub fn check_tools(&self, label: &str, tools: &BTreeMap<&str, &Value>) -> Vec<Finding> {
        let mut out = Vec::new();
        for (name, tool) in tools {
            if let Some(max) = self.max_tool_number
                && let Some(n) = tool["number"].as_i64()
                && (n < 1 || n > max)
            {
                out.push(build(label, Spec {
                    rule: "PRJ-TOOL-06",
                    severity: Severity::WillFail,
                    what: format!("tool `{name}` has number T{n}, outside the machine's tool table's 1 to {max}"),
                    detail: format!("tool {name}"),
                    why: "The control calls a tool by its number from its tool table; a number outside the table's stated range has no entry there, so the call cannot run.".into(),
                    values: Some((format!("T{n}"), format!("1 to {max}"))),
                    fixes: vec![("Give the tool a number the machine's tool table holds.", "The program and the tool list change with the number.")],
                }));
            }
            if is_cutter(tool)
                && let Some(rpm) = number(tool, "rpm").filter(|x| *x > 0.0)
                && let Some(limit) = self.spindle_limit()
                && !within(rpm, limit)
            {
                out.push(build(label, Spec {
                    rule: "PRJ-FS-04",
                    severity: Severity::WillFail,
                    what: format!("tool `{name}` asks for {rpm} rpm, outside the machine's spindle range"),
                    detail: format!("tool {name}"),
                    why: "The spindle cannot run outside its stated range; the command is refused or the speed is clamped, and the cut then runs at a speed the tool data did not choose.".into(),
                    values: Some((format!("{rpm} rpm"), self.spindle_range())),
                    fixes: vec![("Set the tool's rpm inside the machine's range, or mount the machine this tool needs.", "A lower speed may need a different feed to keep the same chip load.")],
                }));
            }
        }
        out
    }

    /// The feeds of one operation against the machine's linear-axis limits.
    pub fn check_op(&self, label: &str, op: &str, params: &Value) -> Vec<Finding> {
        let mut out = Vec::new();
        for (key, limit) in [
            ("feed", self.linear_feed),
            ("plunge_feed", self.plunge_feed),
        ] {
            let Some(limit) = limit.filter(|x| *x > 0.0) else {
                continue;
            };
            let Some(value) = number(params, key) else {
                continue;
            };
            if value > limit {
                out.push(build(label, Spec {
                    rule: "PRJ-FS-05",
                    severity: Severity::WillFail,
                    what: format!("operation `{op}` asks for {value} {key}, above the machine's {limit}"),
                    detail: format!("operation {op}"),
                    why: "The machine's axis cannot run faster than its stated feed limit; the control refuses the feed or clamps it, and the cut then runs slower than the project chose.".into(),
                    values: Some((format!("{value}"), format!("machine limit {limit}"))),
                    fixes: vec![("Lower the feed to the machine's limit, or mount the machine this operation needs.", "A lower feed takes more time and changes the chip load.")],
                }));
            }
        }
        out
    }

    fn spindle_limit(&self) -> Option<(f64, f64)> {
        match (self.spindle_min, self.spindle_max) {
            (Some(min), Some(max)) if min <= max => Some((min, max)),
            (None, Some(max)) => Some((f64::NEG_INFINITY, max)),
            (Some(min), None) => Some((min, f64::INFINITY)),
            _ => None,
        }
    }

    fn spindle_range(&self) -> String {
        match (self.spindle_min, self.spindle_max) {
            (Some(min), Some(max)) => format!("{min} to {max} rpm"),
            (None, Some(max)) => format!("{max} rpm or less"),
            (Some(min), None) => format!("{min} rpm or more"),
            (None, None) => "a stated range".into(),
        }
    }
}

/// True when the project's machine, or a setup's own one, states an axis that
/// runs the other way (`axes[].direction: -1`). CamCraft posts the program of
/// such a machine mirrored in that axis (its `post/invert.rs`), so the
/// program's X and Y are not the part's.
pub(crate) fn mirrored(doc: &Value, entities: &[Value]) -> bool {
    let own = entities.iter().map(|e| &e["setup"]["machine"]);
    std::iter::once(&doc["machine"])
        .chain(own)
        .filter_map(|m| m["machine"]["axes"].as_array())
        .flatten()
        .any(|a| !a["direction"].is_null() && a["direction"].as_f64() != Some(1.0))
}

fn max_option(current: Option<f64>, next: Option<f64>) -> Option<f64> {
    match (current, next) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (a, None) => a,
        (None, b) => b,
    }
}

fn within(value: f64, (min, max): (f64, f64)) -> bool {
    value >= min && value <= max
}
