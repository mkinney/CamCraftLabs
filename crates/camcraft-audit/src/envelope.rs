//! Where the cached toolpaths go (CamCraftLabs#93): through a fixture
//! (PRJ-SET-07), or over a longer way than the machine's axis travels
//! (PRJ-SET-08), and the post against the one the machine names
//! (PRJ-SET-09). Provenance: our own geometry on the project's own data; the
//! layout is read from CamCraft's project file (main `f35e20fa`: a fixture
//! is a model entity with a `fixture` key, its `facets` placed by its
//! `translation` and `rotation`; `machine.machine.axes[].travel` is
//! `[min, max]`; `machine.machine.post` is the post the machine file names;
//! `post.named` the project's).

use findings::{Finding, Severity};
use serde_json::Value;

use crate::audit_project::{Spec, build, number};
use crate::cached::{Path, path, points};
use crate::heights::unrotated;
use crate::op_rules::{Op, same_setup};
use crate::posted::MILL3;

/// The distance between two tested points of a path, mm.
const STEP: f64 = 1.0;

/// Slack for touching faces and for rounding, mm.
const SLACK: f64 = 0.01;

/// The findings of the rules of this module.
pub(crate) fn check(label: &str, doc: &Value, entities: &[Value], ops: &[Op]) -> Vec<Finding> {
    let setups: Vec<&Value> = entities
        .iter()
        .filter(|e| e["kind"].as_str() == Some("setup"))
        .collect();
    let paths: Vec<(&Op, Path)> = ops
        .iter()
        .filter(|o| MILL3.contains(&o.kind))
        .filter_map(|o| Some((o, path(o.entity)?)))
        .filter(|(_, p)| p.plain)
        .collect();
    let mut out = fixtures(label, entities, &paths, setups.len() > 1);
    out.extend(travel(label, doc, entities, &setups, &paths));
    out.extend(post(label, doc, &setups));
    out
}

/// A point turned by the unit quaternion `(x, y, z, w)` and moved.
fn place(p: [f64; 3], q: [f64; 4], t: [f64; 3]) -> [f64; 3] {
    let [x, y, z, w] = q;
    let cross = |a: [f64; 3], b: [f64; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let v = [x, y, z];
    let c = cross(v, p).map(|c| 2.0 * c);
    let d = cross(v, c);
    std::array::from_fn(|i| p[i] + w * c[i] + d[i] + t[i])
}

fn floats<const N: usize>(v: &Value) -> Option<[f64; N]> {
    let a = v.as_array().filter(|a| a.len() == N)?;
    let mut out = [0.0; N];
    for (o, x) in out.iter_mut().zip(a) {
        *o = x.as_f64()?;
    }
    Some(out)
}

/// One fixture's placed facets and their bounds.
struct Steel<'a> {
    name: &'a str,
    setup: Option<&'a str>,
    facets: Vec<[[f64; 3]; 3]>,
    lo: [f64; 3],
    hi: [f64; 3],
}

