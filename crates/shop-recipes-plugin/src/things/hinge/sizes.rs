//! The hinge's sizes: what the form gives, what follows from it, and what is refused.
//! Provenance: our own geometry. The play is the fit H11/c11 for a pin that turns loosely
//! (`fit` in sources.json); the gap, the tab and the number of knuckles are our own choice, and the
//! page says so.

use super::bends::{self, Material};
use super::sweep;
use crate::length::{Length, Unit, number, parse};
use crate::text::{t, tf};
use crate::thing::Refusal;
use serde_json::Value;
use std::f64::consts::PI;

/// How the hinge is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    /// The eye is rolled and stays open by the gap.
    Rolled,
    /// The strip goes round the pin and comes back flat onto the leaf, and is welded there.
    Welded,
    /// The same, riveted.
    Riveted,
    /// Each leaf is cut from a block.
    Milled,
}

impl Way {
    pub const ALL: [Way; 4] = [Way::Rolled, Way::Welded, Way::Riveted, Way::Milled];

    pub fn id(self) -> &'static str {
        match self {
            Way::Rolled => "rolled",
            Way::Welded => "welded",
            Way::Riveted => "riveted",
            Way::Milled => "milled",
        }
    }

    pub fn folded(self) -> bool {
        matches!(self, Way::Welded | Way::Riveted)
    }
}

/// Everything the drawing and the page need, mm and degrees.
#[derive(Debug, Clone, PartialEq)]
pub struct Sizes {
    pub way: Way,
    pub material: &'static Material,
    /// The unit that the page prints: the one the thickness was typed in.
    pub unit: Unit,
    pub length: Length,
    pub width: Length,
    pub thickness: Length,
    pub pin: Length,
    pub play: Length,
    pub gap: Length,
    pub opening: f64,
    pub knuckles: u32,
    pub holes: u32,
    pub hole: Length,
    /// The strip that lies back on the leaf (welded and riveted), mm.
    pub tab: f64,
}

/// The smallest and the largest value of each length, mm. Our own limits: each one is the size of a
/// hinge in ci/design-cases.json that SolidCraft draws and measures (a test holds them to it), and
/// the largest hinge is a package test, which must end within manifest::DEADLINE_MS.
pub const LIMITS: [(&str, f64, f64); 7] = [
    ("length", 10.0, 300.0),
    ("width", 5.0, 150.0),
    ("thickness", 1.0, 5.0),
    ("pin", 1.0, 18.0),
    ("with_own_play", 0.02, 1.0),
    ("with_own_gap", 0.1, 3.0),
    ("with_holes_size", 1.0, 30.0),
];
pub const OPENING: (f64, f64) = (30.0, 270.0);
/// The number of knuckles costs the most time when the drawn hinge is measured.
pub const KNUCKLES: (u32, u32) = (3, 15);
pub const HOLES: u32 = 10;

/// The play of a pin of `pin` mm when none is typed, from the fit H11/c11: the upper limit of H11 plus
/// the play that c11 always leaves (its limit nearer to zero), rounded up to 0.01 mm. The fit itself
/// allows more: a pin at the small end of c11 has more play than this.
pub fn default_play(pin: f64) -> f64 {
    match pin {
        p if p <= 3.0 => 0.12,
        p if p <= 6.0 => 0.15,
        p if p <= 10.0 => 0.17,
        _ => 0.21,
    }
}

/// An odd number of knuckles, each about two and a half times as long as its eye's radius.
pub fn default_knuckles(length: f64, eye_o: f64) -> u32 {
    let half = ((length / (2.5 * eye_o) - 1.0) / 2.0).round();
    let max = f64::from((KNUCKLES.1 - 1) / 2);
    2 * (half.clamp(1.0, max) as u32) + 1
}

