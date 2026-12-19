//! The outside corners of a sheet-metal blank with no radius, or one too small (a note of
//! MACH-SHEET-HOLE, CamCraftLabs#641): one finding for all corners of the part.
//! Provenance: our own geometry; the limit is that of the metal stampings chapter named in
//! data/machinability/rules.json, as CamCraftLabs#641 states it.

use crate::brep::Brep;
use crate::geom::{V, cross, dot, len, sub, unit};
use crate::rules::{Hit, HitSpec, Rules, SHEET_CORNER, hit_with, p3};
use crate::sheet::{cylinder, sweep};
use crate::sheet_flat::{Border, Leg, Seg};
use crate::sheet_holes::SLACK;
use findings::Severity;
use std::collections::{BTreeMap, BTreeSet};

/// The smallest corner radius, in sheet thicknesses.
const CORNER: f64 = 0.5;
/// The smallest corner radius in any sheet, in mm.
const CORNER_MIN: f64 = 0.8;
/// Two edges that turn less than this (in degrees) make no corner.
const TURN: f64 = 30.0;
const LASER: &str = "A sharp corner of the punch and die wears and chips first. A laser or a waterjet cuts a sharp corner without this cost.";

fn limit(t: f64) -> f64 {
    (CORNER * t).max(CORNER_MIN)
}

/// The corners found so far.
#[derive(Default)]
pub struct Corners {
    /// The two faces of a corner (the same one twice: its round) -> its radius and place.
    found: BTreeMap<[usize; 2], (f64, V)>,
}

impl Corners {
    /// Adds the corners of one leg.
    pub fn add(&mut self, brep: &Brep, leg: &Leg) {
        let turn = TURN.to_radians();
        let cut: Vec<(&Seg, &crate::brep::Face)> = leg
            .segs
            .iter()
            .filter(|s| s.outer)
            .filter_map(|s| match s.border {
                Border::Cut(f) => Some((s, brep.faces.get(f)?)),
                _ => None,
            })
            .collect();
        for (s, f) in &cut {
            if let Some((_, a, r, hollow)) = cylinder(f) {
                if !hollow && r < limit(leg.thickness) - SLACK && sweep(brep, f, a, r) > turn {
                    self.put([f.id, f.id], r, leg.middle(s.a));
                }
                continue;
            }
            let d = unit(sub(s.b, s.a));
            for (t, g) in cut.iter().filter(|(_, g)| g.kind == "plane") {
                let e = unit(sub(t.b, t.a));
                let left = dot(cross(d, e), leg.n).atan2(dot(d, e));
                if len(sub(t.a, s.b)) < 1e-4 && left > turn {
                    self.put([f.id, g.id], 0.0, leg.middle(s.b));
                }
            }
        }
    }

    fn put(&mut self, faces: [usize; 2], radius: f64, at: V) {
        self.found.entry(faces).or_insert((radius, at));
    }

    /// The note for the corners of a part of `t` mm sheet.
    pub fn hit(&self, rules: &Rules, t: f64) -> Option<Hit> {
        let least = |a: &&(f64, V), b: &&(f64, V)| a.0.total_cmp(&b.0);
        let &(radius, at) = self.found.values().min_by(least)?;
        let n = self.found.len();
        let faces: BTreeSet<usize> = self.found.keys().flatten().copied().collect();
        let (with, measured) = if radius > 0.0 {
            (
                format!("a radius down to {radius:.2} mm"),
                format!("R{radius:.2} mm"),
            )
        } else {
            ("no radius".to_string(), "sharp".to_string())
        };
        let s = if n == 1 { "" } else { "s" };
        let needs = format!(
            "R{:.2} mm or more (0.5 x t, at least {CORNER_MIN} mm)",
            limit(t)
        );
        Some(hit_with(
            rules,
            HitSpec {
                rule: "MACH-SHEET-HOLE",
                severity: Some(Severity::Note),
                what: format!("{n} corner{s} of the blank with {with}"),
                detail: format!("in {t:.2} mm sheet, one near {}", p3(at)),
                measure: Some((measured, needs)),
                extra: LASER.into(),
                faces: faces.into_iter().collect(),
                at,
            },
            &[SHEET_CORNER],
        ))
    }
}
