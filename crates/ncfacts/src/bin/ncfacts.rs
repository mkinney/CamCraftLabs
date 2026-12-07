//! `ncfacts merge <A> <B> [--out DIR] [--thin N]`: merge two ncfacts sets (a file or a directory each).
//! Our own tool for CamCraftLabs#2; prints matched, added and disagreeing claims and the coverage.

use ncfacts::{FactSet, load_file, merge};
use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "usage: ncfacts merge <A> <B> [--out DIR] [--thin N]";

fn load(p: &str) -> Result<FactSet, String> {
    let path = Path::new(p);
    if path.is_dir() {
        FactSet::load_dir(path).map_err(|e| e.to_string())
    } else {
        let facts = load_file(path).map_err(|e| e.to_string())?;
        FactSet::from_facts(facts).map_err(|e| e.to_string())
    }
}

fn run(args: &[String]) -> Result<(), String> {
    let (mut pos, mut out, mut thin) = (Vec::new(), None, 10usize);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--out" => out = Some(it.next().ok_or("--out needs a directory")?.clone()),
            "--thin" => {
                let v = it.next().ok_or("--thin needs a number")?;
                thin = v
                    .parse()
                    .map_err(|_| format!("--thin: {v:?} is not a number"))?;
            }
            _ => pos.push(a.clone()),
        }
    }
    let [a, b] = pos.as_slice() else {
        return Err(USAGE.into());
    };
    let (sa, sb) = (load(a)?, load(b)?);
    let r = merge(&sa, &sb, thin).map_err(|e| e.to_string())?;
    println!(
        "A: {} claims, B: {} claims, merged: {}",
        sa.len(),
        sb.len(),
        r.merged.len()
    );
    println!(
        "matched: {} claims in both, {} keys with the same objects",
        r.matched_claims, r.matched_keys
    );
    println!(
        "added from B: {} claims (new keys), {} claims (new source or page for a known key)",
        r.added_from_b, r.extra_sources
    );
    println!("only in A: {} claims", r.only_in_a);
    println!("disagreements: {}", r.disagreements.len());
    for d in &r.disagreements {
        let (c, s, q, p) = &d.key;
        println!(
            "  {c} | {s} | {q} | {p}: A only {:?}, B only {:?}, both {:?}",
            d.only_a, d.only_b, d.shared
        );
    }
    println!("coverage (thin = fewer than {thin} claims):");
    for c in &r.coverage {
        let t = if c.thin { "  THIN" } else { "" };
        println!(
            "  {}: {} claims, {} subjects, {} predicates{t}",
            c.control, c.claims, c.subjects, c.predicates
        );
    }
    if let Some(dir) = out {
        write_out(&r.merged, Path::new(&dir))?;
    }
    Ok(())
}

fn write_out(set: &FactSet, dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for c in set.controls() {
        let mut text = String::new();
        for f in set.by_control(c) {
            text.push_str(&serde_json::to_string(f).map_err(|e| e.to_string())?);
            text.push('\n');
        }
        let p = dir.join(format!("{c}.jsonl"));
        std::fs::write(&p, text).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.split_first() {
        Some((cmd, rest)) if cmd == "merge" => match run(rest) {
            Ok(()) => ExitCode::SUCCESS,
            Err(m) => {
                eprintln!("ncfacts: {m}");
                ExitCode::from(2)
            }
        },
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
