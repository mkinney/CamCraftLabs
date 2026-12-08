//! `audit_toolpath`: the cl-check pipeline (CamCraftLabs#21) over the cases
//! of a TOML case file, reported in the shared finding form. The case file
//! and the CamCraft checkout it points at are both limited to the server's
//! root, like every other input. Provenance: the case file format and the
//! check pipeline are cl-check's own (`crates/cl-check`, pilot/clcheck);
//! this module only reads the arguments, keeps the paths inside the root
//! and maps the reports.

use std::path::Path;

use cl_check::case::Harness;
use findings::Finding;
use serde_json::Value;

use crate::files::Access;

/// The operator's default harness: the containers and the paths inside them
/// that `pilot/clcheck/containers.sh` brings up (the pilot's own
/// `cases.toml`). The server's `--harness` file replaces it.
pub fn default_harness() -> Harness {
    Harness {
        ocl_container: "labs-clcheck-ocl".into(),
        cam_container: "labs-clcheck-cam".into(),
        camcraft_dir: "/w/cc".into(),
        work_dir: "/w/out".into(),
        py_dir: "/w/py".into(),
    }
}

/// Runs the cases of `cases` (a TOML file) against the CamCraft checkout
/// `camcraft`, on the local docker host only: the caller is a model, and a
/// `host` from the call could be an ssh option or another machine (the
/// cl-check CLI keeps `host` for the operator). `only` keeps the case whose
/// name contains it, and `sim` adds the CAMotics simulation.
pub fn run(
    access: &Access,
    cases: &str,
    camcraft: &str,
    harness: &Harness,
    only: Option<&str>,
    sim: bool,
) -> Result<Vec<Finding>, String> {
    let root = access.dir(camcraft)?;
    let text = access.read(cases, &["toml"])?;
    let file = cl_check::case::CaseFile::parse(&text)
        .map_err(|e| format!("{cases}: not a case file: {e}"))?;
    // The harness of the run is the operator's, not the case file's: the
    // case file is data a model may have written, and its containers and
    // the paths inside them must not select what runs on the docker host
    // (`docker exec <container>`, `mkdir`/`tee` in it).
    if &file.harness != harness {
        return Err(format!(
            "{cases}: [harness] is not the operator's harness: the containers and the paths inside them come from the server, not from the case file"
        ));
    }
    let picked: Vec<&cl_check::case::Case> = file
        .case
        .iter()
        .filter(|c| only.is_none_or(|o| c.name.contains(o)))
        .collect();
    if picked.is_empty() {
        return Err(format!("{cases}: no case matches `{}`", only.unwrap_or("")));
    }
    // Every path the run reads must stay inside the checkout: the case file
    // is data a model may have written, and `..` in it must not escape.
    for c in &picked {
        for p in [&c.nc, &c.mesh] {
            inside(&root, p, &c.name)?;
        }
        if let Some(p) = &c.camproj {
            inside(&root, p, &c.name)?;
        }
    }
    // cl-check joins the checkout with the case paths; the canonical root
    // is what the path checks above judged.
    let checkout = root.to_string_lossy().trim_end_matches('/').to_string();
    let opt = cl_check::run::Options {
        host: "local",
        camcraft: &checkout,
        cl: true,
        sim,
    };
    let mut out = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    for c in &picked {
        let rep = cl_check::run::case(&file, c, &opt);
        if !rep.errors.is_empty() {
            errors.extend(rep.errors.iter().map(|e| format!("{}: {e}", c.name)));
        }
        out.extend(cl_check::report::shared(&rep, c, &file.tolerance));
    }
    if !errors.is_empty() {
        return Err(errors.join("\n"));
    }
    Ok(out)
}

/// The case path `p` joined to `root` must stay inside `root`.
fn inside(root: &Path, p: &str, case: &str) -> Result<(), String> {
    let joined = root.join(p);
    let real = joined
        .canonicalize()
        .map_err(|e| format!("{case}: {p}: {e}"))?;
    if !real.starts_with(root) {
        return Err(format!("{case}: {p} leaves the CamCraft checkout"));
    }
    Ok(())
}

/// The arguments of an `audit_toolpath` call: `cases` and `camcraft` are
/// required strings, `case` a string and `sim` a boolean; anything else is a
/// bad call, `host` named or unnamed: the tool runs on the local docker host
/// only, and a `host` from the call must never reach a command line.
pub fn args(
    obj: &serde_json::Map<String, Value>,
) -> Result<(String, String, Option<String>, bool), String> {
    let need = |k: &str| match obj.get(k) {
        Some(Value::String(s)) => Ok(s.clone()),
        Some(_) => Err(format!("`{k}` must be a string")),
        None => Err(format!("`{k}` is required")),
    };
    let sim = match obj.get("sim") {
        None | Some(Value::Null) => Ok(false),
        Some(Value::Bool(b)) => Ok(*b),
        Some(_) => Err("`sim` must be a boolean".to_string()),
    }?;
    let cases = need("cases")?;
    let camcraft = need("camcraft")?;
    let only = match obj.get("case") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) => Some(s.clone()),
        Some(_) => return Err("`case` must be a string".into()),
    };
    match obj.get("host") {
        None | Some(Value::Null) => {}
        Some(_) => {
            return Err(
                "`host` is not accepted: the tool runs on the local docker host only".into(),
            );
        }
    }
    Ok((cases, camcraft, only, sim))
}
