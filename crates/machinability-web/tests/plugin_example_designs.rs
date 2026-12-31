//! Each SolidCraft design of the examples (CamCraftLabs#1643) is the part of the STEP file beside it.
//! `plugin_examples.rs` holds the STEP files to the page; this test holds the designs, which the page
//! tells people to open, and the command scripts to the STEP files. SolidCraft headless reads a design,
//! so `tools/solidcraft-parts/plugin-examples/check.sh` exports each design and each script first and
//! then runs the ignored test here. CI does that in the job `tooling` of `plugin-release.yml`.
//! What it does not see: colours, names, and how a design is built up, when the shape is the same.
//! Provenance: our own tests on our own parts.

use machinability::brep::{Brep, Face};
use machinability::settings::{six_axes, top_only};
use machinability::{Settings, analyze};
use std::path::{Path, PathBuf};

/// The folder with `<name>.design.step` and `<name>.script.step`, which check.sh writes.
const EXPORTED: &str = "EXAMPLE_EXPORTS";
/// How far two exports of one part may differ: mm for a place or a radius, mm2 for the area of a face.
const PLACE: f64 = 0.001;
const AREA: f64 = 0.01;

fn examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../release/solidcraft-machinability/repo/examples")
}

/// The names of the examples: each file of the folder with this ending, sorted.
fn names(ext: &str) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(examples())
        .expect("the examples")
        .map(|e| {
            let name = e.expect("an entry").file_name();
            name.to_string_lossy().into_owned()
        })
        .filter_map(|n| n.strip_suffix(ext).map(str::to_string))
        .collect();
    out.sort();
    out
}

/// A part and what its rating says.
struct Part {
    brep: Brep,
    ratings: Vec<String>,
}

fn part(path: &Path) -> Result<Part, String> {
    let named = |e: String| format!("{}: {e}", path.display());
    let text = std::fs::read_to_string(path).map_err(|e| named(e.to_string()))?;
    let brep = machinability_web::step::read_within(&text, 0.01).map_err(named)?;
    let ratings = ratings(&brep).map_err(named)?;
    Ok(Part { brep, ratings })
}

fn near(a: [f64; 3], b: [f64; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() <= PLACE)
}

fn same_face(a: &Brep, f: &Face, b: &Brep, g: &Face) -> bool {
    let radius = match (f.radius, g.radius) {
        (Some(x), Some(y)) => (x - y).abs() <= PLACE,
        (x, y) => x.is_none() && y.is_none(),
    };
    f.kind == g.kind
        && f.concave == g.concave
        && radius
        && (f.area - g.area).abs() <= AREA
        && near(a.centre(f), b.centre(g))
}

/// What the rating says, from the top and from six sides.
fn ratings(b: &Brep) -> Result<Vec<String>, String> {
    [top_only(), six_axes()]
        .into_iter()
        .map(|directions| {
            let s = Settings {
                directions,
                ..Settings::default()
            };
            let a = analyze("part", b, &s)?;
            let found = a.report.findings.iter();
            let mut rules: Vec<&str> = found.map(|f| f.rule_id.as_str()).collect();
            rules.sort_unstable();
            Ok(format!(
                "score {:.1}, {}, {}, {rules:?}",
                a.score, a.verdict, a.setups_text
            ))
        })
        .collect()
}

/// How the part `b` differs from `a`: volume, box, faces (kind, radius, area and place), rating.
fn differences(first: &Part, second: &Part) -> Vec<String> {
    let (a, b) = (&first.brep, &second.brep);
    let mut out = Vec::new();
    if (a.volume - b.volume).abs() > 1e-5 * a.volume {
        out.push(format!("volume {:.2}, not {:.2}", b.volume, a.volume));
    }
    let ((lo, hi), (lo2, hi2)) = (a.bbox(), b.bbox());
    if !near(lo, lo2) || !near(hi, hi2) {
        out.push(format!("box {lo2:.3?} {hi2:.3?}, not {lo:.3?} {hi:.3?}"));
    }
    if a.faces.len() != b.faces.len() {
        out.push(format!("{} faces, not {}", b.faces.len(), a.faces.len()));
    }
    let mut left: Vec<&Face> = b.faces.iter().collect();
    for f in &a.faces {
        match left.iter().position(|g| same_face(a, f, b, g)) {
            Some(i) => {
                left.swap_remove(i);
            }
            None => out.push(format!(
                "no {} of {:.2} mm2 at {:.3?}",
                f.kind,
                f.area,
                a.centre(f)
            )),
        }
    }
    if first.ratings != second.ratings {
        out.push(format!(
            "rating {:?}, not {:?}",
            second.ratings, first.ratings
        ));
    }
    out
}

/// The comparison tells every two examples apart, also a part and the same part after its change:
/// a design made from an older script, or two designs swapped, does not pass.
#[test]
fn no_two_examples_are_the_same_part() {
    let names = names(".step");
    let parts: Vec<Part> = names
        .iter()
        .map(|n| part(&examples().join(format!("{n}.step"))).expect("a part"))
        .collect();
    assert!(parts.len() > 1, "{names:?}");
    for (i, a) in parts.iter().enumerate() {
        for (j, b) in parts.iter().enumerate() {
            let found = differences(a, b);
            let (x, y) = (&names[i], &names[j]);
            assert_eq!(found.is_empty(), i == j, "{x} and {y}: {found:?}");
        }
    }
}

/// What is wrong with the exports of these examples: `<name>.design.step` and `<name>.script.step` in
/// the folder `exported`, each against the STEP file of the example.
fn wrong(exported: &Path, names: &[String]) -> Vec<String> {
    let mut fails = Vec::new();
    for name in names {
        let step = part(&examples().join(format!("{name}.step"))).expect("the STEP file");
        for source in ["design", "script"] {
            let made = part(&exported.join(format!("{name}.{source}.step")));
            match made.map(|made| differences(&step, &made)) {
                Ok(found) if found.is_empty() => println!("{name}: the {source} is the same part"),
                Ok(found) => fails.push(format!(
                    "{name}: the {source} is not the part of {name}.step; `make.sh {name}` makes \
                     both files again\n  {}",
                    found.join("\n  ")
                )),
                Err(e) => fails.push(e),
            }
        }
    }
    fails
}

/// The STEP files stand in for the exports: the same part passes; the part before its change, as the
/// design or as the script, and an export that is missing do not.
#[test]
fn an_older_design_or_script_is_found() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("example-exports");
    std::fs::create_dir_all(&dir).expect("the folder");
    let name = "4-thin-wall-after";
    let put = |source: &str, from: &str| {
        let to = dir.join(format!("{name}.{source}.step"));
        std::fs::copy(examples().join(format!("{from}.step")), to).expect("copied");
    };
    let look = || wrong(&dir, &[name.to_string()]);
    put("design", name);
    put("script", name);
    assert_eq!(look(), Vec::<String>::new());
    for source in ["design", "script"] {
        put(source, "4-thin-wall");
        let found = look();
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains(&format!("the {source} is not the part")));
        put(source, name);
    }
    std::fs::remove_file(dir.join(format!("{name}.design.step"))).expect("removed");
    assert_eq!(look().len(), 1);
}

#[test]
#[ignore = "needs SolidCraft headless: run tools/solidcraft-parts/plugin-examples/check.sh"]
fn each_design_and_each_script_is_the_part_of_its_step_file() {
    let exported = PathBuf::from(std::env::var(EXPORTED).expect("run it with check.sh"));
    let names = names(".sc");
    assert!(!names.is_empty(), "no designs");
    let fails = wrong(&exported, &names);
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}
