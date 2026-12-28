//! The vise jaws the Machinability plugin draws round a part (CamCraftLabs#1085): the sizes of our
//! 4 in vise jaws, the four jaw types, why they may be refused, and the check that they do not cut
//! into the part. The plugin draws the jaws itself; this module has no SolidCraft call in it (where
//! each pair sits is in `jaws_fit` and `jaws_soft`, the frame and the solid model in `jaws_geo`,
//! the command script in `jaws_script`).
//! Provenance: the sizes and the shapes are those of our own 4 in jaws in
//! mkinney/cam-tools-and-fixtures (fixtures/models, data/machinability/jaws-4in.json).

use crate::brep::Brep;
use crate::jaws_fit::{pair_jaws, v_jaws};
use crate::jaws_geo::{Frame, Solid};
use crate::jaws_soft::soft_jaws;
use crate::plan::Setup;
use crate::settings::Settings;
use serde::{Deserialize, Serialize};

/// The sizes of our 4 in jaws (CamCraftLabs#1085), in mm.
const JAWS_FILE: &str = include_str!("../../../data/machinability/jaws-4in.json");

/// The prefix of every body the plugin draws as a fixture (the jaws now, any other hold later):
/// the rating, the moldability and the make-parametric entries leave these bodies out. It is the
/// same in every language (tests/jaws_names.rs), so a design is read the same in all of them. It is
/// the English table's: the plugins' `design.changed` listener reads it on its fixed fuel, and the
/// first text of another language unpacks that whole table (CamCraftLabs#1504).
pub fn prefix() -> &'static str {
    crate::text::CATALOGS.text("en", "jaws.prefix")
}
/// The name of the fixed jaw, which the part is drawn against.
pub fn fixed_jaw() -> &'static str {
    crate::text::t("jaws.fixed")
}
/// The name of the movable jaw, which closes on the part.
pub fn movable_jaw() -> &'static str {
    crate::text::t("jaws.movable")
}
/// The name of the V jaw, the movable jaw of the V jaws.
pub fn v_jaw() -> &'static str {
    crate::text::t("jaws.v")
}

/// The bodies of a design that are the part: all but the fixtures.
pub fn parts(bodies: &[String]) -> Vec<String> {
    let part = |b: &&String| !b.starts_with(prefix());
    bodies.iter().filter(part).cloned().collect()
}

/// Whether the plugin drew the body of this name: one of the three jaws, or one of them with the
/// number that SolidCraft adds to a name that is taken. A body that the user named
/// `Fixture: base plate` is not ours to take away.
pub fn is_drawn(body: &str) -> bool {
    [fixed_jaw(), movable_jaw(), v_jaw()].iter().any(|jaw| {
        body.strip_prefix(jaw).is_some_and(|rest| {
            rest.chars()
                .all(|c| c.is_ascii_digit() || " ()_-.".contains(c))
        })
    })
}

/// The sizes of our 4 in vise jaws (data/machinability/jaws-4in.json), in mm.
#[derive(Debug, Clone, Deserialize)]
pub struct Sizes {
    pub jaw_w: f64,
    pub jaw_h: f64,
    pub jaw_t: f64,
    pub step_h: f64,
    pub step_d: f64,
    pub relief_r: f64,
    pub v_angle_deg: f64,
    pub vh_d: f64,
    pub vv_d: f64,
    pub v_relief_r: f64,
    pub vh_z: f64,
    pub color: String,
    pub opacity: f64,
}

impl Sizes {
    /// The sizes of data/machinability/jaws-4in.json.
    pub fn load() -> Result<Sizes, String> {
        serde_json::from_str(JAWS_FILE)
            .map_err(|e| crate::text::tf("jaws.sizes_broken", &[("error", &e.to_string())]))
    }
}

/// The four kinds of jaw the plugin draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum JawType {
    /// A pair of plain jaws on the vise faces.
    Plain,
    /// Step jaws: the part sits on a seat and the upper faces clamp it.
    Step,
    /// V jaws: round stock is centred in a V groove.
    V,
    /// Soft jaws: two blocks cut to the part's own outline, for a part with no pair of parallel
    /// faces left to close on (CamCraftLabs#1294).
    Soft,
}

impl JawType {
    /// The kind of jaw a way to hold suggests; `None` for the ways that are not jaws.
    pub fn of_way(id: &str) -> Option<JawType> {
        match id {
            "vise" => Some(JawType::Plain),
            "step_jaws" => Some(JawType::Step),
            "v_jaw" => Some(JawType::V),
            "soft_jaws" => Some(JawType::Soft),
            _ => None,
        }
    }
}

