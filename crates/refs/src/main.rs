// refs command line: import-bib, import-ris, import-csl, import-pdf, export-bib, export-csl, merge and audit.
// Results go to stdout;
// messages go to stderr.
use refs::{
    audit_text, export_bib, export_csl, import_bib, import_csl, import_pdf_folder, import_ris,
    merge, parse_jsonl, to_jsonl,
};
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "usage:
  refs import-bib <file.bib>          BibTeX to refs JSONL (exit 1 if an entry was skipped)
  refs import-ris <file.ris>          RIS to refs JSONL (exit 1 if a record was skipped)
  refs import-csl <file.json>         CSL-JSON to refs JSONL (exit 1 if an item was skipped)
  refs import-pdf <folder>            a folder of PDFs to refs JSONL (exit 1 if a file was skipped)
  refs export-bib <refs.jsonl>        refs JSONL to BibTeX
  refs export-csl <refs.jsonl>        refs JSONL to CSL-JSON
  refs merge <a.jsonl> <b.jsonl>...   merge by DOI, arXiv id or ISBN (exit 1 on a disagreement)
  refs audit <refs.jsonl>             check a refs file: clean room, private data, citations, copied text (exit 1 on a finding)";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("refs: {e}");
            ExitCode::from(2)
        }
    }
}

fn read(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))
}

fn load(path: &str) -> Result<Vec<refs::Ref>, String> {
    parse_jsonl(&read(path)?).map_err(|e| format!("{path}: {e}"))
}

fn run(args: &[String]) -> Result<u8, String> {
    let rest: Vec<&str> = args.iter().skip(1).map(String::as_str).collect();
    match (args.first().map(String::as_str), rest.as_slice()) {
        (Some("import-bib"), [path]) => {
            let got = import_bib(&read(path)?).map_err(|e| format!("{path}: {e}"))?;
            print!("{}", to_jsonl(&got.refs)?);
            for s in &got.skipped {
                eprintln!("skipped {s}");
            }
            Ok(u8::from(!got.skipped.is_empty()))
        }
        (Some("import-ris"), [path]) => {
            let got = import_ris(&read(path)?).map_err(|e| format!("{path}: {e}"))?;
            print!("{}", to_jsonl(&got.refs)?);
            for s in &got.skipped {
                eprintln!("skipped {s}");
            }
            Ok(u8::from(!got.skipped.is_empty()))
        }
        (Some("import-csl"), [path]) => {
            let got = import_csl(&read(path)?).map_err(|e| format!("{path}: {e}"))?;
            print!("{}", to_jsonl(&got.refs)?);
            for s in &got.skipped {
                eprintln!("skipped {s}");
            }
            Ok(u8::from(!got.skipped.is_empty()))
        }
        (Some("import-pdf"), [dir]) => {
            let got = import_pdf_folder(Path::new(dir))?;
            print!("{}", to_jsonl(&got.refs)?);
            for s in &got.skipped {
                eprintln!("skipped {s}");
            }
            for s in &got.notes {
                eprintln!("note {s}");
            }
            Ok(u8::from(!got.skipped.is_empty()))
        }
        (Some("export-bib"), [path]) => {
            print!("{}", export_bib(&load(path)?));
            Ok(0)
        }
        (Some("export-csl"), [path]) => {
            print!("{}", export_csl(&load(path)?)?);
            Ok(0)
        }
        (Some("merge"), paths) if paths.len() >= 2 => {
            let sets = paths
                .iter()
                .map(|p| load(p))
                .collect::<Result<Vec<_>, _>>()?;
            let m = merge(&sets);
            print!("{}", to_jsonl(&m.refs)?);
            for d in &m.disagreements {
                eprintln!(
                    "DISAGREE {} {}: {:?} vs {:?}",
                    d.key, d.field, d.left, d.right
                );
            }
            for id in &m.keyless {
                eprintln!("no key (kept, not merged): {id}");
            }
            Ok(u8::from(!m.disagreements.is_empty()))
        }
        (Some("audit"), [path]) => {
            let (findings, records) = audit_text(&read(path)?);
            for f in &findings {
                eprintln!(
                    "{}: line {}: {} ({}): {}",
                    path, f.line, f.check, f.field, f.detail
                );
            }
            eprintln!("{records} records, {} findings", findings.len());
            Ok(u8::from(!findings.is_empty()))
        }
        _ => Err(USAGE.to_string()),
    }
}
