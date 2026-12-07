//! The tool list and the tool calls. A tool that fails answers with
//! `isError: true` and a text (MCP 2025-06-18, Tools); only an unknown tool or
//! a bad argument shape is a JSON-RPC error. Provenance: the public MCP specification.

use findings::{Finding, Report};
use serde_json::{Value, json};

use crate::audit_nc::Rules;
use crate::audit_project;
use crate::files::Access;

/// The most findings that one answer carries; the rest are only counted.
pub const MAX_FINDINGS: usize = 200;

/// A tool call that cannot run at all (a JSON-RPC `-32602`).
#[derive(Debug, PartialEq, Eq)]
pub struct BadParams(pub String);

pub struct Server {
    pub rules: Rules,
    pub access: Access,
}

impl Server {
    /// The `tools/list` rows. Plain object schemas, no top-level `anyOf`,
    /// as CamCraft's client requires of an external tool.
    pub fn list(&self) -> Value {
        json!([
            {
                "name": "audit_nc",
                "description": "Check a posted NC program (G-code) against the dialect rules of its control. Each finding has the line, why it matters, the manual and page, and suggestions. Give the program text, or the path of a .nc file; not both.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "control": { "type": "string", "enum": self.rules.controls(), "description": "The control whose rules apply." },
                        "program": { "type": "string", "description": "The NC program text." },
                        "path": { "type": "string", "description": "Path of a .nc, .gcode, .ngc, .tap or .txt file." }
                    },
                    "required": ["control"]
                },
                "annotations": { "readOnlyHint": true, "idempotentHint": true, "openWorldHint": false }
            },
            {
                "name": "audit_project",
                "description": "Review a saved CamCraft project (.camproj): tools, and how the operations use them. First set of checks only. Save the project first and pass its path.",
                "inputSchema": {
                    "type": "object",
                    "properties": { "path": { "type": "string", "description": "Path of the .camproj file." } },
                    "required": ["path"]
                },
                "annotations": { "readOnlyHint": true, "idempotentHint": true, "openWorldHint": false }
            }
        ])
    }

    /// Runs one tool. `Err` is a bad call; a failed audit is an `Ok` result with `isError`.
    pub fn call(&self, name: &str, args: &Value) -> Result<Value, BadParams> {
        let args = args
            .as_object()
            .ok_or_else(|| BadParams("arguments must be an object".into()))?;
        let text = |k: &str| match args.get(k) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(s)) => Ok(Some(s.as_str())),
            Some(_) => Err(BadParams(format!("`{k}` must be a string"))),
        };
        let run = match name {
            "audit_nc" => {
                let control =
                    text("control")?.ok_or_else(|| BadParams("`control` is required".into()))?;
                match (text("program")?, text("path")?) {
                    (Some(_), Some(_)) | (None, None) => {
                        return Err(BadParams("give exactly one of `program` and `path`".into()));
                    }
                    (Some(program), None) => self.rules.audit(control, program, "program"),
                    (None, Some(path)) => self
                        .access
                        .read(path, &["nc", "gcode", "ngc", "tap", "txt"])
                        .and_then(|t| self.rules.audit(control, &t, path)),
                }
            }
            "audit_project" => {
                let path = text("path")?.ok_or_else(|| BadParams("`path` is required".into()))?;
                self.access
                    .read(path, &["camproj"])
                    .and_then(|t| audit_project::audit(&t, path))
            }
            other => return Err(BadParams(format!("unknown tool `{other}`"))),
        };
        Ok(match run {
            Ok(found) => answer(found),
            Err(e) => json!({ "isError": true, "content": [{ "type": "text", "text": e }] }),
        })
    }
}

/// The result of an audit: markdown for a person or a model, and the report
/// (schema version 1 of the shared form) as `structuredContent`.
fn answer(mut found: Vec<Finding>) -> Value {
    let total = found.len();
    found.truncate(MAX_FINDINGS);
    let mut text = if total == 0 {
        "No findings.\n".to_string()
    } else {
        format!(
            "{total} finding(s), most serious first.\n\n{}",
            findings::render_markdown(&found)
        )
    };
    if total > found.len() {
        text.push_str(&format!(
            "\n{} more finding(s) are not shown.\n",
            total - found.len()
        ));
    }
    let report = serde_json::to_value(Report::new(found)).unwrap_or(Value::Null);
    json!({
        "content": [{ "type": "text", "text": text }],
        "structuredContent": report,
        "isError": false
    })
}
