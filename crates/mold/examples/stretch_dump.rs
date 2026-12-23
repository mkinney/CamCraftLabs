//! Local comparison only, not committed: one line of JSON for each part and way out.
use mold::stretch::{StretchSettings, stretch};
use std::sync::atomic::{AtomicUsize, Ordering};

fn main() {
    let files: Vec<String> = std::env::args().skip(1).collect();
    let rules = mold::rules::rules().expect("rules");
    let next = AtomicUsize::new(0);
    std::thread::scope(|t| {
        for _ in 0..4 {
            t.spawn(|| {
                while let Some(f) = files.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let Ok(b) = machinability::reader::load(f) else {
                        println!("{{\"file\":\"{f}\",\"skip\":true}}");
                        continue;
                    };
                    for k in 0..6 {
                        let mut out = [0.0; 3];
                        out[k / 2] = if k % 2 == 0 { 1.0 } else { -1.0 };
                        let start = std::time::Instant::now();
                        let s = StretchSettings {
                            out,
                            silicone: None,
                        };
                        let r = stretch(&rules, &b, &s).expect("stretch");
                        let v = serde_json::json!({
                            "file": f, "out": k, "necks": r.necks, "not": r.not_measured,
                            "ms": start.elapsed().as_millis() as u64,
                        });
                        println!("{v}");
                    }
                }
            });
        }
    });
}