/// Why the jaws could not be placed. All sizes are in mm.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Refusal {
    /// Plain or step jaws need a pair of vise faces; this setup has none.
    NoPair,
    /// The closest pair of faces needs a vise that opens `gap`; the one of the settings opens
    /// `vise`.
    Wide { gap: f64, vise: f64 },
    /// V jaws need round stock that this setup and the later ones leave; there is none.
    NoRound,
    /// The soft jaws need two opposite sides of the outline that this setup and the later ones
    /// leave, of at least the grip's area; there are none, or the closest pair gave way (as in
    /// holdgeo::facts, no soft jaws are offered on a boss).
    NoOutline,
    /// The two soft jaws would not press on the part opposite each other over at least the `min` of
    /// the settings, and neither presses half way between two places of the other: the part could
    /// turn between them (CamCraftLabs#1440).
    Apart { min: f64 },
    /// One soft jaw presses between the two places where the other one presses, and the part is not a
    /// solid body between the three (a sheet, a thin rim, spokes): the jaws could bend it
    /// (CamCraftLabs#1440).
    Bends,
    /// Step jaws hold a part no narrower than twice the step's depth: the lower faces would meet.
    NarrowStep { gap: f64 },
    /// The jaws would touch only `grip` of the part's height, less than the `min` of the settings.
    LowGrip { grip: f64, min: f64 },
    /// The V jaws take round stock from `min` to `max` across; this is `size`.
    RoundSize { size: f64, min: f64, max: f64 },
}

/// The jaws drawn round one part: the two bodies in the local frame, the setup they close on, and
/// what they touch.
#[derive(Debug, Clone)]
pub struct Jaws {
    pub kind: JawType,
    pub(crate) frame: Frame,
    /// The fixed jaw, which the part is drawn against.
    pub(crate) fixed: Solid,
    /// The movable jaw, which closes on the part.
    pub(crate) movable: Solid,
    /// The side of the setup the jaws close on (`top`, `right` ...).
    pub side: String,
    /// The faces of this setup the jaws cover: the held faces of a vise pair, the round faces of
    /// the stock for the V jaws.
    pub faces: Vec<usize>,
    /// How much of these faces the jaws touch: along the tool (mm) and along the jaws (mm). For soft
    /// jaws, gaps between the places that they touch do not count in the length; where one jaw
    /// touches one tip half way between two of the other, it is the length of the one that touches
    /// less.
    pub grip_height: f64,
    pub grip_length: f64,
}

impl Jaws {
    /// The direction along the jaws.
    pub(crate) fn along(&self) -> crate::geom::V {
        self.frame.x
    }

    /// The same jaws round a part that is placed in a design: `axes` are the axes of the part's own
    /// coordinates there and `origin` is their origin (CamCraftLabs#1446).
    pub fn moved(&self, axes: [crate::geom::V; 3], origin: crate::geom::V) -> Jaws {
        let turn = |d: crate::geom::V| -> crate::geom::V {
            [0, 1, 2].map(|k| (0..3).map(|i| axes[i][k] * d[i]).sum())
        };
        let f = &self.frame;
        Jaws {
            frame: Frame {
                origin: crate::geom::add(turn(f.origin), origin),
                x: turn(f.x),
                y: turn(f.y),
                z: turn(f.z),
            },
            ..self.clone()
        }
    }

    /// The middle of the lower edge of the fixed jaw's face, which touches the part.
    pub fn middle(&self) -> crate::geom::V {
        self.frame.origin
    }
}

/// The jaws of the kind `kind` round the part, closing on `setup`, which the setups `later` come
/// after: jaws do not close on a face that a later setup still cuts, as in the ways to hold. It
/// refuses with a reason when they cannot hold the part; [`overlap`] says whether they cut into it.
pub fn place(
    brep: &Brep,
    (setup, later): (&Setup, &[Setup]),
    kind: JawType,
    s: &Settings,
    sizes: &Sizes,
) -> Result<Jaws, Refusal> {
    let later: Vec<usize> = later.iter().flat_map(|p| p.faces.clone()).collect();
    match kind {
        JawType::Plain | JawType::Step => pair_jaws(brep, (setup, &later), kind, s, sizes),
        JawType::V => v_jaws(brep, (setup, &later), s, sizes),
        JawType::Soft => soft_jaws(brep, (setup, &later), s, sizes),
    }
}

/// How the jaws would cut into the part: about how deep, and how many faces of the part they cut.
/// `None` when the jaws clear the part. Every triangle of the part is cut to the material of each
/// jaw, so a flange that passes through a jaw with all its corners outside is found.
pub fn overlap(brep: &Brep, jaws: &Jaws) -> Option<(f64, usize)> {
    let mut depth = 0.0f64;
    let mut count = 0usize;
    for f in &brep.faces {
        let local: Vec<_> = f.vertices.iter().map(|v| jaws.frame.to_local(*v)).collect();
        let mut cut = false;
        for t in &f.triangles {
            let [Some(a), Some(b), Some(c)] = t.map(|i| local.get(i)) else {
                continue;
            };
            for solid in [&jaws.fixed, &jaws.movable] {
                if let Some(deep) = solid.cut_by([*a, *b, *c]) {
                    cut = true;
                    depth = depth.max(deep);
                }
            }
        }
        count += usize::from(cut);
    }
    (count > 0).then_some((depth, count))
}