impl<'a> Steel<'a> {
    fn read(e: &'a Value) -> Option<Steel<'a>> {
        if !e["fixture"].is_object() {
            return None;
        }
        let t = floats::<3>(&e["translation"])?;
        let q = floats::<4>(&e["rotation"]).unwrap_or([0.0, 0.0, 0.0, 1.0]);
        let mut facets = Vec::new();
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for f in e["facets"].as_array()? {
            let mut tri = [[0.0; 3]; 3];
            for (corner, v) in tri.iter_mut().zip(f.as_array()?) {
                *corner = place(floats::<3>(v)?, q, t);
                for i in 0..3 {
                    lo[i] = lo[i].min(corner[i]);
                    hi[i] = hi[i].max(corner[i]);
                }
            }
            facets.push(tri);
        }
        Some(Steel {
            name: e["name"].as_str().unwrap_or("(unnamed fixture)"),
            setup: e["fixture"]["setup"].as_str(),
            facets,
            lo,
            hi,
        })
    }

    /// True when the vertical line at `(x, y)` meets a facet between the
    /// heights `from` and `to`.
    fn above(&self, x: f64, y: f64, from: f64, to: f64) -> bool {
        self.facets.iter().any(|[a, b, c]| {
            let det = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
            if det.abs() < 1e-12 {
                return false; // A vertical facet: its neighbours are met instead.
            }
            let u = ((b[1] - c[1]) * (x - c[0]) + (c[0] - b[0]) * (y - c[1])) / det;
            let v = ((c[1] - a[1]) * (x - c[0]) + (a[0] - c[0]) * (y - c[1])) / det;
            let w = 1.0 - u - v;
            let z = u * a[2] + v * b[2] + w * c[2];
            u >= 0.0 && v >= 0.0 && w >= 0.0 && z > from + SLACK && z <= to
        })
    }

    /// True when a tool with its tip at `p` is in the steel. The tool's own
    /// axis is solid from the tip up, whatever its form; a flat end mill also
    /// fills its radius `rim` over its flutes.
    fn struck(&self, p: [f64; 3], rim: Option<(f64, f64)>) -> bool {
        let r = rim.map_or(0.0, |r| r.0);
        if p[2] >= self.hi[2] || (0..2).any(|i| p[i] < self.lo[i] - r || p[i] > self.hi[i] + r) {
            return false;
        }
        if self.above(p[0], p[1], p[2], f64::INFINITY) {
            return true;
        }
        rim.is_some_and(|(r, flute)| {
            (0..16).any(|k| {
                let (s, c) = (std::f64::consts::TAU * f64::from(k) / 16.0).sin_cos();
                self.above(p[0] + r * c, p[1] + r * s, p[2], p[2] + flute)
            })
        })
    }
}

/// The flat bottom of an end mill: its radius without the corner, less the
/// slack, and the length of its flutes.
fn rim(tool: Option<&Value>) -> Option<(f64, f64)> {
    let t = tool.filter(|t| t["kind"].as_str() == Some("end_mill"))?;
    let r = number(t, "diameter")? / 2.0 - number(t, "corner_r").unwrap_or(0.0) - SLACK;
    let flute = number(t, "flute_len")?;
    (r > 0.0 && flute > 0.0).then_some((r, flute))
}

fn fixtures(label: &str, entities: &[Value], paths: &[(&Op, Path)], several: bool) -> Vec<Finding> {
    let steel: Vec<Steel> = entities.iter().filter_map(Steel::read).collect();
    let mut out = Vec::new();
    for (op, path) in paths {
        let rim = rim(op.tool);
        for s in &steel {
            if !same_setup(op.setup, s.setup, several) {
                continue;
            }
            let Some(p) = path.moves.iter().find_map(|m| {
                points(m.from, m.to, m.arc, STEP)
                    .into_iter()
                    .find(|p| s.struck(*p, rim))
            }) else {
                continue;
            };
            out.push(build(label, Spec {
                rule: "PRJ-SET-07",
                severity: Severity::WillFail,
                what: format!("operation `{}` runs its tool through the fixture `{}`", op.name, s.name),
                detail: format!("operation {}, fixture {}", op.name, s.name),
                why: "The toolpath meets the fixture's own solid: the tool cuts into the vise or the clamp, which breaks the tool and can let the part go.".into(),
                values: Some((
                    format!("tool tip at X{:.3} Y{:.3} Z{:.3}", p[0], p[1], p[2]),
                    format!("clear of the fixture, whose top is at Z{:.3}", s.hi[2]),
                )),
                fixes: vec![
                    ("Move the fixture, or hold the part lower or from other sides.", "A smaller grip holds less cutting force."),
                    ("Keep the operation away from the fixture (a smaller area or a higher bottom).", "The area left uncut needs another setup."),
                ],
            }));
        }
    }
    out
}

/// The way an axis goes in one setup against its stroke (PRJ-SET-08). Where
/// the part sits on the table is not in the project, so only a way longer
/// than the whole stroke is reported: no placement can make it fit.
fn travel(
    label: &str,
    doc: &Value,
    entities: &[Value],
    setups: &[&Value],
    paths: &[(&Op, Path)],
) -> Vec<Finding> {
    let Some(axes) = doc["machine"]["machine"]["axes"].as_array() else {
        return Vec::new();
    };
    // A turned work offset turns the part's axes against the machine's.
    if entities
        .iter()
        .any(|e| e["kind"].as_str() == Some("wcs") && !e["rotation"].is_null() && !unrotated(e))
    {
        return Vec::new();
    }
    let mut names: Vec<Option<&str>> = Vec::new();
    for (op, _) in paths {
        let name = if setups.len() > 1 { op.setup } else { None };
        if !names.contains(&name) {
            names.push(name);
        }
    }
    let mut out = Vec::new();
    for name in names {
        // With one setup or none, every operation is in it. With several,
        // an operation that names none is left out, never guessed.
        let setup = match (setups.len(), name) {
            (0, _) => None,
            (1, _) => Some(setups[0]),
            (_, None) => continue,
            (_, Some(n)) => setups
                .iter()
                .copied()
                .find(|s| s["name"].as_str() == Some(n)),
        };
        if setup.is_some_and(|s| !s["setup"]["machine"].is_null()) {
            continue;
        }
        for (i, letter) in ["X", "Y", "Z"].iter().enumerate() {
            let Some([lo, hi]) = axes
                .iter()
                .find(|a| a["name"].as_str() == Some(letter))
                .and_then(|a| floats::<2>(&a["travel"]))
            else {
                continue;
            };
            let ends = paths
                .iter()
                .filter(|(o, _)| setups.len() < 2 || o.setup == name)
                .flat_map(|(_, p)| p.moves.iter().flat_map(|m| [m.from[i], m.to[i]]));
            let (a, b) = ends.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), z| {
                (a.min(z), b.max(z))
            });
            let stroke = (hi - lo).abs();
            if stroke <= 0.0 || b - a <= stroke + SLACK {
                continue;
            }
            let place = setup
                .and_then(|s| s["name"].as_str())
                .map_or_else(|| "project".to_string(), |n| format!("setup {n}"));
            out.push(build(label, Spec {
                rule: "PRJ-SET-08",
                severity: Severity::WillFail,
                what: format!("the toolpaths go {:.3} mm along {letter}, more than the machine's {letter} axis travels", b - a),
                detail: format!("{place}, axis {letter}"),
                why: "An axis cannot go farther than its stroke. The way is longer than the whole stroke, so no place of the part on the table makes it fit: the control stops on its travel limit.".into(),
                values: Some((
                    format!("{letter} from {a:.3} to {b:.3}"),
                    format!("stroke {stroke:.3} mm"),
                )),
                fixes: vec![
                    ("Split the work into two setups that each fit the stroke.", "A second setup needs its own zero, which adds an alignment error."),
                    ("Use a machine with a longer axis, or turn the part so that its long side runs along the longer axis.", "The program must be posted again for it."),
                ],
            }));
        }
    }
    out
}

