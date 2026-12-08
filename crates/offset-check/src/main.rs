//! offset-check command line. Source: our own design (CamCraftLabs#24).

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use offset_check::cases::CaseFile;
use offset_check::findings::findings_of;
use offset_check::report::markdown;
use offset_check::run::run;

const USAGE: &str = "usage: offset-check run --cases FILE [--catalog DIR] [--out DIR] [--label TEXT]\n\
  FILE     the case file (TOML), for example lane/offset-check.toml\n\
  DIR      for --catalog: the examples/catalog directory of a CamCraft checkout (read only)\n\
  --out    where report.md, findings.json (shared finding form), findings.md and the SVG pictures go (default offset-check-out)\n\
exit status: 0 all agree and all seeded faults are caught, 1 a failure, 2 a usage error";

fn go(args: &[String]) -> Result<bool, String> {
    if args.first().map(String::as_str) != Some("run") {
        return Err(USAGE.into());
    }
    let (mut cases, mut catalog, mut out, mut label) =
        (None, None, PathBuf::from("offset-check-out"), String::new());
    let mut it = args[1..].iter();
    while let Some(a) = it.next() {
        let mut val = || {
            it.next()
                .cloned()
                .ok_or_else(|| format!("{a} needs a value\n{USAGE}"))
        };
        match a.as_str() {
            "--cases" => cases = Some(PathBuf::from(val()?)),
            "--catalog" => catalog = Some(PathBuf::from(val()?)),
            "--out" => out = PathBuf::from(val()?),
            "--label" => label = val()?,
            _ => return Err(format!("unknown argument {a}\n{USAGE}")),
        }
    }
    let cases = cases.ok_or_else(|| format!("--cases is required\n{USAGE}"))?;
    let text = fs::read_to_string(&cases).map_err(|e| format!("{}: {e}", cases.display()))?;
    let file = CaseFile::parse(&text)?;
    let rows = run(&file, catalog.as_deref());
    fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    for (name, svg) in rows.iter().filter_map(|r| r.svg.as_ref()) {
        fs::write(out.join(name), svg).map_err(|e| format!("{name}: {e}"))?;
    }
    let md = markdown(&rows, &label, file.tolerance.hausdorff);
    fs::write(out.join("report.md"), &md).map_err(|e| format!("report.md: {e}"))?;
    // The same result in the shared finding form: JSON for the web pages,
    // Markdown for a PR comment.
    let found = findings_of(&rows, file.tolerance.hausdorff);
    let json = findings::Report::new(found.clone()).to_json()?;
    fs::write(out.join("findings.json"), json).map_err(|e| format!("findings.json: {e}"))?;
    fs::write(out.join("findings.md"), findings::render_markdown(&found))
        .map_err(|e| format!("findings.md: {e}"))?;
    print!("{md}");
    Ok(!rows.iter().any(|r| r.status.is_failure()))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match go(&args) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}
