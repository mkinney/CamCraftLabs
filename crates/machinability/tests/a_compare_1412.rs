//! Temporary (CamCraftLabs#1412): the page of each stored part, before and after.
//! Provenance: our own test.
use machinability::{Settings, reader, worksheet as new, worksheet_old as old};
use std::path::{Path, PathBuf};

fn parts(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).expect("dir").flatten() {
        let p = e.path();
        if p.is_dir() {
            parts(&p, out);
        } else if p.to_string_lossy().ends_with(".brep.json") {
            out.push(p);
        }
    }
}

fn compare(files: &[PathBuf]) -> Vec<String> {
    let s = Settings::default();
    let one = |p: &PathBuf| {
        let b = reader::load(&p.to_string_lossy()).ok()?;
        let a = new::make("part", &b, &s, &new::Answers::default());
        let o = old::make("part", &b, &s, &old::Answers::default());
        let a = a.map_or_else(
            |e| e,
            |x| format!("ready {}\n{}", x.ready, new::words::text(&x, false)),
        );
        let o = o.map_or_else(
            |e| e,
            |x| format!("ready {}\n{}", x.ready, old::words::text(&x, false)),
        );
        let less = |x: &str, y: &str, sign: &str| -> String {
            let gone = x.lines().filter(|l| !y.lines().any(|m| m == *l));
            gone.map(|l| format!("{sign} {l}\n")).collect()
        };
        let diff = less(&o, &a, "-") + &less(&a, &o, "+");
        let ready = u8::from(a.starts_with("ready true"));
        let small = u8::from(a.contains("1/8 in"));
        Some(format!("{} READY{ready} SMALL{small}\n{diff}", p.display()))
    };
    files.iter().filter_map(one).collect()
}

#[test]
fn zz_compare() {
    let mut files = Vec::new();
    parts(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/machinability"),
        &mut files,
    );
    files.sort();
    let some = files.len().div_ceil(8);
    let rows: Vec<String> = std::thread::scope(|t| {
        let jobs: Vec<_> = files
            .chunks(some)
            .map(|c| t.spawn(move || compare(c)))
            .collect();
        jobs.into_iter()
            .flat_map(|j| j.join().expect("job"))
            .collect()
    });
    let changed: Vec<&String> = rows.iter().filter(|r| r.lines().count() > 1).collect();
    let mut out = String::new();
    for r in &changed {
        out += &format!("COMPARE {r}\n");
    }
    let (all, read, n) = (files.len(), rows.len(), changed.len());
    out += &format!("COMPARE {all} files, {read} read, {n} changed\n");
    for what in ["READY1", "SMALL1", "READY1 SMALL1"] {
        let n = rows.iter().filter(|r| r.contains(what)).count();
        out += &format!("COMPARE {what}: {n}\n");
    }
    // Not through the macros: the test runner would hide it.
    std::io::Write::write_all(&mut std::io::stderr(), out.as_bytes()).expect("stderr");
}
