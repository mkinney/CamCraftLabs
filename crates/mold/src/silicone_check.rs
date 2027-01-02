//! The check of a part that is cast in a one-piece or two-layer silicone mold (CamCraftLabs#961),
//! as the process `resin-silicone` of `mold check` and of the Moldability plugin: the air that
//! the shape traps in both pours (`air`, RESIN-AIR), the stretch that lets the part out beside
//! the silicone's elongation at break (`stretch`, RESIN-STRETCH), and the bubble estimate of the
//! silicone and of the casting material (`bubbles`, no finding). The pull is the way the mold
//! lifts off the master: up while the silicone is poured. Not a flow simulation and not a stress
//! analysis.
//! Provenance: our own code; each check names its sources in its own module.

use crate::air::{Air, AirSettings, air};
use crate::catalog::{f1, f2, t, tr};
use crate::check::{Check, Mark};
use crate::data::{Row, Table, materials as material_table, name_of};
use crate::rules::{Rules, rules};
use crate::settings::{Settings, label};
use crate::silicone_extra::{self as extra, Amounts, ThinWall, Vent};
use crate::silicone_gaps as gaps;
use crate::silicone_liquid::{LiquidFacts, known, room, sentences, worked};
use crate::silicone_ways::{self as ways, Direction};
use crate::stretch::{Silicone, Stretch, StretchSettings, stretch};
use findings::{Finding, Report};
use machinability::brep::Brep;
use machinability::geom::{V, len, scale, unit};
use serde::Serialize;

/// The process id of data/mold/processes.json.
pub const PROCESS: &str = "resin-silicone";
/// The casting material when none is given.
pub const DEFAULT_MATERIAL: &str = "smooth-cast-300";
/// What the check takes as the casting material: liquids first, then the filled mixes.
pub const CAST: [&str; 5] = [
    "smooth-cast-300",
    "resin-own",
    "jesmonite-ac100",
    "jesmonite-ac830",
    "filled-own",
];
/// The filled mixes: they can hold a bubble for good, so they get the shape checks only.
pub const FILLED: [&str; 3] = ["jesmonite-ac100", "jesmonite-ac830", "filled-own"];
/// The silicone over the highest point of the master when the user gives none, mm: the 0.5 in of
/// the process row (`mold_wall`).
pub const OVER_MM: f64 = 12.7;
const KIND: &str = "silicone";

pub fn is_silicone_check(process: &str) -> bool {
    process == PROCESS
}

/// The Moldability plugin makes no silicone mold: `mold make` of the command line does.
pub fn refuse_make(process: &str) -> Result<(), String> {
    if is_silicone_check(process) {
        return Err(t("silicone.check.make_refused").into());
    }
    Ok(())
}

/// The name of the casting material `id`: of its row in the table, or of the user's own resin or
/// filled mix, which have no row because they have no values.
pub fn cast_name(table: &Table, id: &str) -> String {
    match id {
        "resin-own" => t("silicone.check.own.resin").into(),
        "filled-own" => t("silicone.check.own.filled").into(),
        _ => name_of(table, id),
    }
}

/// The casting material with this id or name, when the check takes it.
pub fn material(id: &str) -> Result<String, String> {
    let table = material_table()?;
    let key = crate::data::id_in(&table, id);
    if CAST.contains(&key.as_str()) {
        return Ok(key);
    }
    Err(tr!("silicone.check.takes", id = id, list = CAST.join(", ")))
}

/// The silicones of the material table that have values of their own grade, as ids.
pub fn silicones() -> Result<Vec<String>, String> {
    let table = material_table()?;
    let graded = |r: &Row| r.kind == KIND && r.values.contains_key("elongation_break");
    Ok(table
        .rows
        .iter()
        .filter(|(_, r)| graded(r))
        .map(|(id, _)| id.clone())
        .collect())
}

