//! Runs the checks of one case: samples the toolpath here, asks the oracles
//! (OpenCAMLib drop-cutter, CAMotics, trimesh) that run as external programs
//! in containers, and applies the tolerances to their answers. Source: our
//! own design; the oracles' inputs and outputs are in pilot/clcheck/py.

use std::io::Write as _;
use std::process::{Command, Stdio};
use std::time::Instant;

use crate::axis_report::{axis_findings, nc_oracle_result};
use crate::case::{Case, CaseFile};
use crate::findings::{self, Finding, PathStats};
use crate::report::{CaseReport, PathCheck, StockCheck};
use crate::sample::{Sample, sample};
use crate::{Move, MoveKind, camotics, cl, index, nc};

/// Runs a program in a container: `docker exec -i <container>` on this
/// machine (`host` = "local") or on a docker host reached by ssh.
#[derive(Debug, Clone)]
pub struct Exec {
    prefix: Vec<String>,
}

impl Exec {
    /// `container` is a plain docker name (letters, digits, `_`, `.`, `-`):
    /// on an ssh host the command line goes through a remote shell, so a
    /// name with shell words in it must be refused, not quoted around.
    pub fn new(host: &str, container: &str) -> Result<Exec, String> {
        if container.is_empty()
            || !container
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        {
            return Err(format!(
                "container name `{container}` is not a plain docker name (letters, digits, `.`, `_`, `-`)"
            ));
        }
        let mut prefix: Vec<String> = Vec::new();
        if host != "local" {
            // `--` ends the ssh options: a host that starts with `-` is a
            // destination, never an option (the host is the operator's).
            prefix.extend(["ssh", "-o", "BatchMode=yes", "--", host].map(String::from));
        }
        prefix.extend(["docker", "exec", "-i", container].map(String::from));
        Ok(Exec { prefix })
    }

