//! Targets: the post (CL in, NC out) of `camcraft-post`, and the G-code
//! parser of `camcraft-gcode` that reads the result back.
//! Provenance: our own harness. The post script and the machine are CamCraft's
//! own (`assets/posts/fanuc.cps`, `assets/machines/3axis-vmc.mch`), read from
//! the read-only clone at run time.

use crate::bytes::Bytes;
use crate::gen2d::{check_path, too_big};
use crate::plane::loops;
use camcraft_cl::cl::text;
use camcraft_gcode::{MAX_ABS_MM, ParseOptions, ReferencePositions, parse_with};
use camcraft_geometry::geo2d::Region;
use camcraft_motion::entry::Entry3D;
use camcraft_motion::links::Links;
use camcraft_motion::machining2d::{PocketParams, PocketStrategy, pocket};
use camcraft_post::post::post;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::OnceLock;

/// The CamCraft clone: `CAMCRAFT_DIR`, else `scratch/camcraft` of this repository.
pub fn camcraft_dir() -> PathBuf {
    match std::env::var_os("CAMCRAFT_DIR") {
        Some(d) => PathBuf::from(d),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../scratch/camcraft"),
    }
}

fn assets() -> Result<&'static (String, Value), String> {
    static CELL: OnceLock<Result<(String, Value), String>> = OnceLock::new();
    CELL.get_or_init(|| {
        let root = camcraft_dir();
        let cps = std::fs::read_to_string(root.join("assets/posts/fanuc.cps"))
            .map_err(|e| format!("fanuc.cps: {e}"))?;
        let mch = std::fs::read_to_string(root.join("assets/machines/3axis-vmc.mch"))
            .map_err(|e| format!("3axis-vmc.mch: {e}"))?;
        let mch = serde_json::from_str(&mch).map_err(|e| format!("3axis-vmc.mch: {e}"))?;
        Ok((cps, mch))
    })
    .as_ref()
    .map_err(Clone::clone)
}

/// The posted program parses back, and no coordinate leaves the numeric range.
fn read_back(program: &str) -> Result<(), String> {
    let options = ParseOptions {
        references: ReferencePositions::zero(),
        ..ParseOptions::default()
    };
    match parse_with(program, &options) {
        Ok(p) => {
            for m in p.sections.iter().flat_map(|s| s.toolpath.moves.iter()) {
                for q in [m.from, m.to] {
                    if ![q.x, q.y, q.z]
                        .iter()
                        .all(|v| v.is_finite() && v.abs() <= MAX_ABS_MM)
                    {
                        return Err(format!(
                            "the posted program has a coordinate out of range: ({}, {}, {})",
                            q.x, q.y, q.z
                        ));
                    }
                }
            }
            Ok(())
        }
        Err(e) if e.to_string().trim().is_empty() => Err("gcode parse: empty error text".into()),
        Err(e) => Err(format!("the posted program does not parse: {e}")),
    }
}

/// Post any stream text: a clean error or a program that parses back.
pub fn post_stream(data: &[u8]) -> Result<(), String> {
    let (cps, mch) = assets()?;
    let text = String::from_utf8_lossy(data);
    match post(cps, mch, &text) {
        Ok(out) => read_back(&out.program),
        Err(e) if e.to_string().trim().is_empty() => Err("post: empty error text".into()),
        Err(_) => Ok(()),
    }
}

/// The whole chain: a region and parameters become a pocket, the pocket
/// becomes CL text, the post makes NC, and the NC parses back.
pub fn pocket_to_nc(data: &[u8]) -> Result<(), String> {
    let (cps, mch) = assets()?;
    let mut b = Bytes::new(data);
    let Ok(region) = Region::union_all(loops(&mut b, 2)?) else {
        return Ok(());
    };
    let d = (f64::from(b.u8() % 40) + 1.0) / 4.0;
    let p = PocketParams {
        tool_diameter: d,
        stepover: d * 0.4,
        stock_to_leave: 0.0,
        clearance_z: 10.0,
        top_z: 0.0,
        bottom_z: -f64::from(b.u8() % 8) - 1.0,
        stepdown: f64::from(b.u8() % 4) + 1.0,
        feed: 600.0,
        plunge_feed: 200.0,
        climb: b.flag(),
        strategy: if b.flag() {
            PocketStrategy::Zigzag
        } else {
            PocketStrategy::Waterline
        },
        retract_z: None,
        entry: Entry3D::Plunge,
        helix_radius: d / 4.0,
        optimal_load: 0.3,
        blend_turns: false,
        blend_radius: None,
        links: Links::PLANAR,
    };
    if too_big(&region, &[d], p.stepdown, 9.0) {
        return Ok(());
    }
    let Ok(tp) = pocket(&region, &p) else {
        return Ok(());
    };
    check_path("pocket", &tp, &region, d + 1.0, (p.bottom_z, p.clearance_z))?;
    let stream = match text::to_text(&tp) {
        Ok(t) => t,
        Err(e) if e.trim().is_empty() => return Err("cl text: empty error text".into()),
        Err(_) => return Ok(()),
    };
    match post(cps, mch, &stream) {
        Ok(out) => read_back(&out.program),
        Err(e) if e.to_string().trim().is_empty() => Err("post: empty error text".into()),
        Err(_) => Ok(()),
    }
}