/// What the check measured and worked out, beside its findings.
#[derive(Debug, Clone, Serialize)]
pub struct Facts {
    /// The height of the part along the pull, and the silicone over it, mm.
    pub height_mm: f64,
    pub over_mm: f64,
    pub silicone: LiquidFacts,
    /// None for a filled mix, which gets no bubble estimate.
    pub cast: Option<LiquidFacts>,
    pub filled: bool,
    /// Pockets and their air in cm3: the silicone pour, then the casting.
    pub pockets: [usize; 2],
    pub air_cm3: [f64; 2],
    /// Level roof under which bubbles can stay, cm2, for the two pours.
    pub level_roof_cm2: [f64; 2],
    /// Space under the master that the board closes, cm3.
    pub board_cm3: f64,
    /// Space that the silicone, then what is cast, cannot reach at all, cm3: a closed void, and a
    /// body that is not joined to the opening.
    pub closed_cm3: [f64; 2],
    /// High points of both pours with a pocket too low or too narrow to measure.
    pub small_pockets: usize,
    /// Whether the stretch round the outside was measured, and the faces inside where it was not.
    pub stretch_measured: bool,
    pub stretch_held: usize,
    pub most_stretch_pct: f64,
    /// Why the stretch was compared with nothing that holds (`silicone_extra::stretch_open`).
    pub stretch_open: Option<&'static str>,
    /// The backing silicone's own pour, when the mold has two layers and the backing is of the
    /// table. It is taken at the same depth as the face coat.
    pub backing: Option<LiquidFacts>,
    /// Up while the silicone is poured, and up while the mold is filled.
    pub silicone_up: [f64; 3],
    pub fill_up: [f64; 3],
    /// The trapped air with each of the six axes up, when it was asked for; else empty.
    pub directions: Vec<Direction>,
    /// The thinnest wall of the part, where what is cast must run through.
    pub thin_wall: Option<ThinWall>,
    /// The narrowest slot, hole or pocket of the part, where the silicone must run in.
    pub narrow_gap: Option<gaps::NarrowGap>,
    /// Where a vent would let each pocket's air out: its highest point.
    pub vents: Vec<Vent>,
    pub amounts: Amounts,
    /// The sentences of all this for a reader, in order.
    pub lines: Vec<String>,
}

/// One layer of the mold for the stretch: the row `id`, or the user's own silicone, with the
/// typed elongation and modulus before the table's.
fn layer(
    rules: &Rules,
    table: &Table,
    id: Option<&str>,
    own: &'static str,
    typed: (Option<f64>, Option<f64>),
) -> Result<Silicone, String> {
    let mut k = match id {
        Some(id) => crate::stretch_cli::silicone_in(rules, table, id)?,
        None => Silicone {
            name: t(own).into(),
            ..Silicone::default()
        },
    };
    if let Some(pct) = typed.0 {
        k.elongation_pct = Some(pct);
        k.source = t("cli.stretch.typed").into();
    }
    if let Some(psi) = typed.1 {
        k.modulus_100_psi = Some(psi);
        k.modulus_source = t("cli.stretch.typed").into();
    }
    Ok(k)
}

/// The findings of the two checks with what a picture marks for each, most serious first.
fn gathered(file: &str, brep: &Brep, a: &Air, s: &Stretch) -> (Vec<Finding>, Vec<Mark>) {
    let pockets = a.silicone.pockets.iter().chain(&a.fill.pockets);
    let mut all: Vec<(Finding, Mark)> = Vec::new();
    let mark = |f: &Finding, faces: Vec<usize>, at: V| Mark {
        rule_id: f.rule_id.clone(),
        faces,
        at,
    };
    for (f, p) in a.report.findings.iter().zip(pockets) {
        all.push((f.clone(), mark(f, p.faces.clone(), p.at)));
    }
    let corner = |face: usize| {
        let found = brep.faces.iter().find(|f| f.id == face);
        found.and_then(|f| f.vertices.first().copied())
    };
    for (k, f) in s.report.findings.iter().enumerate() {
        let m = match s.necks.get(k) {
            Some(n) => mark(f, n.faces.clone(), n.at),
            // After the necks: the faces whose hold is not measured.
            None => {
                let at = s.not_measured.first().and_then(|id| corner(*id));
                mark(f, s.not_measured.clone(), at.unwrap_or([0.0; 3]))
            }
        };
        all.push((f.clone(), m));
    }
    for (f, _) in &mut all {
        f.location.file = Some(file.to_string());
    }
    all.sort_by_key(|(f, _)| f.severity);
    all.into_iter().unzip()
}

