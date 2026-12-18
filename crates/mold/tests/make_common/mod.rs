//! The stored mold cases of `mold make` (CamCraftLabs#234), shared by the make tests. The same
//! cases are in tools/mold-make/make.sh, which makes their SolidCraft output.
#![allow(dead_code)]

use machinability::brep::Brep;
use machinability::reader;
use mold::make::{Made, MakeSettings, make};
use mold::settings::Settings;

/// name, test part, machine (or the gravity casting process, CamCraftLabs#235), material, add
/// the offered draft.
pub const CASES: [(&str, &str, &str, &str, bool); 5] = [
    ("clean-morgan", "clean", "morgan-g100t", "pp", false),
    ("draft-tormach", "draft", "tormach", "abs", true),
    ("boss-pim", "boss", "pim-150a", "ps", false),
    (
        "thick-permanent",
        "thick",
        "gravity-permanent",
        "aluminium-a356",
        false,
    ),
    ("thick-zamak", "thick", "zamak-gravity", "zamak-3", false),
];

pub fn data(name: &str) -> String {
    format!("{}/../../data/mold/{name}", env!("CARGO_MANIFEST_DIR"))
}

pub fn part(name: &str) -> Brep {
    reader::load(&data(&format!("parts/{name}.brep.json"))).expect("test part")
}

/// The epoxy tools (CamCraftLabs#236): name, test part, machine, plastic, epoxy.
pub const EPOXY_CASES: [(&str, &str, &str, &str, &str); 1] =
    [("epoxy-clean", "clean", "morgan-g100t", "pp", "sika-ec415")];

/// The silicone molds (CamCraftLabs#236): name, test part, process, material, silicone.
pub const SILICONE_CASES: [(&str, &str, &str, &str, &str); 1] = [(
    "resin-boss",
    "boss",
    "resin-silicone",
    "smooth-cast-300",
    "mold-star",
)];

pub fn settings(part: &str, machine: &str, material: &str, add_draft: bool) -> MakeSettings {
    let casting = mold::cast::MAKE.contains(&machine);
    MakeSettings {
        cavities: 1,
        check: Settings {
            material: material.into(),
            process: if casting { machine } else { "injection" }.into(),
            ..Settings::default()
        },
        process: if casting { machine } else { "injection" }.into(),
        mold_material: None,
        machine: if casting { "" } else { machine }.into(),
        crucible: None,
        crucible_cm3: None,
        add_draft,
        shrink_pct: None,
        part_body: part.into(),
        gate_at: None,
        cosmetic_faces: Vec::new(),
        gate: Default::default(),
    }
}

/// The mold of a test part, made as make.sh makes it (from the reader output of the part).
pub fn made(part_name: &str, machine: &str, material: &str, add_draft: bool) -> Made {
    let file = format!("{part_name}.brep.json");
    make(
        &file,
        &part(part_name),
        &settings(part_name, machine, material, add_draft),
    )
    .unwrap_or_else(|e| panic!("{part_name} on {machine}: {e}"))
}

/// The settings of an epoxy tool.
pub fn epoxy_settings(part: &str, machine: &str, plastic: &str, epoxy: &str) -> MakeSettings {
    MakeSettings {
        process: "epoxy-tooling".into(),
        mold_material: Some(epoxy.into()),
        ..settings(part, machine, plastic, false)
    }
}

/// The epoxy tool of a test part, made as make.sh makes it.
pub fn made_epoxy(part_name: &str, machine: &str, plastic: &str, epoxy: &str) -> Made {
    make(
        &format!("{part_name}.brep.json"),
        &part(part_name),
        &epoxy_settings(part_name, machine, plastic, epoxy),
    )
    .unwrap_or_else(|e| panic!("{part_name} in {epoxy}: {e}"))
}

/// The settings of a silicone mold.
pub fn silicone_settings(part: &str, process: &str, material: &str, sil: &str) -> MakeSettings {
    MakeSettings {
        process: process.into(),
        mold_material: Some(sil.into()),
        ..settings(part, "", material, false)
    }
}

