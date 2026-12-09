//! schema-fingerprint command line. Source: our own design (CamCraftLabs#116).

use std::{fs, process::ExitCode};

use schema_fingerprint::{compare::Git, manifest::Manifest, replay, report};

const USAGE: &str = "usage: schema-fingerprint compare --checkout <camcraft> --old <ref> --new <ref>
                    [--manifest <file>] [--format text|markdown|json] [--output <file>] [--allow-findings]
       schema-fingerprint replay --checkout <camcraft> [--ref <ref>] [--count <n>]
                    [--manifest <file>] [--format text|markdown|json] [--output <file>] [--allow-findings]

compare fingerprints the saved types at two commits; replay walks the last
first-parent merge commits that touch the saved-type roots. Findings use the
shared form (CamCraftLabs#34). Exit status: 0 clean or --allow-findings,
1 findings, 2 usage or read error.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(findings) => {
            if findings {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Err(error) => {
            eprintln!("schema-fingerprint: {error}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &[String]) -> Result<bool, String> {
    let Some(command) = args.first().map(String::as_str) else {
        return Err(USAGE.to_string());
    };
    match command {
        "compare" => compare_command(&args[1..]),
        "replay" => replay_command(&args[1..]),
        _ => Err(USAGE.to_string()),
    }
}

fn compare_command(args: &[String]) -> Result<bool, String> {
    let mut old = None;
    let mut new = None;
    let mut checkout = None;
    let mut manifest = std::path::PathBuf::from("lane/schema-fingerprint.toml");
    let mut format = "text".to_string();
    let mut output = None;
    let mut allow_findings = false;
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        let mut value = || {
            it.next()
                .cloned()
                .ok_or_else(|| format!("{arg} needs a value\n{USAGE}"))
        };
        match arg.as_str() {
            "--checkout" => checkout = Some(std::path::PathBuf::from(value()?)),
            "--manifest" => manifest = std::path::PathBuf::from(value()?),
            "--format" => format = value()?,
            "--output" => output = Some(std::path::PathBuf::from(value()?)),
            "--allow-findings" => allow_findings = true,
            "--old" => old = Some(value()?),
            "--new" => new = Some(value()?),
            _ => return Err(format!("unknown argument {arg}\n{USAGE}")),
        }
    }
    let checkout = checkout.ok_or_else(|| format!("--checkout is required\n{USAGE}"))?;
    validate_format(&format)?;
    let (Some(old), Some(new)) = (old, new) else {
        return Err(format!("compare needs --old and --new\n{USAGE}"));
    };
    let manifest = Manifest::load(&manifest)?;
    let git = Git::new(&checkout);
    let comparison = schema_fingerprint::compare::compare(&git, &manifest, &old, &new)?;
    let rendered = render(
        &format,
        || report::compare_text(&comparison),
        || report::compare_markdown(&comparison),
        || serde_json::to_string_pretty(&comparison).map_err(|e| format!("json: {e}")),
    )?;
    write_output(output.as_deref(), &rendered)?;
    Ok(allow_findings || !comparison.has_findings())
}

fn replay_command(args: &[String]) -> Result<bool, String> {
    let mut revision = "main".to_string();
    let mut count = 20_usize;
    let mut checkout = None;
    let mut manifest = std::path::PathBuf::from("lane/schema-fingerprint.toml");
    let mut format = "text".to_string();
    let mut output = None;
    let mut allow_findings = false;
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        let mut value = || {
            it.next()
                .cloned()
                .ok_or_else(|| format!("{arg} needs a value\n{USAGE}"))
        };
        match arg.as_str() {
            "--checkout" => checkout = Some(std::path::PathBuf::from(value()?)),
            "--manifest" => manifest = std::path::PathBuf::from(value()?),
            "--format" => format = value()?,
            "--output" => output = Some(std::path::PathBuf::from(value()?)),
            "--allow-findings" => allow_findings = true,
            "--ref" => revision = value()?,
            "--count" => count = value()?.parse().map_err(|e| format!("--count: {e}"))?,
            _ => return Err(format!("unknown argument {arg}\n{USAGE}")),
        }
    }
    let checkout = checkout.ok_or_else(|| format!("--checkout is required\n{USAGE}"))?;
    validate_format(&format)?;
    let manifest = Manifest::load(&manifest)?;
    let report = replay::replay(&checkout, &manifest, &revision, count)?;
    let rendered = render(
        &format,
        || report::replay_text(&report),
        || report::replay_markdown(&report),
        || serde_json::to_string_pretty(&report).map_err(|e| format!("json: {e}")),
    )?;
    write_output(output.as_deref(), &rendered)?;
    Ok(allow_findings || !report.has_findings())
}

fn validate_format(format: &str) -> Result<(), String> {
    if ["text", "markdown", "json"].contains(&format) {
        Ok(())
    } else {
        Err(format!("--format: text, markdown or json\n{USAGE}"))
    }
}

fn render(
    format: &str,
    text: impl Fn() -> String,
    markdown: impl Fn() -> String,
    json: impl Fn() -> Result<String, String>,
) -> Result<String, String> {
    match format {
        "text" => Ok(text()),
        "markdown" => Ok(markdown()),
        "json" => json(),
        _ => Err(format!("unknown format {format}")),
    }
}

fn write_output(path: Option<&std::path::Path>, text: &str) -> Result<(), String> {
    print!("{text}");
    if let Some(path) = path {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}
