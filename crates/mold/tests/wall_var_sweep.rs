//! Provenance: our own sweep for the review of CamCraftLabs#1063. Short thick ends of plates, the
//! strips of that review, keep the MOLD-WALL-VAR finding that the earlier rule gives them. The
//! ignored test prints one line per run (part, material, spacing, finding) for the stored parts
//! and a sweep of ordinary parts, so that two commits can be compared line by line:
//! `cargo test --release -p mold --test wall_var_sweep -- --ignored --nocapture`.
#[path = "support/open_box.rs"]
#[allow(dead_code)]
mod open_box;
#[path = "support/plate.rs"]
mod support;
use machinability::brep::Brep;
use mold::Settings;
use support::{measured, plate};

/// A strip of the review: a plate `t` thick and 8 mm long whose end is `k` times as thick and
/// `w` times as wide as that, `y` mm along Y.
fn strip(t: f64, k: f64, w: f64, y: f64) -> Brep {
    let e = k * t;
    plate(&[[0.0, t], [8.0, t], [8.0, e], [8.0 + w * e, e]], (0.0, y))
}

/// The expected range of a strip, as the finding writes it.
fn range(t: f64, k: f64) -> String {
    format!("{t:.2} to {:.2} mm", k * t)
}

#[test]
fn short_thick_ends_keep_the_finding_of_the_earlier_rule() {
    // Strips that `main` finds rightly and that the code of 82a3426d lost (the sweep below):
    // plate, end thickness and width as shares of it, length along Y, spacing.
    let cases = [
        (1.0, 1.3, 0.95, 6.0, 1.0),
        (1.0, 1.5, 1.0, 6.0, 1.0),
        (1.25, 1.5, 0.95, 10.0, 1.0),
        (2.0, 1.5, 0.95, 10.0, 1.0),
        (2.0, 1.5, 1.0, 6.0, 2.0),
    ];
    for (t, k, w, y, spacing) in cases {
        let found = measured(&strip(t, k, w, y), "pp", spacing);
        let what = format!("{t} x {k}, {w} wide, {y} along Y at {spacing}: {found:?}");
        assert_eq!(found.len(), 1, "{what}");
        assert!(found[0].contains(&range(t, k)), "{what}");
    }
    // Ends wider than the plate, 20 mm along Y at 1 mm, that `main` finds by their width and
    // 82a3426d lost: a 1.5 mm plate with an end 2.5 mm tall and 2.25 mm wide, and 3 with 5 and 4.5.
    for (t, h, w) in [(1.5, 1.0, 2.25), (3.0, 2.0, 4.5)] {
        let top = [[0.0, t], [10.0, t], [10.0, t + h], [10.0 + w, t + h]];
        let found = measured(&plate(&top, (0.0, 20.0)), "pp", 1.0);
        let want = format!("{t:.2} to {w:.2} mm");
        assert!(
            found.len() == 1 && found[0].contains(&want),
            "{t}, {w}: {found:?}"
        );
    }
}

