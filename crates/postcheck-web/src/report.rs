//! JSON reports for the page: the list of controls, and the post check of one program.
//! Original design; the shape is what `web/app.js` reads (see docs/tools/postcheck.md).

use std::collections::HashMap;

use camcraft_postcheck::binding::BUILTIN;
use camcraft_postcheck::{Binding, Category, Cite, Error, Finding, Limits, Report, Severity};
use serde_json::{Value, json};

/// Findings sent to the page. With more, errors come before warnings; the totals count all.
pub const MAX_FINDINGS: usize = 500;
/// Characters of a program line shown with a finding.
const MAX_LINE_CHARS: usize = 200;

/// Where a binding is public, so that the page can link to the rules of a control. The link names
/// the commit or tag given at build time in `POSTCHECK_WEB_REF` (set by build.sh), so it shows the
/// rules that are in the build; `main` when it is not set.
fn rules_url(control: &str) -> String {
    let git_ref = option_env!("POSTCHECK_WEB_REF")
        .filter(|r| !r.is_empty())
        .unwrap_or("main");
    format!(
        "https://github.com/mkinney/CamCraftLabs/blob/{git_ref}/crates/camcraft-postcheck/bindings/{control}.json"
    )
}

/// The name of a control as a person knows it; its id when there is none here.
pub fn title(control: &str) -> &str {
    match control {
        "tormach-pathpilot" => "Tormach PathPilot (mill)",
        "linuxcnc" => "LinuxCNC (mill)",
        "haas-ngc-mill" => "Haas NGC (mill)",
        "fanuc-0if-mc" => "FANUC Series 0i-F (machining centre)",
        other => other,
    }
}

/// The controls with a built-in binding: `[{"id", "title"}]`.
pub fn controls_json() -> String {
    let list: Vec<Value> = BUILTIN
        .iter()
        .map(|id| json!({ "id": id, "title": title(id) }))
        .collect();
    Value::Array(list).to_string()
}

/// Checks `program` for `control`, with the machine `limits` (JSON, or empty for none). Always
/// valid JSON: `{"ok": true, ...}` with the report, or `{"ok": false, "error": "..."}`.
pub fn check_json(control: &str, limits: &str, program: &str) -> String {
    run(control, limits, program)
        .unwrap_or_else(|e| json!({ "ok": false, "error": e.to_string() }))
        .to_string()
}

fn run(control: &str, limits: &str, program: &str) -> Result<Value, Error> {
    let binding = Binding::builtin(control)?;
    let limits = match limits {
        "" => None,
        text => Some(Limits::from_json(text)?),
    };
    let report = camcraft_postcheck::check(program, &binding, limits.as_ref())?;
    Ok(report_json(&report, program))
}

fn report_json(r: &Report, program: &str) -> Value {
    let is_error = |f: &&Finding| f.severity == Severity::Error;
    let errors = r.findings.iter().filter(is_error).count();
    let shown = shown(&r.findings);
    let lines = line_texts(program, &shown);
    let findings: Vec<Value> = shown
        .iter()
        .map(|f| finding_json(f, lines.get(&f.line).map_or("", String::as_str)))
        .collect();
    // Soft limits need the user's numbers, not a control fact: the page knows which were typed.
    let no_fact: Vec<&str> = r
        .not_covered()
        .filter(|c| *c != Category::SoftLimits)
        .map(Category::name)
        .collect();
    json!({
        "ok": true,
        "control": r.control,
        "title": title(&r.control),
        "rules_url": rules_url(&r.control),
        "blocks": r.blocks,
        "errors": errors,
        "warnings": r.findings.len() - errors,
        "findings": findings,
        "no_fact": no_fact,
        "checked": r.checked,
        "tool_table": r.tool_table,
        "skipped": r.skipped,
        "skipped_total": r.skipped_total,
    })
}

/// The findings to show, in line order: all, or the first [`MAX_FINDINGS`] with errors before
/// warnings, so that a long list of warnings never hides an error.
fn shown(findings: &[Finding]) -> Vec<&Finding> {
    let mut out: Vec<&Finding> = findings.iter().collect();
    if out.len() > MAX_FINDINGS {
        out.sort_by_key(|f| (f.severity, f.line));
        out.truncate(MAX_FINDINGS);
        out.sort_by_key(|f| f.line);
    }
    out
}

/// The text of each line that has a finding; `findings` is in line order.
fn line_texts(program: &str, findings: &[&Finding]) -> HashMap<usize, String> {
    let mut want = findings.iter().map(|f| f.line).peekable();
    let mut out = HashMap::new();
    for (n, text) in (1..).zip(camcraft_postcheck::lines(program)) {
        if want.peek().is_none() {
            break;
        }
        if want.next_if_eq(&n).is_some() {
            while want.next_if_eq(&n).is_some() {}
            out.insert(n, text.trim().chars().take(MAX_LINE_CHARS).collect());
        }
    }
    out
}

fn finding_json(f: &Finding, block: &str) -> Value {
    let cite = match &f.cite {
        Cite::Fact { fact, .. } => {
            // The qualifier names the machine or mode that the fact is for (for example a router
            // of the same maker), so the reader sees when it is not the mill itself.
            let of = match fact.qualifier.as_str() {
                "" => String::new(),
                q => format!(" ({q})"),
            };
            let predicate = fact.predicate.replace('_', " ");
            json!({
                "basis": "fact",
                "source": fact.source,
                "page": fact.page,
                "claim": format!("{}{of} {predicate}: {}", fact.subject, fact.object),
            })
        }
        Cite::Limits { source } => json!({ "basis": "limits", "source": source }),
        Cite::Own { reason } => json!({ "basis": "own", "reason": reason }),
    };
    json!({
        "line": f.line,
        "block": block,
        "category": f.category.name(),
        "check": f.check,
        "severity": f.severity,
        "message": f.message,
        "cite": cite,
    })
}
