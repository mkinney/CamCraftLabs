//! `replay <target> <file> [limit-ms]` runs one stored input. With `--min` it
//! also removes bytes while the same kind of failure stays, and prints the
//! smallest input as hex. With `--describe` it prints what the input decodes
//! to; for a pocket it also runs the job, with no limit, and prints the result.
//! Provenance: our own harness.

use never_crash::guard::{Failure, run};
use never_crash::target;
use std::time::Duration;

fn kind(f: &Failure) -> u8 {
    match f {
        Failure::Panic(_) => 0,
        Failure::Hang(_) => 1,
        Failure::Property(_) => 2,
    }
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let min = args.first().is_some_and(|a| a == "--min");
    let describe = args.first().is_some_and(|a| a == "--describe");
    if min || describe {
        args.remove(0);
    }
    let (Some(name), Some(file)) = (args.first(), args.get(1)) else {
        eprintln!("usage: replay [--min|--describe] <target> <file> [limit-ms]");
        std::process::exit(2);
    };
    let ms = args
        .get(2)
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(10_000);
    let limit = Duration::from_millis(ms);
    let (Some(f), Ok(mut data)) = (target(name), std::fs::read(file)) else {
        eprintln!("unknown target or unreadable file");
        std::process::exit(2);
    };
    if describe {
        let Some(text) = never_crash::describe::describe(name, &data) else {
            eprintln!("--describe knows pocket_gen, contour_gen and contour_gen_strict");
            std::process::exit(2);
        };
        println!("{text}");
        return;
    }
    let t0 = std::time::Instant::now();
    let Err(first) = run(f, &data, limit) else {
        println!("elapsed {:?}", t0.elapsed());
        println!("passes");
        return;
    };
    println!("fails: {first}");
    if !min {
        std::process::exit(1);
    }
    let want = kind(&first);
    let mut chunk = data.len() / 2;
    while chunk >= 1 {
        let mut i = 0;
        while i < data.len() {
            let end = (i + chunk).min(data.len());
            let mut cand = data.clone();
            cand.drain(i..end);
            if run(f, &cand, limit).err().is_some_and(|e| kind(&e) == want) {
                data = cand;
            } else {
                i += chunk;
            }
        }
        chunk /= 2;
    }
    let hex: String = data.iter().map(|b| format!("{b:02x}")).collect();
    println!("minimal ({} bytes): {hex}", data.len());
    std::process::exit(1);
}