/// The length in `p[field]`; `None` when the field is empty or missing.
fn length(p: &Value, field: &'static str) -> Result<Option<Length>, Refusal> {
    let v = match p.get(field) {
        None | Some(Value::Null) => return Ok(None),
        Some(Value::String(s)) if s.trim().is_empty() => return Ok(None),
        Some(v) => v,
    };
    let refuse = |key: &str, args: &[(&str, &str)]| Refusal::new(field, tf(key, args));
    let typed = v.as_str().map_or_else(|| v.to_string(), String::from);
    let got = parse(v).ok_or_else(|| refuse("hinge.no.length", &[("typed", &typed)]))?;
    for (name, low, high) in LIMITS {
        if name == field && !(low - 1e-9..=high + 1e-9).contains(&got.mm) {
            let (low, high) = (got.unit.show_up(low), got.unit.show_down(high));
            return Err(refuse(
                "hinge.no.range",
                &[("typed", &typed), ("low", &low), ("high", &high)],
            ));
        }
    }
    Ok(Some(got))
}

fn needed(p: &Value, field: &'static str) -> Result<Length, Refusal> {
    length(p, field)?.ok_or_else(|| Refusal::new(field, t("hinge.no.empty")))
}

/// The whole number in `p[field]`, or `default` when the field is missing.
fn count(p: &Value, field: &'static str, default: u32, high: u32) -> Result<u32, Refusal> {
    let Some(v) = p.get(field).filter(|v| !v.is_null()) else {
        return Ok(default);
    };
    v.as_f64()
        .filter(|x| x.fract() == 0.0 && (0.0..=f64::from(high)).contains(x))
        .map(|x| x as u32)
        .ok_or_else(|| Refusal::new(field, tf("hinge.no.count", &[("high", &high.to_string())])))
}