/// The sentences of the trapped air and of the stretch.
fn shape_lines(a: &Air, s: &Stretch, facts: &Facts) -> Vec<String> {
    let mut out = vec![tr!(
        "silicone.check.air",
        n = facts.pockets[0],
        volume = f2(facts.air_cm3[0]),
        m = facts.pockets[1],
        cast = f2(facts.air_cm3[1])
    )];
    for (pour, id) in [
        (&a.silicone, "silicone.check.level.silicone"),
        (&a.fill, "silicone.check.level.cast"),
    ] {
        if pour.level_roof_cm2 >= 0.1 {
            out.push(tr!(id, area = f1(pour.level_roof_cm2)));
        }
    }
    out.extend(extra::missed_lines(facts));
    out.extend(extra::stretch_line(s, facts.most_stretch_pct));
    out
}

pub fn check(file: &str, brep: &Brep, s: &Settings) -> Result<Check, String> {
    let rules = rules()?;
    let material = material(&s.material)?;
    if len(s.pull) < 1e-9 || s.pull.iter().any(|x| !x.is_finite()) {
        return Err(t("check.no_pull").into());
    }
    let ask = &s.silicone.normal();
    ask.validate()?;
    let up = unit(s.pull);
    let fill_up = unit(ask.fill.up(up));
    let table = material_table()?;

    let air_settings = AirSettings {
        silicone_up: up,
        fill_up: Some(fill_up),
        pressure_bar: ask.pressure_bar,
        vacuum_mbar: ask.vacuum_mbar.filter(|_| ask.vacuum_in_box),
        vacuum_silicone_only: true,
        board: ask.board,
    };
    let a = air(&rules, brep, &air_settings)?;
    let face = layer(
        &rules,
        &table,
        ask.silicone.as_deref(),
        "cli.stretch.your_silicone",
        (ask.elongation_pct, ask.modulus_psi),
    )?;
    let backing = match (&ask.backing, ask.backing_elongation_pct) {
        (None, None) => None,
        (id, pct) => Some(layer(
            &rules,
            &table,
            id.as_deref(),
            "cli.stretch.your_backing",
            (pct, None),
        )?),
    };
    let stretch_settings = StretchSettings {
        out: scale(up, -1.0),
        silicone: Some(face.clone()),
        backing: backing.clone(),
        board: ask.board,
    };
    let st = stretch(&rules, brep, &stretch_settings)?;
    let st = crate::silicone_agree::agreed(brep, &a, st);

    let (lo, height_mm) = ways::span(brep, up);
    // What is cast stands as deep as the part is high the way the mold is filled.
    let cast_mm = ways::span(brep, fill_up).1;
    let over_mm = ask.over_mm.unwrap_or(OVER_MM);
    let filled = FILLED.contains(&material.as_str());

    let row = ask.silicone.as_ref().and_then(|id| table.rows.get(id));
    let (mut silicone, ends) = known(&rules, &face.name, row, &ask.typed);
    // A silicone with filler in it has no bubble estimate: see `silicone_extra::filled_line`.
    if !ask.silicone_filled {
        worked(&mut silicone, &ends, height_mm + over_mm, over_mm, ask);
    }
    let no_cup = ask.no_cup();
    let cast_name = cast_name(&table, &material);
    let cast = (!filled).then(|| {
        let (mut cast, ends) = known(&rules, &cast_name, table.rows.get(&material), &ask.cast);
        worked(&mut cast, &ends, cast_mm, 0.0, &no_cup);
        cast
    });

    // The backing is a pour of its own, with its own pot life: taken at the same depth.
    let backing_facts = backing.as_ref().zip(ask.backing.as_ref()).map(|(b, id)| {
        let (mut facts, ends) = known(&rules, &b.name, table.rows.get(id), &Default::default());
        if !ask.silicone_filled {
            worked(&mut facts, &ends, height_mm + over_mm, over_mm, ask);
        }
        facts
    });
    let directions = match ask.all_directions {
        true => ways::directions(&rules, brep, &air_settings),
        false => Vec::new(),
    };
    let thin_wall = extra::thinnest_wall(brep, s.spacing);
    let level_mm = height_mm + over_mm;
    // A filled mix has no row: its density is the typed one.
    let cast_density = cast
        .as_ref()
        .map_or(ask.cast.density_g_cm3, |c| c.density_g_cm3);
    let densities = (silicone.density_g_cm3, cast_density);
    let pour = (up, level_mm, a.silicone.board_cm3);
    let amounts = extra::amounts(brep, ask, pour, densities);
    let (pockets, air_cm3) = ways::counted(&a);
    let mut facts = Facts {
        height_mm,
        over_mm,
        silicone,
        cast,
        filled,
        pockets,
        air_cm3,
        level_roof_cm2: [a.silicone.level_roof_cm2, a.fill.level_roof_cm2],
        board_cm3: a.silicone.board_cm3,
        closed_cm3: [a.silicone.closed_cm3, a.fill.closed_cm3],
        small_pockets: a.silicone.small.len() + a.fill.small.len(),
        stretch_measured: st.measured,
        stretch_held: st.not_measured.len(),
        most_stretch_pct: st.necks.iter().map(|n| n.stretch_pct).fold(0.0, f64::max),
        stretch_open: extra::stretch_open(ask, &st, &stretch_settings),
        backing: backing_facts,
        silicone_up: up,
        fill_up,
        directions,
        thin_wall,
        narrow_gap: gaps::of_pour(brep, s.spacing, &a.silicone),
        vents: extra::vents(&a),
        amounts,
        lines: Vec::new(),
    };
    let mut lines = shape_lines(&a, &st, &facts);
    lines.extend(extra::off_board_line(ask));
    lines.insert(0, ways::chosen_line(up, fill_up));
    lines.extend(ways::directions_lines(&facts.directions));
    lines.push(t("silicone.check.pour.silicone").to_string());
    if ask.silicone_filled {
        lines.push(extra::filled_line());
    } else {
        lines.extend(sentences(&facts.silicone, over_mm, ask));
        if let Some(b) = &facts.backing {
            lines.extend(extra::backing_lines(b, over_mm, ask));
        }
    }
    lines.extend(gaps::gap(&facts));
    lines.push(t("silicone.check.pour.cast").to_string());
    match &facts.cast {
        Some(cast) => {
            lines.extend(sentences(cast, 0.0, &no_cup));
            if cast.missing.is_empty() {
                lines.push(t("silicone.check.pigment").to_string());
            }
        }
        None => lines.push(tr!("silicone.check.filled", material = cast_name)),
    }
    lines.extend(gaps::wall(&facts));
    lines.extend(extra::amount_lines(
        &facts.amounts,
        ask,
        level_mm,
        &cast_name,
    ));
    if ask.vibration {
        lines.push(t("silicone.check.vibration").to_string());
    }
    lines.extend(room(ask));
    lines.extend(extra::headroom(ask, level_mm));
    lines.push(t("silicone.check.limits").to_string());
    facts.lines = lines;

    let (mut found, marks) = gathered(file, brep, &a, &st);
    extra::filled_stretch(&mut found, ask);
    let (found, marks) = extra::with_built(found, marks, ask);
    let report = Report::new(found);
    let rating = crate::score::rate(&report.findings, &crate::score::weights()?);
    Ok(Check {
        file: file.into(),
        pull: up,
        pull_label: label(up),
        parting: lo,
        parting_raised: None,
        core_faces: Vec::new(),
        process: s.process.clone(),
        material,
        nominal_wall: None,
        spacing: s.spacing,
        report,
        rating,
        marks,
        draft_script: None,
        cast: None,
        hints: Vec::new(),
        hint_marks: Vec::new(),
        hinges: Vec::new(),
        silicone: Some(facts),
    })
}
