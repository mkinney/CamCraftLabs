//! `findings` command: renders a findings JSON file (the shared form,
//! CamCraftLabs#34) as text or Markdown, for the tools that write JSON only
//! (the mutation check, CamCraftLabs#55). Original design; no outside source.

use findings::{Report, render_markdown, render_text};
use std::process::ExitCode;

fn run(args: &[String]) -> Result<String, String> {
    let (mode, path) = match args {
        [mode, path] => (mode.as_str(), path.as_str()),
        _ => return Err("usage: findings <text|markdown> <report.json>".into()),
    };
    let json = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let report = Report::from_json(&json)?;
    match mode {
        "text" => Ok(report
            .findings
            .iter()
            .map(render_text)
            .collect::<Vec<_>>()
            .join("\n")),
        "markdown" => Ok(render_markdown(&report.findings)),
        other => Err(format!("unknown mode `{other}`: use text or markdown")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(out) => {
            println!("{out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("findings: {e}");
            ExitCode::from(2)
        }
    }
}
