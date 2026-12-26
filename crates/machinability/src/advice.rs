//! Shop advice in the fixes of findings that are there already (CamCraftLabs#1290): a fix in a
//! rule's file whose `when` is one of [`CONDITIONS`] is added here, after the checks ran, to the
//! findings where the geometry of the part makes it good advice. No finding, severity or score
//! changes.
//! Provenance: our own geometry; the advice is general shop practice and gives no number.

use crate::brep::Brep;
use crate::cyl::{self, CylGroup};
use crate::drill_first::{self, Block};
use crate::geom::{Mesh, cross, dot, scale, unit};
use crate::harden;
use crate::holes;
use crate::own_piece::{self, Kind};
use crate::plan::Setup;
use crate::rules::{Hit, Rules};
use crate::settings::Settings;
use crate::{bolt_down, both_ends, saw_slot, slanted_end};
use findings::{Confidence, Suggestion};

/// The conditions of the fixes that wait for this pass.
pub const CONDITIONS: &[&str] = &[
    WALLED_CORNER,
    OPEN_BOTH_ENDS,
    BLIND_HOLE,
    BEFORE_HARDENING,
    NOT_A_BORE,
    DRILL_FIRST,
    OWN_PIN,
    OWN_BLOCK,
    BOTH_ENDS,
    SAW_SLOT,
    SLANTED_END,
    BOLT_DOWN,
];
/// MACH-DEEP-RADIUS: an upright corner of a pocket or a window, not the foot of an open step.
pub const WALLED_CORNER: &str = "walled_corner";
/// MACH-DEEP-RADIUS: the corner goes right through, so a cutter reaches it from both sides.
pub const OPEN_BOTH_ENDS: &str = "open_both_ends";
/// MACH-HOLE-SIZE: a face of the part closes an end of the hole, a floor or the step of a
/// counterbore (CamCraftLabs#1290: a through hole whose open ends the file does not prove gets no
/// pin advice).
pub const BLIND_HOLE: &str = "blind_hole";
/// MACH-HARDEN: the first finding of the rule, on a part that has a hole.
pub const BEFORE_HARDENING: &str = "before_hardening";
/// MACH-FINISH: the finding is not about bores, which must fit something.
pub const NOT_A_BORE: &str = "not_a_bore";
/// MACH-HOLE-SLANTED, MACH-HOLE-EDGE: the hole can be drilled in the whole block, before the slope
/// or the side is cut (`drill_first`, CamCraftLabs#1291).
pub const DRILL_FIRST: &str = "drill_first";
/// MACH-WASTE, MACH-SMALL-FEATURE, MACH-UNDERCUT: a thin round post causes the finding
/// (`own_piece`, CamCraftLabs#1293).
pub const OWN_PIN: &str = "own_pin";
/// MACH-WASTE: a tall block on the part causes the finding.
pub const OWN_BLOCK: &str = "own_block";
/// MACH-TRAVEL: the work lies near the two ends of a part that is too long (`both_ends`,
/// CamCraftLabs#1294, as the three below).
pub const BOTH_ENDS: &str = "both_ends";
/// MACH-DEEP-NARROW, MACH-SMALL-FEATURE: a straight slot that is open at both ends (`saw_slot`).
pub const SAW_SLOT: &str = "saw_slot";
/// MACH-ODD-ANGLE: an end of the part that lies level when the part is tilted in the vise
/// (`slanted_end`).
pub const SLANTED_END: &str = "slanted_end";
/// MACH-HOLD: an earlier setup from the other side can make a thread to bolt the part down by
/// (`bolt_down`).
pub const BOLT_DOWN: &str = "bolt_down";
/// The conditions that must hold for each place of a problem.
const FOR_ALL: [&str; 6] = [
    DRILL_FIRST,
    OWN_PIN,
    OWN_BLOCK,
    SAW_SLOT,
    SLANTED_END,
    BOLT_DOWN,
];

/// Axes within about 1 degree count as the same direction (as in holdgeo.rs).
const ALIGN: f64 = 0.9998;

