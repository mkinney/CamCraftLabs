//! Command-line use of camcraft-postcheck (CamCraftLabs#663): check posted programs for one
//! control and print the findings with their citations. Our own code.
//!
//! cargo run -p camcraft-postcheck --example postcheck -- --control tormach-pathpilot \
//!     [--limits limits.json] [--json] [--max N] program.nc ...
//!
//! Exit code: 0 no errors and every line checked, 1 at least one program has an error, 2 usage or
//! input error, 3 no errors but a part of a program was not checked (or it has no block).

use std::collections::BTreeMap;
use std::io::{self, Read};
use std::process::ExitCode;

use camcraft_postcheck::{Binding, Limits, Report, TableUse, check};

struct Args {
    control: String,
    limits: Option<String>,
    json: bool,
    max: usize,
    files: Vec<String>,
}

fn parse(mut it: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut a = Args {
        control: String::new(),
        limits: None,
        json: false,
        max: 5,
        files: Vec::new(),
    };
    while let Some(x) = it.next() {
        match x.as_str() {
            "--control" => a.control = it.next().ok_or("--control needs a value")?,
            "--limits" => a.limits = Some(it.next().ok_or("--limits needs a file")?),
            "--json" => a.json = true,
            "--max" => {
                a.max = it
                    .next()
                    .and_then(|v| v.parse().ok())
                    .ok_or("--max needs a number")?;
            }
            "--" => {
                a.files.extend(it);
                break;
            }
            "-" => a.files.push(x),
            f if f.starts_with('-') => {
                return Err(format!(
                    "unknown option: {f}; use -- before filenames starting with -"
                ));
            }
            _ => a.files.push(x),
        }
    }
    if a.files.iter().filter(|f| f.as_str() == "-").count() > 1 {
        return Err("standard input (-) may be selected only once".into());
    }
    if a.control.is_empty() || a.files.is_empty() {
        return Err("usage: postcheck --control <control> [--limits f.json] [--json] [--max N] [--] <program|->...".into());
    }
    Ok(a)
}

/// Reads the selected program; a lone dash is the entire UTF-8 standard input stream.
fn read_program(path: &str, stdin: &mut impl Read) -> io::Result<String> {
    if path != "-" {
        return std::fs::read_to_string(path);
    }
    let mut text = String::new();
    stdin.read_to_string(&mut text)?;
    Ok(text)
}

/// What the report says about the tool table of the limits; `given` when the limits have one.
fn table_note(used: TableUse, given: bool) -> Option<&'static str> {
    match used {
        TableUse::NotGiven => {
            Some("not checked: tools against the tool table (give \"tools\" in --limits)")
        }
        TableUse::NoRule if given => {
            Some("not checked: tools against the tool table (no fact for this control)")
        }
        _ => None,
    }
}

fn print(path: &str, r: &Report, max: usize, table_given: bool) {
    let errors = r
        .findings
        .iter()
        .filter(|f| f.severity == camcraft_postcheck::Severity::Error)
        .count();
    println!(
        "== {path}: {} blocks, {} findings ({errors} errors), {} lines not checked",
        r.blocks,
        r.findings.len(),
        r.skipped_total
    );
    if !r.fails() && r.incomplete() {
        println!("  INCOMPLETE: no error, but a part of the program was not checked");
    }
    let c = r.checked;
    println!(
        "  checked: {} feed moves, {} arcs ({} radius pairs compared), {} cycle blocks, {} tool changes",
        c.feed_moves, c.arcs, c.arc_radii_compared, c.cycle_blocks, c.tool_changes
    );
    let mut by_check: BTreeMap<&str, Vec<&camcraft_postcheck::Finding>> = BTreeMap::new();
    for f in &r.findings {
        by_check.entry(f.check).or_default().push(f);
    }
    for (check, fs) in by_check {
        println!("  {check}: {} ({:?})", fs.len(), fs[0].severity);
        for f in fs.iter().take(max) {
            println!("    line {}: {}", f.line, f.message);
        }
        // Rules with one check name can rest on different facts.
        let mut cites: Vec<String> = Vec::new();
        for f in &fs {
            let cite = f.cite.to_string();
            if !cites.contains(&cite) {
                println!("    cites {cite}");
                cites.push(cite);
            }
        }
    }
    let mut reasons: BTreeMap<&str, usize> = BTreeMap::new();
    for s in &r.skipped {
        *reasons.entry(s.reason.as_str()).or_default() += 1;
    }
    for (why, n) in reasons {
        println!(
            "  not checked: {why} ({n} of the first {} kept)",
            r.skipped.len()
        );
    }
    if let Some(note) = table_note(r.tool_table, table_given) {
        println!("  {note}");
    }
    let not: Vec<&str> = r.not_covered().map(|c| c.name()).collect();
    if !not.is_empty() {
        println!("  not covered for {}: {}", r.control, not.join(", "));
    }
}

