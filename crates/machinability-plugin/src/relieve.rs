//! Corner relief in the plugin (CamCraftLabs#1285): the other fix of a sharp inside corner, a
//! round cut that goes past the corner so that a square part fits. The words of the calls are
//! those of the CLI and the MCP tool (`shape`, `wall`, `radius`), and the geometry and the check
//! are the machinability crate's (relief.rs). Each relief is one `solid.cylinder` cut and all of
//! them are one plugin call, so one Undo takes them back. Plain Rust, tested natively; the host
//! calls are in component/relieve.rs.
//! Provenance: our own code.

use crate::faces::{self, ScFace};
use crate::text::{field_error, t, tf, tn};
use machinability::brep::Brep;
use machinability::fix::Outcome;
use machinability::relief::{self, Left, Options, Relief, Shape};
use machinability::{Analysis, Settings};
use serde_json::{Value, json};

/// The most corners one call relieves. SolidCraft gives a call 256 host calls, and each relief is
/// one of them.
pub const MOST: usize = 150;
/// Corners the status line names with their reason; the reply has all of them.
const SHOWN: usize = 2;
/// Bytes of a corner's reason the status line quotes.
const REASON_BYTES: usize = 200;
/// Words in a face's name that say that the face seals.
const SEALS: [&str; 3] = ["seal", "gasket", "o-ring"];

/// What a call asks for: `shape`, `wall` and `radius` (0: the default). `None` is the round of
/// fix.rs. `shape` given here wins over the call's own. An error comes with the name of its field.
pub fn options(
    params: &Value,
    shape: Option<Shape>,
) -> Result<Option<Options>, (&'static str, String)> {
    let word = |key: &'static str| match params.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.clone())),
        // The number of a face.
        Some(Value::Number(n)) => Ok(Some(n.to_string())),
        Some(_) => Err((key, field_error(key, t("error.text")))),
    };
    let given = match shape {
        Some(s) => Some(s.id().to_string()),
        None => word("shape")?,
    };
    // The shape alone first: what is refused after it is the wall.
    Options::parse(given.as_deref(), None, None).map_err(|e| ("shape", e))?;
    let read = Options::parse(given.as_deref(), word("wall")?.as_deref(), None);
    let Some(mut o) = read.map_err(|e| ("wall", e))? else {
        return Ok(None);
    };
    let radius = params.get("radius").filter(|v| !v.is_null());
    if radius.is_some_and(|v| v.as_f64() != Some(0.0)) {
        let r = crate::fix::radius(params, &Settings::default());
        o.radius = Some(r.map_err(|e| ("radius", e))?);
    }
    Ok(Some(o))
}

/// The faces whose SolidCraft name says that they seal: no relief is cut there.
pub fn sealing(brep: &Brep, sc: &[ScFace], matched: &[Option<usize>]) -> Vec<usize> {
    let seals = |name: &str| {
        let name = name.to_lowercase();
        SEALS.iter().any(|w| name.contains(w))
    };
    brep.faces
        .iter()
        .zip(matched)
        .filter(|(_, m)| {
            m.and_then(|m| sc.get(m))
                .and_then(|f| f.name.as_deref())
                .is_some_and(seals)
        })
        .map(|(f, _)| f.id)
        .collect()
}

/// The design before the fix.
pub struct Start {
    pub brep: Brep,
    pub before: Analysis,
    /// The settings, with the faces that seal.
    pub s: Settings,
}

/// Reads the exported design and rates it; `model_faces` are the `model.faces` replies.
pub fn start(step_text: &str, s: &Settings, model_faces: &[Value]) -> Result<Start, String> {
    let brep = machinability_web::step::read(step_text)?;
    let sc: Vec<ScFace> = model_faces
        .iter()
        .enumerate()
        .flat_map(|(b, reply)| faces::parse_model_faces(b, reply))
        .collect();
    let matched = faces::match_faces(&brep, &sc);
    let mut s = s.clone();
    s.seal_faces.extend(sealing(&brep, &sc, &matched));
    let before = machinability::analyze("design", &brep, &s)?;
    Ok(Start { brep, before, s })
}

/// Leaves the corners after the first [`MOST`] for another call.
pub fn cap(plan: &mut relief::Plan) {
    let rest = plan.reliefs.split_off(plan.reliefs.len().min(MOST));
    plan.left.extend(rest.into_iter().map(|r| Left {
        number: r.number,
        at: r.at,
        why: tf("relieve.too_many", &[("n", &r.number), ("most", &MOST)]),
    }));
    plan.left.sort_by_key(|l| l.number);
}

/// Checks the design SolidCraft changed ([`relief::accept`]). On an error the plugin takes the
/// reliefs back.
pub fn check(p: &Start, reliefs: &[Relief], after_text: &str) -> Result<Outcome, String> {
    let brep = machinability_web::step::read(after_text)
        .map_err(|e| tf("fix.unreadable", &[("reason", &e)]))?;
    let after = machinability::analyze("design", &brep, &p.s)?;
    relief::accept(
        (&p.brep, &p.before),
        (&brep, &after),
        reliefs,
        &p.s,
        crate::fix::slack(&p.brep, &brep),
        t("fix.nothing_changed"),
    )
}

/// The first corners that were left, each with its reason, and how many more there are.
fn reasons(left: &[Left]) -> String {
    let mut parts: Vec<String> = left
        .iter()
        .take(SHOWN)
        .map(|l| crate::fix::clip(&l.why, REASON_BYTES))
        .collect();
    if let Some(rest) = left.get(SHOWN..).filter(|r| !r.is_empty()) {
        let numbers: Vec<usize> = rest.iter().map(|l| l.number).collect();
        parts.push(tf(
            "relieve.more",
            &[("n", &rest.len()), ("list", &crate::fix::numbers(&numbers))],
        ));
    }
    parts.join("; ")
}

/// The panel's status line after a fix.
pub fn status(o: &Outcome, plan: &relief::Plan) -> String {
    let done = tn(
        ("relieve.done.one", "relieve.done.other"),
        o.corners,
        &[
            ("radius", &relief::radii(&plan.reliefs)),
            ("score", &crate::fix::score(o)),
        ],
    );
    if plan.left.is_empty() {
        return done;
    }
    let left = tn(
        ("relieve.left.one", "relieve.left.other"),
        plan.left.len(),
        &[("why", &reasons(&plan.left))],
    );
    format!("{done} {left}")
}

fn left_json(left: &[Left]) -> Vec<Value> {
    left.iter()
        .map(|l| json!({"finding": l.number, "at": l.at, "why": l.why}))
        .collect()
}

/// The reply of a fix: that of the round (fix.rs), with the shape and each relief.
pub fn reply(o: &Outcome, plan: &relief::Plan, shape: Shape) -> Value {
    let mut v = crate::fix::reply(o);
    v["shape"] = shape.id().into();
    v["chosen"] = (o.corners + plan.left.len()).into();
    v["refused"] = left_json(&plan.left).into();
    v["reliefs"] = json!(plan.reliefs);
    v["status"] = status(o, plan).into();
    v
}

/// A fix that applies nothing: the reply and the panel's status line.
pub fn refusal(left: &[Left], shape: Shape) -> (Value, String) {
    let status = tf(
        "relieve.none",
        &[("n", &left.len()), ("why", &reasons(left))],
    );
    let reply = json!({
        "applied": false,
        "rule": machinability::fix::SHARP_CORNER,
        "shape": shape.id(),
        "corners": 0,
        "chosen": left.len(),
        "refused": left_json(left),
        "status": status,
    });
    (reply, status)
}
