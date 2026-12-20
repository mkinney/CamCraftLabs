//! Is a tapped thread long enough to hold in its material (MACH-THREAD-ENGAGE, CamCraftLabs#635):
//! the length of engagement that a steel screw needs, as a multiple of its major diameter, by
//! the material's engagement class.
//! Provenance: the classes and lengths from Walsh, Handbook of Machining and Metalworking
//! Calculations, p. 9.1, and Machinery's Handbook 27th ed., p. 1924 (sources of the rule in
//! rules.json, the pages read in the library pass of CamCraftLabs#647); the class of each
//! material in materials.json is our own reading of those pages.

use crate::material::Material;
use crate::rules::{Hit, HitSpec, Rules, hit};
use crate::settings::ThreadSpec;
use crate::text::{f1, tr};
use crate::threads::{Place, Thread};
use findings::Severity;
use serde::{Deserialize, Serialize};

/// The extra length in a light alloy, 1/16 in, in mm.
const LIGHT_EXTRA_MM: f64 = 1.6;

/// The engagement class of a material: how much thread a steel screw needs in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Engage {
    /// Hardened steel or a strong bronze: 1 x the diameter.
    Hard,
    /// Steel, stainless steel, cast iron and the heat-resistant alloys: 1.5 x the diameter.
    Steel,
    /// Aluminium, magnesium and the soft copper alloys: 1.5 x the diameter + 1.6 mm.
    Light,
}

impl Engage {
    /// The length of engagement for a thread of this major diameter, in mm.
    pub fn needed(self, dia_mm: f64) -> f64 {
        match self {
            Engage::Hard => dia_mm,
            Engage::Steel => 1.5 * dia_mm,
            Engage::Light => 1.5 * dia_mm + LIGHT_EXTRA_MM,
        }
    }

    /// The text of the limit of the finding: how the length is found.
    fn limit(self) -> &'static str {
        match self {
            Engage::Hard => "engage.limit.hard",
            Engage::Steel => "engage.limit.steel",
            Engage::Light => "engage.limit.light",
        }
    }
}

/// The thread length that is compared with the needed length, mm.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Length {
    /// A thread depth the user gives (a thread named in the settings).
    Given(f64),
    /// The longest thread a hole allows, when nobody gives a depth (a confirmed tap drill
    /// match, a hole feature's thread): a through hole's depth, or in a blind hole the deepest
    /// full thread with a bottoming tap.
    Allowed(f64),
}

impl Length {
    fn mm(self) -> f64 {
        match self {
            Length::Given(x) | Length::Allowed(x) => x,
        }
    }

    /// The texts of the finding and of its measure.
    fn texts(self) -> (&'static str, &'static str) {
        match self {
            Length::Given(_) => ("engage.given.what", "engage.given.measure"),
            Length::Allowed(_) => ("engage.allowed.what", "engage.allowed.measure"),
        }
    }
}

/// The MACH-THREAD-ENGAGE finding of one thread, if `have` is shorter than its material needs.
/// A pipe thread (sealed by its taper) and a material with no class (plastic, wood, composite)
/// give none.
pub fn check(
    rules: &Rules,
    t: &Thread,
    spec: &ThreadSpec,
    have: Length,
    m: &Material,
    place: &Place,
) -> Option<Hit> {
    let class = m.thread_engage?;
    if t.pipe {
        return None;
    }
    let needed = class.needed(t.dia_mm);
    if have.mm() + 1e-9 >= needed {
        return None;
    }
    let (what, measure) = have.texts();
    let length = f1(have.mm());
    Some(hit(
        rules,
        HitSpec {
            rule: "MACH-THREAD-ENGAGE",
            severity: Some(Severity::Costly),
            what: tr!(
                what,
                thread = spec.spec,
                material = m.name,
                needed = f1(needed),
                length = length
            ),
            detail: place.text(spec),
            measure: Some((
                tr!(measure, length = length),
                tr!(class.limit(), needed = f1(needed)),
            )),
            extra: tr!("engage.why"),
            faces: place.faces.to_vec(),
            at: place.at,
        },
    ))
}