fn main() -> ExitCode {
    let args = match parse(std::env::args().skip(1)) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let binding = match Binding::builtin(&args.control) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let limits = match args.limits.as_deref().map(std::fs::read_to_string) {
        None => None,
        Some(Ok(t)) => match Limits::from_json(&t) {
            Ok(l) => Some(l),
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(2);
            }
        },
        Some(Err(e)) => {
            eprintln!("limits: {e}");
            return ExitCode::from(2);
        }
    };
    let (mut failed, mut incomplete) = (false, false);
    let stdin = io::stdin();
    let mut input = stdin.lock();
    for path in &args.files {
        let label = if path == "-" { "<stdin>" } else { path };
        let text = match read_program(path, &mut input) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("{label}: {e}");
                return ExitCode::from(2);
            }
        };
        let report = match check(&text, &binding, limits.as_ref()) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(2);
            }
        };
        failed |= report.fails();
        incomplete |= report.incomplete();
        if args.json {
            match serde_json::to_string(&report) {
                Ok(j) => println!("{j}"),
                Err(e) => eprintln!("{path}: {e}"),
            }
        } else {
            let table = limits.as_ref().is_some_and(|l| l.tools.is_some());
            print(label, &report, args.max, table);
        }
    }
    match (failed, incomplete) {
        (true, _) => ExitCode::from(1),
        (false, true) => ExitCode::from(3),
        (false, false) => ExitCode::SUCCESS,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(words: &[&str]) -> Result<Args, String> {
        parse(words.iter().map(|w| (*w).into()))
    }

    #[test]
    fn a_tool_table_that_is_missing_or_not_used_is_said() {
        let note = |t, given| table_note(t, given).unwrap_or_default();
        assert!(note(TableUse::NotGiven, false).contains("--limits"));
        assert!(note(TableUse::NoRule, true).contains("no fact"));
        assert_eq!(table_note(TableUse::NoRule, false), None);
        assert_eq!(table_note(TableUse::Checked, true), None);
    }

    #[test]
    fn stdin_can_be_mixed_with_named_programs() {
        let a = args(&["--control", "linuxcnc", "first.nc", "-", "last.nc"]).expect("mixed inputs");
        assert_eq!(a.files, ["first.nc", "-", "last.nc"]);
        assert!(!a.json);
    }

    #[test]
    fn stdin_is_selected_at_most_once_even_after_option_terminator() {
        for words in [
            vec!["--control", "linuxcnc", "-", "-"],
            vec!["--control", "linuxcnc", "-", "--", "-"],
        ] {
            assert!(args(&words).err().is_some_and(|e| e.contains("only once")));
        }
    }

    #[test]
    fn option_terminator_preserves_literal_filenames() {
        let a = args(&[
            "--control",
            "linuxcnc",
            "--json",
            "--",
            "--limits",
            "--json",
        ])
        .expect("literal filenames");
        assert_eq!(a.files, ["--limits", "--json"]);
        assert!(a.json);
        for option in ["--limtis", "--jsoon", "-x"] {
            assert!(
                args(&["--control", "linuxcnc", option])
                    .err()
                    .is_some_and(|e| e.contains("unknown option"))
            );
        }
    }

    #[test]
    fn stdin_keeps_unicode_and_line_endings_and_reports_read_errors() {
        let source = "(ébauche)\r\nG21\nG0 X1";
        let mut input = source.as_bytes();
        assert_eq!(read_program("-", &mut input).expect("UTF-8"), source);
        let mut invalid = &[0xff][..];
        assert_eq!(
            read_program("-", &mut invalid)
                .expect_err("invalid UTF-8")
                .kind(),
            io::ErrorKind::InvalidData
        );
        let mut closed = io::Error::other("stream failed");
        struct Broken<'a>(&'a mut io::Error);
        impl Read for Broken<'_> {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::new(self.0.kind(), self.0.to_string()))
            }
        }
        assert!(read_program("-", &mut Broken(&mut closed)).is_err());
    }
}
