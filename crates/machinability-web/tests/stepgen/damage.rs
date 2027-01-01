//! Damage to one face of a STEP text that `Step::text` wrote (CamCraftLabs#1630): what a writer does
//! that the reader does not take, and what a broken file has. Our own code; the entities are those
//! of ISO 10303-42.

use Damage::*;

/// What is wrong with a face.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Damage {
    /// Its surface is of a kind that the reader does not take.
    Offset,
    /// The same, with a comment and white space before the bracket, as ISO 10303-21 allows.
    Spaced,
    /// The same with another kind.
    Trimmed,
    /// Its surface is not in the file: the STEP library drops the face (CamCraftLabs#1656).
    NoSurface,
    /// Each edge of its boundary is lost.
    NoEdges,
    /// The first edge of its boundary is lost.
    OneEdge,
    /// The curve of its first edge is not in the file, for the face on the other side too.
    NoCurve,
    /// One loop of its boundary is not in the file.
    NoLoop,
    /// The file gives it no boundary at all.
    NoBounds,
}

pub const ALL: [Damage; 9] = [
    Offset, Spaced, Trimmed, NoSurface, NoEdges, OneEdge, NoCurve, NoLoop, NoBounds,
];

impl Damage {
    /// The face has its boundary and its surface is not read: the part is rated without it.
    pub fn is_named(self) -> bool {
        matches!(self, Offset | Spaced | Trimmed)
    }

    /// The boundary is damaged: the file is refused.
    pub fn is_boundary(self) -> bool {
        !self.is_named() && self != NoSurface
    }
}

/// A number that no entity has.
const LOST: &str = "#999999";

/// What stands behind `#n=` for the entity `id` (`#n`).
fn args(text: &str, id: &str) -> String {
    let start = format!("\n{id}=");
    let from = text.find(&start).expect(id) + start.len();
    let rest = &text[from..];
    rest[..rest.find(";\n").expect("end")].to_string()
}

fn refs(args: &str) -> Vec<String> {
    let digit = |c: char| !c.is_ascii_digit();
    let each = args.split('#').skip(1);
    let each = each.map(|s| s.split(digit).next().unwrap_or(""));
    each.map(|d| format!("#{d}")).collect()
}

fn set(text: &str, id: &str, new: &str) -> String {
    let old = format!("\n{id}={};\n", args(text, id));
    text.replacen(&old, &format!("\n{id}={new};\n"), 1)
}

/// The entity `id` with its reference `k` lost.
fn lose(text: &str, id: &str, k: usize) -> String {
    let own = args(text, id);
    set(text, id, &own.replacen(&refs(&own)[k], LOST, 1))
}

/// The text with each entity on one line, as `Step::text` writes it: other writers break a long one.
pub fn one_line(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    while let Some(first) = lines.next() {
        let mut all = first.to_string();
        while all.starts_with('#') && !all.ends_with(';') {
            let Some(more) = lines.next() else { break };
            all.push_str(more);
        }
        if all.starts_with('#') {
            for (old, new) in [
                (" =", "="),
                ("= ", "="),
                ("( ", "("),
                (" (", "("),
                (", ", ","),
            ] {
                all = all.replace(old, new);
            }
        }
        out.push_str(&all);
        out.push('\n');
    }
    out
}

/// The faces of the shells, in their order.
pub fn faces(text: &str) -> Vec<String> {
    let shells = text.lines().filter(|l| l.contains("=CLOSED_SHELL"));
    let each = shells.filter_map(|l| l.split_once('='));
    each.flat_map(|(_, args)| refs(args)).collect()
}

/// `text` with the face `k` damaged. `new` is a number that no entity has yet.
pub fn damage(text: &str, k: usize, d: Damage, new: usize) -> String {
    let id = faces(text)[k].clone();
    let face = args(text, &id);
    let (before, rest) = face.split_once(",(").expect("bounds");
    let (list, after) = rest.split_once(')').expect("end");
    let bounds = refs(list);
    let surface = refs(after)[0].clone();
    let face_on = |bounds: &[String], surface: &str| {
        let after = after.replacen(&refs(after)[0], surface, 1);
        format!("{before},({}){after}", bounds.join(","))
    };
    let other = |kind: String| {
        let faced = set(text, &id, &face_on(&bounds, &format!("#{new}")));
        faced.replacen("DATA;\n", &format!("DATA;\n#{new}={kind};\n"), 1)
    };
    let uses = |b: &String| refs(&args(text, &refs(&args(text, b))[0]));
    match d {
        Offset => other(format!("OFFSET_SURFACE('',{surface},0.,.F.)")),
        Spaced => other(format!(
            "OFFSET_SURFACE /* a; b */\n ('it''s; #7',{surface},0.,.F.)"
        )),
        Trimmed => other(format!(
            "RECTANGULAR_TRIMMED_SURFACE('',{surface},0.,1.,0.,1.,.T.,.T.)"
        )),
        NoSurface => set(text, &id, &face_on(&bounds, LOST)),
        NoEdges => {
            let all = bounds.iter().flat_map(uses);
            all.fold(text.to_string(), |t, e| lose_once(&t, &e, 0))
        }
        OneEdge => lose_once(text, &uses(&bounds[0])[0], 0),
        NoCurve => {
            let edge = refs(&args(text, &uses(&bounds[0])[0]))[0].clone();
            lose_once(text, &edge, 2)
        }
        NoLoop => {
            let mut some = bounds.clone();
            some[0] = LOST.into();
            set(text, &id, &face_on(&some, &surface))
        }
        NoBounds => set(text, &id, &face_on(&[], &surface)),
    }
}

/// [`lose`], for an entity that a second damage may have lost already.
fn lose_once(text: &str, id: &str, k: usize) -> String {
    if id == LOST || refs(&args(text, id))[k] == LOST {
        text.to_string()
    } else {
        lose(text, id, k)
    }
}