/// The old names CamCraft reads as a renamed post (its `posting_aliases.rs`);
/// a project or a machine file that says one of them is not compared.
const RENAMED: [&str; 2] = ["Agie native wire EDM", "Native wire EDM job files"];

/// The post the project uses against the one its machine names (PRJ-SET-09).
/// A setup with its own post or machine turns the rule off: the project's
/// post is then not the one that writes every program. A project that names
/// no post uses CamCraft's default and states nothing to compare.
fn post(label: &str, doc: &Value, setups: &[&Value]) -> Option<Finding> {
    let used = doc["post"]["named"].as_str()?;
    let named = doc["machine"]["machine"]["post"].as_str()?;
    if used == named
        || [used, named].iter().any(|n| RENAMED.contains(n))
        || setups
            .iter()
            .any(|s| !s["setup"]["post"].is_null() || !s["setup"]["machine"].is_null())
    {
        return None;
    }
    Some(build(label, Spec {
        rule: "PRJ-SET-09",
        severity: Severity::Note,
        what: format!("the project posts with `{used}`, but its machine names the post `{named}`"),
        detail: "project settings".into(),
        why: "The machine file names the post that writes its control's words. A program from another post can use codes, arcs or a tool change that this control reads in another way or refuses.".into(),
        values: Some((format!("post {used}"), format!("the machine's post {named}"))),
        fixes: vec![("Select the post the machine names, or mount the machine this post is for.", "A post that was picked on purpose (a tuned copy) can be right: check it on the control first.")],
    }))
}