    /// Runs `args` with `stdin`; returns stdout. A failing program is an
    /// error with its stderr.
    pub fn run(&self, args: &[&str], stdin: &[u8]) -> Result<Vec<u8>, String> {
        let (prog, rest) = self.prefix.split_first().ok_or("empty command prefix")?;
        let mut child = Command::new(prog)
            .args(rest)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("{prog}: {e}"))?;
        let mut pipe = child.stdin.take().ok_or("no stdin pipe")?;
        let data = stdin.to_vec();
        let writer = std::thread::spawn(move || pipe.write_all(&data));
        let out = child
            .wait_with_output()
            .map_err(|e| format!("{prog}: {e}"))?;
        writer
            .join()
            .map_err(|_| "stdin writer panicked".to_string())?
            .map_err(|e| format!("writing stdin of {}: {e}", args.join(" ")))?;
        if !out.status.success() {
            return Err(format!(
                "{} failed ({}): {}",
                args.join(" "),
                out.status,
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        Ok(out.stdout)
    }
}

pub struct Options<'a> {
    pub host: &'a str,
    /// Local CamCraft checkout (same commit as the one in the containers).
    pub camcraft: &'a str,
    pub cl: bool,
    pub sim: bool,
}

pub fn case(file: &CaseFile, case: &Case, opt: &Options) -> CaseReport {
    let mut rep = CaseReport {
        case: case.name.clone(),
        nc: None,
        cl: None,
        sim: None,
        errors: Vec::new(),
    };
    let ocl = match Exec::new(opt.host, &file.harness.ocl_container) {
        Ok(ocl) => ocl,
        Err(e) => {
            rep.errors.push(e);
            return rep;
        }
    };
    let names = case.op_names();
    let project = match project(case, opt) {
        Ok(p) => p,
        Err(e) => {
            rep.errors.push(e);
            return rep;
        }
    };
    let rotary = match rotary(case, project.as_deref()) {
        Ok(r) => r,
        Err(e) => {
            rep.errors.push(e);
            return rep;
        }
    };
    let mut nc_moves = None;
    let mut refused = false;
    let nc_text = match std::fs::read_to_string(format!("{}/{}", opt.camcraft, case.nc)) {
        Ok(text) => Some(text),
        Err(e) => {
            rep.errors.push(format!("{}: {e}", case.nc));
            None
        }
    };
    if let Some(text) = &nc_text {
        // The moves before a refused line are checked, and the line is an error.
        let (moves, why) = nc::read_until(text, &names, &rotary);
        refused = why.is_some();
        if let Some(e) = why {
            rep.errors.push(format!("nc: {e}"));
        } else if moves.is_empty() {
            rep.errors.push(format!("nc: {}", crate::NO_MOVES));
        }
        nc_moves = Some(moves).filter(|m| !m.is_empty());
    }
    let cl = if opt.cl || case.indexed {
        match cl_moves(case, opt, project) {
            Ok(moves) => moves,
            Err(e) => {
                rep.errors.push(format!("cl: {e}"));
                None
            }
        }
    } else {
        None
    };
    let axis = match (&nc_moves, &cl) {
        (Some(nc), Some(cl)) => {
            let (found, error) = axis_findings(case, &rotary, nc, cl, &file.tolerance);
            // CL moves with no posted block are no news when the reader stopped.
            if let Some(e) = error.filter(|_| !refused) {
                rep.errors.push(format!("nc: {e}"));
            }
            found
        }
        _ => Vec::new(),
    };
    if let Some(moves) = &nc_moves {
        let feed_moves = moves.iter().filter(|m| m.kind == MoveKind::Feed).count();
        let (check, error) =
            nc_oracle_result(path_check(file, case, &ocl, moves), axis, feed_moves);
        rep.nc = check;
        if let Some(e) = error {
            rep.errors.push(format!("nc: {e}"));
        }
    }
    if opt.sim
        && !case.indexed
        && let Some(text) = &nc_text
    {
        match sim_check(file, case, opt, &ocl, text) {
            Ok(c) => rep.sim = Some(c),
            Err(e) => rep.errors.push(format!("sim: {e}")),
        }
    }
    if opt.cl
        && let Some(moves) = &cl
    {
        match path_check(file, case, &ocl, moves) {
            Ok(c) => rep.cl = Some(c),
            Err(e) => rep.errors.push(format!("cl: {e}")),
        }
    }
    rep
}

/// The project text of an indexed case, read once for the rotary axes and
/// the CL moves. Other cases read it only when their CL check runs.
fn project(case: &Case, opt: &Options) -> Result<Option<String>, String> {
    match case.camproj.as_ref().filter(|_| case.indexed) {
        Some(p) => std::fs::read_to_string(format!("{}/{}", opt.camcraft, p))
            .map(Some)
            .map_err(|e| format!("{p}: {e}")),
        None => Ok(None),
    }
}

/// The CL moves of a case, from the project text already read when possible.
fn cl_moves(
    case: &Case,
    opt: &Options,
    project: Option<String>,
) -> Result<Option<Vec<Move>>, String> {
    let Some(p) = &case.camproj else {
        return Ok(None);
    };
    let json = match project {
        Some(json) => json,
        None => std::fs::read_to_string(format!("{}/{}", opt.camcraft, p))
            .map_err(|e| format!("{p}: {e}"))?,
    };
    cl::read(&json, &case.op_names()).map(Some)
}

/// The rotary axes of an indexed case, from the machine in its project.
fn rotary(case: &Case, project: Option<&str>) -> Result<Vec<index::Rotary>, String> {
    if !case.indexed {
        return Ok(Vec::new());
    }
    let Some(json) = project else {
        return Err("camproj: indexed case has no project".into());
    };
    index::rotary_from_camproj(json, case.table_pivot)
}

/// The path check. Moves with one tool axis form one group: the group is
/// turned into the tool frame (moves here, the part mesh in the oracle) and
/// checked as 3-axis work. Findings go back into the part frame before they
/// are merged. A 3-axis case is one group with no turn. Feed moves that turn
/// the axis while they cut are counted in `simultaneous_moves`, not sampled.
fn path_check(
    file: &CaseFile,
    case: &Case,
    ocl: &Exec,
    moves: &[Move],
) -> Result<PathCheck, String> {
    let t0 = Instant::now();
    let mut all: Vec<Finding> = Vec::new();
    let mut stats: Option<PathStats> = None;
    let (turning, fixed): (Vec<Move>, Vec<Move>) = moves
        .iter()
        .cloned()
        .partition(|m| m.kind == MoveKind::Simultaneous);
    for (frame, group) in index::groups(&fixed) {
        let samples = sample(&group, file.tolerance.sample_step);
        let d = if samples.is_empty() {
            Vec::new()
        } else {
            drops(file, case, ocl, &group, &samples, &frame)?
        };
        let (findings, st) = findings::path(case, &group, &samples, &d, &file.tolerance)?;
        for mut f in findings {
            f.at = index::to_part(&frame, f.at);
            all.push(f);
        }
        match stats.as_mut() {
            Some(s) => s.merge(&st),
            None => stats = Some(st),
        }
    }
    let mut stats = stats.unwrap_or_default();
    stats.simultaneous_moves = turning.len();
    Ok(PathCheck {
        stats,
        findings: all,
        seconds: t0.elapsed().as_secs_f64(),
    })
}

/// Drop-cutter Z of each sample for its operation's tool, grown by each
/// level of `findings::grow_levels`.
fn drops(
    file: &CaseFile,
    case: &Case,
    ocl: &Exec,
    moves: &[Move],
    samples: &[Sample],
    frame: &index::Mat,
) -> Result<Vec<Vec<f64>>, String> {
    let levels = file.tolerance.stock_to_leave_levels;
    let (args, first) = index::oracle_args(
        &format!("{}/ocl_drop.py", file.harness.py_dir),
        &format!("{}/{}", file.harness.camcraft_dir, case.mesh),
        frame,
        &case.op,
        levels,
    );
    let mut input = String::with_capacity(samples.len() * 48);
    let mut per = Vec::with_capacity(samples.len());
    for s in samples {
        let op = moves[s.mv].op;
        let n = findings::sample_levels(case, moves, s, levels).len();
        for k in 0..n {
            input.push_str(&format!("{} {:.6} {:.6}\n", first[op] + k, s.p[0], s.p[1]));
        }
        per.push(n);
    }
    let mut argv = vec!["python3"];
    argv.extend(args.iter().map(String::as_str));
    let out = ocl.run(&argv, input.as_bytes())?;
    let vals: Vec<f64> = String::from_utf8_lossy(&out)
        .lines()
        .map(|l| {
            l.trim()
                .parse::<f64>()
                .map_err(|e| format!("ocl_drop output {l:?}: {e}"))
        })
        .collect::<Result<_, _>>()?;
    let want: usize = per.iter().sum();
    if vals.len() != want {
        return Err(format!(
            "ocl_drop gave {} values for {want} queries",
            vals.len()
        ));
    }
    let mut it = vals.into_iter();
    Ok(per.iter().map(|&n| it.by_ref().take(n).collect()).collect())
}

fn sim_check(
    file: &CaseFile,
    case: &Case,
    opt: &Options,
    ocl: &Exec,
    text: &str,
) -> Result<StockCheck, String> {
    let cam = Exec::new(opt.host, &file.harness.cam_container)?;
    let h = &file.harness;
    let base = case.name.replace('/', "-");
    let (ncs, rewritten) = camotics::sanitize(text)?;
    let proj = camotics::project(case, file.tolerance.sim_resolution, &format!("{base}.nc"))?;
    let (ncp, projp, stl) = (
        format!("{}/{base}.nc", h.work_dir),
        format!("{}/{base}.camotics", h.work_dir),
        format!("{}/{base}-cut.stl", h.work_dir),
    );
    cam.run(&["mkdir", "-p", &h.work_dir], b"")?;
    cam.run(&["tee", &ncp], ncs.as_bytes())?;
    let pj = serde_json::to_string_pretty(&proj).map_err(|e| e.to_string())?;
    cam.run(&["tee", &projp], pj.as_bytes())?;
    let t0 = Instant::now();
    cam.run(&["camsim", "-q", "--binary", &projp, &stl], b"")?;
    let sim_seconds = t0.elapsed().as_secs_f64();
    let t1 = Instant::now();
    let tol = &file.tolerance;
    let mut args = vec![
        format!("{}/stock_cmp.py", h.py_dir),
        stl.clone(),
        format!("{}/{}", h.camcraft_dir, case.mesh),
        tol.envelope_grid.to_string(),
        tol.envelope_dilate.to_string(),
    ];
    for o in &case.op {
        args.push(format!(
            "{}:{}:{}",
            o.cutter_spec(0.0),
            o.stock_to_leave,
            o.floor_z
        ));
    }
    let mut argv = vec!["python3"];
    argv.extend(args.iter().map(String::as_str));
    let out = ocl.run(&argv, b"")?;
    let rows = findings::parse_rows(&String::from_utf8_lossy(&out))?;
    let (findings, stats) = findings::stock(case, &rows, tol);
    Ok(StockCheck {
        rewritten_lines: rewritten,
        stats,
        findings,
        sim_seconds,
        compare_seconds: t1.elapsed().as_secs_f64(),
    })
}

#[cfg(test)]
#[path = "run_tests.rs"]
mod tests;