/// The silicone mold of a test part, made as make.sh makes it.
pub fn made_silicone(
    part_name: &str,
    process: &str,
    material: &str,
    sil: &str,
) -> mold::silicone::SiliconeMade {
    mold::silicone::make(
        &format!("{part_name}.brep.json"),
        &part(part_name),
        &silicone_settings(part_name, process, material, sil),
    )
    .unwrap_or_else(|e| panic!("{part_name} in {sil}: {e}"))
}

/// What the void test reads of a plan (injection, epoxy or silicone): its cuts and its block.
pub struct Mold<'a> {
    pub cuts: &'a [mold::make::Cut],
    pub lo: [f64; 3],
    pub hi: [f64; 3],
    pub parting: f64,
}

impl<'a> From<&'a mold::make::Plan> for Mold<'a> {
    fn from(p: &'a mold::make::Plan) -> Self {
        Mold {
            cuts: &p.cuts,
            lo: p.block_min,
            hi: p.block_max,
            parting: p.parting,
        }
    }
}

impl<'a> From<&'a mold::silicone::SiliconePlan> for Mold<'a> {
    fn from(p: &'a mold::silicone::SiliconePlan) -> Self {
        Mold {
            cuts: &p.cuts,
            lo: p.block_min,
            hi: p.block_max,
            parting: p.parting,
        }
    }
}

/// Each solid of a STEP file by name, with the lowest and highest Z of its vertices. Only the
/// points of VERTEX_POINT entities count: a LINE or a placement may name a point off the solid.
pub fn step_bodies(step: &str) -> Vec<(String, f64, f64)> {
    use std::collections::HashMap;
    let mut ents: HashMap<usize, &str> = HashMap::new();
    for chunk in step.split(';') {
        let c = chunk.trim();
        let Some(rest) = c.strip_prefix('#') else {
            continue;
        };
        if let Some((id, body)) = rest.split_once('=')
            && let Ok(id) = id.trim().parse()
        {
            ents.insert(id, body.trim());
        }
    }
    let refs = |s: &str| -> Vec<usize> {
        s.split('#')
            .skip(1)
            .filter_map(|r| {
                let n: String = r.chars().take_while(char::is_ascii_digit).collect();
                n.parse().ok()
            })
            .collect()
    };
    let z_of = |id: usize| -> Option<f64> {
        let p = ents.get(&id)?;
        let inner = p.rsplit_once('(')?.1.split(')').next()?;
        inner.split(',').nth(2)?.trim().parse().ok()
    };
    let mut out = Vec::new();
    for (id, body) in &ents {
        let Some(name) = body
            .strip_prefix("MANIFOLD_SOLID_BREP('")
            .and_then(|r| r.split('\'').next())
        else {
            continue;
        };
        let (mut seen, mut stack) = (std::collections::HashSet::new(), vec![*id]);
        let (mut lo, mut hi) = (f64::MAX, f64::MIN);
        while let Some(e) = stack.pop() {
            if !seen.insert(e) {
                continue;
            }
            let Some(t) = ents.get(&e) else { continue };
            if t.starts_with("VERTEX_POINT") {
                for p in refs(t) {
                    if let Some(z) = z_of(p) {
                        (lo, hi) = (lo.min(z), hi.max(z));
                    }
                }
            } else if !t.starts_with("CARTESIAN_POINT") {
                stack.extend(refs(t));
            }
        }
        out.push((name.to_string(), lo, hi));
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// The mold script and the part script of a made mold, as make.sh writes them.
pub fn scripts(m: &Made, add_draft: bool) -> (serde_json::Value, serde_json::Value) {
    let draft = if add_draft {
        m.check.draft_script.as_ref()
    } else {
        None
    };
    (
        mold::make_script::script(&m.plan, draft),
        mold::make_script::part_script(&m.plan, draft),
    )
}
