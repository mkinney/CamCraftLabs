//! The hinge's page: which texts of `en.json` stand on it for these sizes, and in which order.
//! Provenance: our own words; ways of working and numbers from the sources in `sources.json`,
//! named on the page.

use super::pictures;
use super::sizes::{Sizes, Way};
use crate::length::number;
use crate::text::{t, tf};
use crate::thing::{Recipe, Step, Table};

/// The words that stand in the texts in place of `{name}`.
fn values(s: &Sizes) -> Vec<(&'static str, String)> {
    let show = |mm: f64| s.unit.show(mm);
    let (across, high) = s.block();
    let body = s.width.mm - s.notch();
    let rule = s.finger_by_rule();
    vec![
        ("length", show(s.length.mm)),
        ("width", show(s.width.mm)),
        ("t", show(s.t())),
        ("pin", show(s.pin.mm)),
        ("play", show(s.play.mm)),
        ("gap", show(s.gap.mm)),
        ("rod", show(2.0 * s.r())),
        ("half_rod", show(s.r())),
        ("spacer", show(s.r() + s.eye_o())),
        ("eye", show(2.0 * s.eye_o())),
        ("knuckles", s.knuckles.to_string()),
        ("fingers_a", s.knuckles.div_ceil(2).to_string()),
        ("fingers_b", (s.knuckles / 2).to_string()),
        ("finger_wide", show(s.pitch() - s.gap.mm)),
        ("end_wide", show(s.pitch() - s.gap.mm / 2.0)),
        ("cut_wide", show(s.pitch() + s.gap.mm)),
        ("cut_end", show(s.pitch() + s.gap.mm / 2.0)),
        ("body", show(body)),
        ("half_eye", show(s.eye_o())),
        (
            "room",
            show((2.0 * s.r() - s.t() - s.gap.mm).max(0.0)),
        ),
        ("finger", show(s.finger())),
        ("finger_rule", show(rule)),
        ("less", show(s.finger() - rule)),
        ("blank", show(body + s.finger())),
        ("strip", show(s.strip())),
        ("tab", show(s.tab)),
        ("holes", s.holes.to_string()),
        ("hole", show(s.hole.mm)),
        ("hole_edge", show(s.width.mm - s.hole_at())),
        ("hole_end", show(s.length.mm / f64::from(s.holes.max(1)) / 2.0)),
        ("hole_step", show(s.length.mm / f64::from(s.holes.max(1)))),
        ("closed", show(2.0 * s.r())),
        ("opening", number(s.opening, 0)),
        ("material", t(s.material.text)),
        ("across", show(across)),
        ("high", show(high)),
        ("trial", show(s.t() * 2.0)),
    ]
}