/// The ordinary parts of the sweep, by name.
fn ordinary() -> Vec<(String, Brep)> {
    let mut out: Vec<(String, Brep)> = Vec::new();
    for t in [1.0, 1.25, 1.5, 1.75, 2.0] {
        for k in [1.3, 1.5] {
            for w in [0.8, 0.9, 0.95, 1.0, 1.1, 1.25] {
                for y in [6.0, 10.0, 14.0, 20.0] {
                    out.push((format!("strip {t} {k} {w} {y}"), strip(t, k, w, y)));
                }
            }
        }
    }
    let mut add =
        |name: String, top: Vec<[f64; 2]>, y: f64| out.push((name, plate(&top, (0.0, y))));
    for t in [1.5, 2.0, 3.0] {
        for h in [0.6, 1.0, 2.0, 4.0] {
            for w in [0.6 * t, t, 1.5 * t] {
                let rib = vec![
                    [0.0, t],
                    [10.0, t],
                    [10.0, t + h],
                    [10.0 + w, t + h],
                    [10.0 + w, t],
                    [20.0 + w, t],
                ];
                add(format!("rib {t} {h} {w:.2}"), rib, 20.0);
                let rim = vec![[0.0, t], [10.0, t], [10.0, t + h], [10.0 + w, t + h]];
                add(format!("rim {t} {h} {w:.2}"), rim, 20.0);
            }
        }
        for k in [1.2, 1.5, 2.0] {
            let step = vec![[0.0, t], [10.0, t], [10.0, k * t], [20.0, k * t]];
            add(format!("step {t} {k}"), step, 20.0);
            for (r, e) in [(3.1, 0.3), (3.1, 0.5), (3.1, 1.0), (1.5, 0.5), (6.0, 0.6)] {
                let x = 10.0 + r * (k - 1.0) * t;
                let edge = vec![[0.0, t], [10.0, t], [x, k * t], [x + e * k * t, k * t]];
                add(format!("taper {t} {k} {r} {e}"), edge, 20.0);
            }
        }
        for h in [2.0, 3.0] {
            let lip = vec![[-10.0, t], [0.0, t], [0.0, t + h], [t, t + h]];
            add(format!("lip {t} {h}"), lip, 20.0);
        }
    }
    // The two shapes of the review at 92c41fc1, as classes: narrow edges behind a 3.1:1 taper
    // 40 mm along Y, and strips 3 or 4 mm wide with a low step on them.
    for t in [1.5, 2.0, 2.5] {
        for k in [1.3, 1.5] {
            for e in [0.3, 0.45] {
                let x = 12.0 + 3.1 * (k - 1.0) * t;
                let edge = vec![[0.0, t], [12.0, t], [x, k * t], [x + e * k * t, k * t]];
                out.push((format!("narrow {t} {k} {e}"), plate(&edge, (-20.0, 20.0))));
            }
        }
    }
    for t in [2.0, 2.5] {
        for k in [1.05, 1.1] {
            for wide in [3.0, 4.0] {
                let step = vec![[0.0, t], [7.0, t], [7.0, k * t], [10.3, k * t]];
                let name = format!("strip-step {t} {k} {wide}");
                out.push((name, plate(&step, (0.0, wide))));
            }
        }
    }
    // The two shapes of the review at 14bcca42, as classes: the same narrow edges 10 mm along Y,
    // and strips whose low end is a little narrower than the strip is wide.
    for t in [1.5, 2.0, 2.5] {
        for k in [1.3, 1.5] {
            for e in [0.3, 0.45] {
                let x = 8.0 + 3.1 * (k - 1.0) * t;
                let edge = vec![[0.0, t], [8.0, t], [x, k * t], [x + e * k * t, k * t]];
                out.push((
                    format!("short-narrow {t} {k} {e}"),
                    plate(&edge, (-5.0, 5.0)),
                ));
            }
        }
    }
    for t in [2.0, 2.5] {
        for k in [1.05, 1.08] {
            for over in [1.05, 1.12] {
                let wide = over * k * t;
                let step = vec![[0.0, t], [7.0, t], [7.0, k * t], [9.75, k * t]];
                let name = format!("wide-end {t} {k} {wide:.2}");
                out.push((name, plate(&step, (0.0, wide))));
            }
        }
    }
    for (side, base) in [(2.0, 2.0), (2.0, 3.0), (3.3, 5.0), (1.5, 1.5)] {
        for r in [0.5, 2.0] {
            let b = open_box::walled_box(r, r + side, side, base);
            out.push((format!("box {side} {base} {r}"), b));
        }
    }
    out
}

/// The stored parts of the repository: every B-rep file of the mold data and test parts.
fn stored() -> Vec<(String, Brep)> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    let mut dirs = vec![root.join("data/mold"), root.join("tools/mold-parts")];
    while let Some(d) = dirs.pop() {
        let Ok(list) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in list.flatten() {
            let p = e.path();
            if p.is_dir() {
                dirs.push(p);
            } else if p.extension().is_some_and(|x| x == "json") {
                files.push(p);
            }
        }
    }
    files.sort();
    files
        .into_iter()
        .filter_map(|p| {
            let text = std::fs::read_to_string(&p).ok()?;
            let b: Brep = serde_json::from_str(&text).ok()?;
            let name = p.strip_prefix(&root).unwrap_or(&p).display().to_string();
            Some((name, b))
        })
        .collect()
}

#[test]
#[ignore = "a sweep to compare two commits; prints one line per run"]
fn print_the_sweep() {
    let parts = stored().into_iter().chain(ordinary());
    for (name, b) in parts {
        for (pull, pulls) in [("z", [0.0, 0.0, 1.0]), ("x", [1.0, 0.0, 0.0])] {
            if pull == "x" && !name.ends_with(".json") {
                continue;
            }
            for m in ["pp", "abs"] {
                for spacing in [2.0, 1.0, 0.5] {
                    let s = Settings {
                        material: m.into(),
                        spacing,
                        pull: pulls,
                        ..Settings::default()
                    };
                    let found = match mold::check("part", &b, &s) {
                        Ok(c) => c
                            .report
                            .findings
                            .iter()
                            .filter(|f| f.rule_id == "MOLD-WALL-VAR")
                            .map(|f| f.why.measured.clone().unwrap_or_default())
                            .collect::<Vec<_>>()
                            .join(" | "),
                        Err(e) => format!("error: {e}"),
                    };
                    println!("SWEEP\t{name}\t{pull}\t{m}\t{spacing}\t{found}");
                }
            }
        }
    }
}