/// Adds the fixes whose condition is met. The places of one problem are one card, which shows the
/// fixes of its first place, so a condition that one place meets counts for all of them; but
/// [`FOR_ALL`] are said only when they are right for each of them.
/// `floor`: the faces of the rounds that are floor edges, which get no advice for a corner.
pub fn add(
    rules: &Rules,
    (brep, mesh): (&Brep, &Mesh),
    s: &Settings,
    (floor, plan): (&[usize], &[Setup]),
    hits: &mut [Hit],
) {
    let groups = cyl::groups(brep);
    let corners = |h: &Hit| -> Vec<&CylGroup> {
        let mut all = of(&groups, h);
        all.retain(|g| !g.faces.iter().any(|f| floor.contains(f)));
        all
    };
    let first_harden = (0..hits.len())
        .filter(|&i| hits[i].finding.rule_id == harden::RULE)
        .min_by_key(|&i| hits[i].finding.severity);
    let block = Block::of(brep, s, hits);
    let met: Vec<Vec<&str>> = hits
        .iter()
        .enumerate()
        .map(|(i, h)| match h.finding.rule_id.as_str() {
            "MACH-DEEP-RADIUS" => corner(brep, mesh, s, &corners(h)),
            "MACH-HOLE-SIZE"
                if of(&groups, h)
                    .iter()
                    .any(|g| holes::has_closed_end(brep, g)) =>
            {
                vec![BLIND_HOLE]
            }
            harden::RULE if Some(i) == first_harden && groups.iter().any(CylGroup::is_hole) => {
                vec![BEFORE_HARDENING]
            }
            "MACH-FINISH" if !of(&groups, h).iter().any(|g| g.is_hole()) => vec![NOT_A_BORE],
            drill_first::SLANTED | drill_first::EDGE
                if block.as_ref().is_some_and(|block| {
                    drill_first::helps((brep, mesh), s, block, h, &of(&groups, h))
                }) =>
            {
                vec![DRILL_FIRST]
            }
            own_piece::WASTE | own_piece::SMALL | own_piece::UNDERCUT => {
                match own_piece::helps((brep, mesh), s, h) {
                    Some(Kind::Pin) => vec![OWN_PIN],
                    Some(Kind::Block) => vec![OWN_BLOCK],
                    None if is_small(h) && saw_slot::helps((brep, mesh), h) => vec![SAW_SLOT],
                    None => Vec::new(),
                }
            }
            saw_slot::DEEP if saw_slot::helps((brep, mesh), h) => vec![SAW_SLOT],
            both_ends::RULE if both_ends::helps(brep, s, plan) => vec![BOTH_ENDS],
            slanted_end::RULE if slanted_end::helps(brep, s, h) => vec![SLANTED_END],
            bolt_down::RULE if bolt_down::helps(mesh, brep, s, plan, h) => vec![BOLT_DOWN],
            _ => Vec::new(),
        })
        .collect();
    let all: Vec<Vec<&str>> = (0..hits.len())
        .map(|i| {
            let like = (0..hits.len()).filter(|&j| same_problem(&hits[i], &hits[j]));
            let like: Vec<&Vec<&str>> = like.map(|j| &met[j]).collect();
            let right = |w: &&str| !FOR_ALL.contains(w) || like.iter().all(|met| met.contains(w));
            like.iter()
                .flat_map(|met| met.iter().copied())
                .filter(right)
                .collect()
        })
        .collect();
    for (h, met) in hits.iter_mut().zip(all) {
        let Some(rule) = rules.rules.get(&h.finding.rule_id) else {
            continue;
        };
        let fits = |w: &str| CONDITIONS.contains(&w) && met.contains(&w);
        let fixes = rule.suggestions.iter();
        let fixes = fixes.filter(|g| g.when.as_deref().is_some_and(fits));
        h.finding.suggestions.extend(fixes.map(|g| Suggestion {
            fix: g.fix.clone(),
            trade_off: g.trade_off.clone(),
            confidence: Confidence::Sure,
        }));
    }
}

fn is_small(h: &Hit) -> bool {
    h.finding.rule_id == own_piece::SMALL
}

/// The two findings are places of one problem (as `groups::group` joins them).
fn same_problem(a: &Hit, b: &Hit) -> bool {
    let (a, b) = (&a.finding, &b.finding);
    a.rule_id == b.rule_id && a.severity == b.severity && a.why == b.why
}

/// The round walls that a finding marks.
fn of<'a>(groups: &'a [CylGroup], h: &Hit) -> Vec<&'a CylGroup> {
    let marked = |g: &&CylGroup| g.faces.iter().any(|f| h.faces.contains(f));
    groups.iter().filter(marked).collect()
}

/// What the inside corners `arcs` of one finding are. A round that lies across every tool
/// direction is a floor edge: no advice for a corner.
fn corner(brep: &Brep, mesh: &Mesh, s: &Settings, arcs: &[&CylGroup]) -> Vec<&'static str> {
    let along = |g: &&&CylGroup| {
        let axis = unit(g.axis);
        s.directions.iter().any(|d| dot(*d, axis).abs() > ALIGN)
    };
    let upright: Vec<&&CylGroup> = arcs.iter().filter(along).collect();
    let mut out = Vec::new();
    if upright.iter().any(|g| walled(brep, mesh, g)) {
        out.push(WALLED_CORNER);
    }
    if upright.iter().any(|g| holes::is_through(brep, g)) {
        out.push(OPEN_BOTH_ENDS);
    }
    out
}

/// The air at the corner is closed on at least three of four sides across its axis, as in
/// `corners::enclosed`: a pocket, a slot or a window, not a step.
fn walled(brep: &Brep, mesh: &Mesh, g: &CylGroup) -> bool {
    let axis = unit(g.axis);
    let reference = if axis[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        brep.frame().unwrap_or([1.0, 0.0, 0.0])
    };
    let u = unit(cross(axis, reference));
    let v = cross(axis, u);
    let sides = [u, scale(u, -1.0), v, scale(v, -1.0)];
    sides.iter().filter(|d| mesh.blocked(g.centre, **d)).count() >= 3
}