/// The page's texts with their values.
struct Words(Vec<(&'static str, String)>);

impl Words {
    fn say(&self, key: &str) -> String {
        let args: Vec<(&str, &str)> = self.0.iter().map(|(k, v)| (*k, v.as_str())).collect();
        tf(&format!("hinge.{key}"), &args)
    }
    fn list(&self, keys: &[&str]) -> Vec<String> {
        keys.iter().map(|k| self.say(k)).collect()
    }
    fn rows(&self, keys: &[&str]) -> Vec<(String, String)> {
        keys.iter()
            .map(|k| (self.say(&format!("{k}.name")), self.say(k)))
            .collect()
    }
    fn steps(&self, keys: &[&str]) -> Vec<Step> {
        keys.iter()
            .map(|k| Step {
                title: self.say(&format!("step.{k}.title")),
                text: self.say(&format!("step.{k}")),
            })
            .collect()
    }
}

/// The ways side by side for the same sizes. Welded and riveted use the same strip.
fn ways(s: &Sizes) -> Table {
    let rows = Way::ALL.into_iter().map(|way| {
        let name = t(&format!("hinge.way.{}", way.id()));
        let good = t(&format!("hinge.way.{}.good", way.id()));
        let bad = t(&format!("hinge.way.{}.bad", way.id()));
        let (stock, waste) = match s.made(way) {
            Err(e) => (tf("hinge.way.not", &[("why", &e.reason)]), "-".into()),
            Ok(m) => {
                let v = Words(values(&m));
                let key = if way == Way::Milled { "way.stock_block" } else { "way.stock_strip" };
                let lost = m.stock() * m.waste();
                let percent = number(m.waste() * 100.0, 0);
                (v.say(key), format!("{percent} % ({})", m.unit.volume(lost)))
            }
        };
        vec![name, stock, waste, good, bad]
    });
    let head = ["way", "stock", "waste", "good", "bad"];
    Table {
        head: head.map(|h| t(&format!("hinge.ways.{h}"))).to_vec(),
        rows: rows.collect(),
        note: t("hinge.ways.note"),
    }
}

pub fn recipe(s: &Sizes) -> Recipe {
    let w = Words(values(s));
    let folded = s.way.folded();
    let strip = s.way != Way::Milled;
    let holes = s.holes > 0;
    // Whether a step drills or mills: screw holes, rivet holes, or the bore of a milled eye.
    let drills = holes || s.way == Way::Riveted || !strip;
    // A list with the lines that hold for these sizes.
    let pick = |all: &[(&'static str, bool)]| -> Vec<&'static str> {
        all.iter().filter(|(_, on)| *on).map(|(k, _)| *k).collect()
    };
    let tight = strip && s.material.id == "mild-steel" && s.r() < 2.0 * s.t();
    let (weld, rivet) = (s.way == Way::Welded, s.way == Way::Riveted);
    let sheet_alu = s.material.source == "en485";
    let by_way = |rolled, folded_, milled| match s.way {
        Way::Rolled => rolled,
        Way::Welded | Way::Riveted => folded_,
        Way::Milled => milled,
    };

    Recipe {
        title: w.say(by_way("title.rolled", if weld { "title.welded" } else { "title.riveted" }, "title.milled")),
        does: w.say("does"),
        dangers: w.list(&pick(&[
            ("danger.load", true),
            ("danger.weld", weld),
            ("danger.weld_stainless", weld && s.material.id == "stainless"),
            ("danger.weld_copper", weld && ["brass", "copper"].contains(&s.material.id)),
            ("danger.eyes", true),
            ("danger.edges", true),
            ("danger.drill", drills),
            ("danger.pinch", true),
        ])),
        made: w.say(if strip { "made" } else { "made.milled" }),
        words: w.rows(&pick(&[
            ("word.leaf", true),
            ("word.eye", true),
            ("word.knuckle", true),
            ("word.finger", strip),
            ("word.rod", strip),
        ])),
        sizes: w.rows(&pick(&[
            ("size.hinge", true),
            ("size.pin", true),
            ("size.knuckles", true),
            ("size.gap", true),
            ("size.closed", true),
            ("size.opening", true),
            ("size.blank", strip),
            ("size.cutouts", true),
            ("size.holes", holes),
            ("size.rod", strip),
            ("size.spacer", s.way == Way::Rolled),
            ("size.tab", folded),
            ("size.block", !strip),
        ])),
        buy: w.list(&pick(&[
            ("buy.strip", strip),
            ("buy.block", !strip),
            ("buy.pin", true),
            ("buy.rivets", rivet),
            ("buy.instead", true),
        ])),
        tools: w.list(&pick(&[
            ("tool.vise", strip),
            ("tool.rod", strip),
            ("tool.spacer", s.way == Way::Rolled),
            ("tool.saw", strip),
            ("tool.mill", !strip),
            ("tool.drill", drills),
            ("tool.weld", weld),
            ("tool.measure", true),
        ])),
        pictures: pictures::all(s),
        steps: w.steps(&pick(&[
            ("trial", strip),
            ("cut", strip),
            ("fingers", strip),
            ("holes", strip && holes),
            ("first", strip),
            ("round", s.way == Way::Rolled),
            ("close", s.way == Way::Rolled),
            ("over", folded),
            ("clamp", folded),
            ("weld", weld),
            ("rivet", rivet),
            ("other", strip),
            ("square", !strip),
            ("bore", !strip),
            ("shape", !strip),
            ("mill_fingers", !strip),
            ("mill_holes", !strip && holes),
            ("fit", true),
            ("pin", true),
            ("try", true),
        ])),
        ways: ways(s),
        limits: w.list(&pick(&[
            ("limit.load", true),
            ("limit.own", true),
            ("limit.length", strip),
            ("limit.radius_steel", strip && !sheet_alu),
            ("limit.radius_alu", strip && sheet_alu),
            ("limit.tight", tight),
            ("limit.rivet", rivet),
            ("limit.weld", weld),
        ])),
        sources: pick(&[
            ("googerty", strip),
            ("hooper", true),
            ("ganoksin", true),
            ("ilgen", strip),
            ("navy", strip),
            ("to1a9", strip),
            ("bending", tight),
            ("durma", strip && !sheet_alu),
            ("en485", strip && sheet_alu),
            ("fit", true),
            ("ccohs", weld),
            ("hse", weld),
        ]),
    }
}