impl Sizes {
    /// The sizes of the form's values, or the first thing that is wrong with them.
    pub fn read(p: &Value) -> Result<Sizes, Refusal> {
        let word = |field: &str, default: &'static str| {
            let v = p.get(field).and_then(Value::as_str);
            v.unwrap_or(default).to_string()
        };
        let way = word("how", Way::Rolled.id());
        let way = Way::ALL
            .into_iter()
            .find(|w| w.id() == way)
            .ok_or_else(|| Refusal::new("how", tf("hinge.no.choice", &[("typed", &way)])))?;
        let material = word("material", bends::MATERIALS[0].id);
        let material = bends::material(&material).ok_or_else(|| {
            Refusal::new("material", tf("hinge.no.choice", &[("typed", &material)]))
        })?;
        let (l, w) = (needed(p, "length")?, needed(p, "width")?);
        let (thickness, pin) = (needed(p, "thickness")?, needed(p, "pin")?);
        let unit = thickness.unit;
        let mm = |mm: f64| Length { mm, unit };
        let play = length(p, "with_own_play")?.unwrap_or(mm(default_play(pin.mm)));
        let gap = length(p, "with_own_gap")?.unwrap_or(mm(0.5));
        let hole = length(p, "with_holes_size")?.unwrap_or(mm(4.5));
        let opening = match p.get("opening").filter(|v| !v.is_null()) {
            None => 180.0,
            Some(v) => v
                .as_f64()
                .filter(|a| (OPENING.0..=OPENING.1).contains(a))
                .ok_or_else(|| Refusal::new("opening", t("hinge.no.opening")))?,
        };
        let eye_o = (pin.mm + play.mm) / 2.0 + thickness.mm;
        let knuckles = match count(p, "with_own_knuckles", 0, KNUCKLES.1)? {
            0 => default_knuckles(l.mm, eye_o),
            n if n % 2 == 1 && n >= KNUCKLES.0 => n,
            _ => return Err(Refusal::new("with_own_knuckles", t("hinge.no.odd"))),
        };
        let holes = count(p, "with_holes", 2, HOLES)?;
        let s = Sizes {
            way,
            material,
            unit,
            length: l,
            width: w,
            thickness,
            pin,
            play,
            gap,
            opening,
            knuckles,
            holes,
            hole,
            tab: (3.0 * thickness.mm).max(6.0),
        };
        s.check()?;
        Ok(s)
    }

    /// The same hinge made another way, when it can be.
    pub fn made(&self, way: Way) -> Result<Sizes, Refusal> {
        let s = Sizes {
            way,
            ..self.clone()
        };
        s.check()?;
        Ok(s)
    }

    fn check(&self) -> Result<(), Refusal> {
        let show = |mm: f64| self.unit.show(mm);
        if self.way != Way::Milled {
            let least = self.material.least_radius(self.t()).ok_or_else(|| {
                let words = [("material", &*t(self.material.text)), ("t", &show(self.t()))];
                Refusal::new("material", tf("hinge.no.bend", &words))
            })?;
            if self.r() < least - 1e-9 {
                // Rounded up, so that the pin it names is accepted.
                let step = match self.unit {
                    Unit::Mm => 0.1,
                    Unit::Inch => 0.01 * crate::length::MM_PER_INCH,
                };
                let mut pin = ((2.0 * least - self.play.mm) / step).ceil() * step;
                if self.way.folded() {
                    // The strip on the leaf needs its room too (`hinge.no.tab`).
                    pin = pin.max(self.t() + self.gap.mm);
                }
                let words = [
                    ("r", &*show(self.r())),
                    ("least", &show(least)),
                    ("material", &t(self.material.text)),
                    ("t", &show(self.t())),
                    ("pin", &self.unit.show_up(pin)),
                ];
                return Err(Refusal::new("pin", tf("hinge.no.tight", &words)));
            }
        }
        if self.way == Way::Rolled && self.r() <= self.gap.mm {
            let words = [("r", &*show(self.r()))];
            return Err(Refusal::new("with_own_gap", tf("hinge.no.gap", &words)));
        }
        if self.way.folded() && 2.0 * self.r() - self.t() < self.gap.mm {
            let words = [("pin", &*self.unit.show_up(self.t() + self.gap.mm))];
            return Err(Refusal::new("pin", tf("hinge.no.tab", &words)));
        }
        let finger = self.pitch() - self.gap.mm;
        if finger < self.t().max(2.0 * self.gap.mm) {
            let n = self.knuckles.to_string();
            let words = [("n", &*n), ("finger", &show(finger.max(0.0)))];
            return Err(Refusal::new("with_own_knuckles", tf("hinge.no.finger", &words)));
        }
        let free = self.width.mm - self.leaf_start();
        let web = if self.holes == 0 {
            self.t()
        } else {
            2.0 * self.hole.mm
        };
        if free < web {
            let words = [("least", &*self.unit.show_up(self.leaf_start() + web))];
            return Err(Refusal::new("width", tf("hinge.no.narrow", &words)));
        }
        if self.holes > 0 && self.length.mm / f64::from(self.holes) < 2.0 * self.hole.mm {
            return Err(Refusal::new("with_holes", t("hinge.no.holes")));
        }
        let free_to = sweep::opens_to(self);
        if free_to < OPENING.0 {
            return Err(Refusal::new("pin", t("hinge.no.open")));
        }
        if free_to < self.opening {
            let words = [("max", &*number(free_to.floor(), 0))];
            return Err(Refusal::new("opening", tf("hinge.no.turn", &words)));
        }
        Ok(())
    }

    pub fn t(&self) -> f64 {
        self.thickness.mm
    }
    /// The eye's inner radius: half the pin and its play.
    pub fn r(&self) -> f64 {
        (self.pin.mm + self.play.mm) / 2.0
    }
    /// The eye's outer radius.
    pub fn eye_o(&self) -> f64 {
        self.r() + self.t()
    }
    /// The radius of the strip's centre line in the eye.
    pub fn mid(&self) -> f64 {
        self.r() + self.t() / 2.0
    }
    pub fn pitch(&self) -> f64 {
        self.length.mm / f64::from(self.knuckles)
    }
    /// From the pin's axis to the bottom of the cut-outs: the other leaf's eye passes with the gap.
    pub fn notch(&self) -> f64 {
        let far = self.eye_o() + self.gap.mm;
        (far * far - self.r() * self.r()).sqrt()
    }
    /// The angle by which the welded or riveted eye goes past half a turn and bends back, rad.
    pub fn back(&self) -> f64 {
        (self.t() / (2.0 * self.mid())).acos()
    }
    /// From the axis to where the strip lies on the leaf (welded and riveted).
    pub fn neck(&self) -> f64 {
        2.0 * self.mid() * self.back().sin()
    }
    /// The turn of the eye, rad.
    pub fn eye_turn(&self) -> f64 {
        match self.way {
            Way::Rolled => 1.5 * PI + ((self.r() - self.gap.mm) / self.eye_o()).asin(),
            Way::Welded | Way::Riveted => PI + self.back(),
            Way::Milled => 2.0 * PI - (self.r() / self.eye_o()).acos(),
        }
    }
    /// Where the plain part of the leaf begins, from the axis.
    pub fn leaf_start(&self) -> f64 {
        if self.way.folded() {
            self.notch().max(self.neck() + self.tab)
        } else {
            self.notch()
        }
    }
    /// From the axis to the row of screw holes: the middle of the plain part.
    pub fn hole_at(&self) -> f64 {
        (self.leaf_start() + self.width.mm) / 2.0
    }
    /// The length of the strip in all the bends of one finger, on its centre line.
    pub fn bent(&self) -> f64 {
        let turn = self.eye_turn() + if self.way.folded() { self.back() } else { 0.0 };
        turn * self.mid()
    }
    /// The flat length of a finger, from the bottom of the cut-outs to its end.
    pub fn finger(&self) -> f64 {
        let tab = if self.way.folded() { self.tab } else { 0.0 };
        self.notch() + self.bent() + tab
    }
    /// The same by the bend allowance rule of the Navy manual (`navy` in sources.json), which takes
    /// the strip's middle a little nearer to the inside.
    pub fn finger_by_rule(&self) -> f64 {
        let degrees = self.bent() / self.mid() * 180.0 / PI;
        self.finger() - self.bent() + (0.0173 * self.r() + 0.0078 * self.t()) * degrees
    }
    /// The added widths of the fingers of leaf A and of leaf B. Leaf B has one finger less.
    pub fn finger_widths(&self) -> (f64, f64) {
        let (n, cut) = (f64::from(self.knuckles), self.pitch() + self.gap.mm);
        (
            self.length.mm - (n - 1.0) / 2.0 * cut,
            self.length.mm - (n + 1.0) / 2.0 * cut + self.gap.mm,
        )
    }
    /// The area of a finger's section, mm².
    fn finger_area(&self) -> f64 {
        let (r, o, t) = (self.r(), self.eye_o(), self.t());
        if self.way == Way::Milled {
            let shared = (o * o * (r / o).acos() - r * (o * o - r * r).sqrt()) / 2.0;
            return t * self.notch() + PI * (o * o - r * r) - shared;
        }
        t * self.finger()
    }
    /// The volumes of leaf A, leaf B and the pin, mm³.
    pub fn volumes(&self) -> (f64, f64, f64) {
        let (a, b) = self.finger_widths();
        let holes = f64::from(self.holes) * PI / 4.0 * self.hole.mm.powi(2) * self.t();
        let leaf = self.t() * (self.width.mm - self.notch()) * self.length.mm - holes;
        let area = self.finger_area();
        let pin = PI / 4.0 * self.pin.mm.powi(2) * self.length.mm;
        (leaf + area * a, leaf + area * b, pin)
    }
    /// The strip that gives both leaves, the fingers of one in the cut-outs of the other.
    pub fn strip(&self) -> f64 {
        2.0 * (self.width.mm - self.notch()) + self.finger() + self.gap.mm
    }
    /// The block of one milled leaf: across, high (its length is the hinge's).
    pub fn block(&self) -> (f64, f64) {
        (self.width.mm + self.eye_o(), 2.0 * self.eye_o())
    }
    /// The volume of the stock for both leaves, mm³.
    pub fn stock(&self) -> f64 {
        if self.way == Way::Milled {
            let (across, high) = self.block();
            return 2.0 * across * high * self.length.mm;
        }
        self.strip() * self.t() * self.length.mm
    }
    /// The part of the stock that becomes chips and scrap, 0 to 1.
    pub fn waste(&self) -> f64 {
        let (a, b, _) = self.volumes();
        1.0 - (a + b) / self.stock()
    }
}
