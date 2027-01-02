//! The kinds of the STEP face surfaces (ISO 10303-42 entity names), in the words of the reader's
//! messages, and the check that names a surface kind the reader does not take yet
//! (CamCraftLabs#258). Provenance: our own code; the entity names are those of ISO 10303-42.

use monstertruck_io::step::load::step_geometry::{ElementarySurface, Surface, SweepSurface};
use std::collections::HashMap;
use std::ops::Range;

/// The face kind of the B-rep facts: the names the OpenCascade reader gives
/// (tools/step-reader/step_to_json.py), so both readers agree; a freeform face is "other".
pub fn surface_kind(s: &Surface) -> &'static str {
    match s {
        Surface::ElementarySurface(ElementarySurface::Plane(_)) => "plane",
        Surface::ElementarySurface(ElementarySurface::CylindricalSurface(_)) => "cylinder",
        Surface::ElementarySurface(ElementarySurface::ConicalSurface(_)) => "cone",
        Surface::ElementarySurface(ElementarySurface::Sphere(_)) => "sphere",
        Surface::ElementarySurface(ElementarySurface::ToroidalSurface(_)) => "torus",
        _ => "other",
    }
}

/// The surface kind in words, for messages: a freeform face is named by its STEP kind.
pub fn surface_name(s: &Surface) -> &'static str {
    match s {
        Surface::BsplineSurface(_) => "B-spline surface",
        Surface::NurbsSurface(_) => "rational B-spline surface",
        Surface::SweepSurface(SweepSurface::ExtrusionSurface(_)) => "surface of linear extrusion",
        Surface::SweepSurface(SweepSurface::RevolutionSurface(_)) => "surface of revolution",
        other => surface_kind(other),
    }
}

/// The STEP surface entities that the reader does not take yet, with their names in words.
/// (The monstertruck-io reader, src/step/load/mod.rs, takes the plane, cylinder, cone, sphere,
/// torus, B-spline, uniform, quasi-uniform, Bezier, linear extrusion and revolution surfaces.)
pub const UNREAD_SURFACES: [(&str, &str); 5] = [
    ("OFFSET_SURFACE", "offset surface"),
    ("RECTANGULAR_TRIMMED_SURFACE", "rectangular trimmed surface"),
    ("CURVE_BOUNDED_SURFACE", "curve-bounded surface"),
    (
        "RECTANGULAR_COMPOSITE_SURFACE",
        "rectangular composite surface",
    ),
    ("SURFACE_REPLICA", "surface replica"),
];

/// A face whose surface the reader refuses, named before the conversion tries it.
pub(crate) struct Refused {
    /// The place of the face in the file, as [`unread_surfaces`] counts.
    pub number: usize,
    /// The surface entity that [`crate::stand_in::planes`] puts a plane in place of.
    pub entity: u64,
    /// The error to show, naming the face and why.
    pub message: String,
}

/// Why the STEP library refuses a torus surface, in our words, or [`None`] when it reads it
/// (CamCraftLabs#1656). The library (monstertruck-io, src/step/load/step_types/surface.rs)
/// refuses a torus whose radii are not positive lengths, a torus that cuts through itself (its
/// tube radius more than the radius it runs about), and a degenerate torus that names its inner
/// sheet. The threshold below is the library's own (monstertruck-core, TOLERANCE: 1e-6 of the
/// two radii together), so the pre-scan marks no torus the library reads; a face the library
/// leaves out beside this check is named by the count of the faces of the file against the part
/// (shell_audit.rs).
fn torus_refusal(kind: &str, args: &str) -> Option<&'static str> {
    let inner = args.trim().trim_start_matches('(').trim_end_matches(')');
    let all: Vec<&str> = inner.split(',').map(str::trim).collect();
    let degenerate = kind == "DEGENERATE_TOROIDAL_SURFACE";
    // The last fields are the two radii, and for a degenerate torus the sheet to take.
    let need = if degenerate { 3 } else { 2 };
    if all.len() < need {
        return None;
    }
    let tail = &all[all.len() - need..];
    let (Ok(major), Ok(minor)) = (tail[0].parse::<f64>(), tail[1].parse::<f64>()) else {
        return None;
    };
    if degenerate && !matches!(tail[2], ".T." | ".F.") {
        return None;
    }
    if !major.is_finite() || !minor.is_finite() {
        return Some("its radii are no lengths");
    }
    if major <= 0.0 || minor <= 0.0 {
        return Some("its radii are no positive lengths");
    }
    if degenerate && tail[2] == ".F." {
        return Some("it names the inner sheet of a degenerate torus, which is no surface");
    }
    if minor - major > 1e-6 * (major + minor) {
        return Some(
            "its tube is fatter than the radius it runs about, so the surface cuts through itself",
        );
    }
    None
}

/// The error for the faces the reader refuses before the conversion (CamCraftLabs#1656): the
/// first names the face and why, and the rest say how many faces and where.
pub(crate) fn error(refused: &[Refused]) -> String {
    let Some(first) = refused.first() else {
        return "no face of the file can be read".to_string();
    };
    if refused.len() < 2 {
        return first.message.clone();
    }
    let ids: Vec<String> = refused
        .iter()
        .map(|r| format!("face {}", r.number))
        .collect();
    format!(
        "{} ({} faces of the file cannot be read: {})",
        first.message,
        refused.len(),
        ids.join(", ")
    )
}

/// The faces whose surface the reader does not take, and the tori that the STEP library refuses,
/// each with its number, the surface entity and the error to show. Without it such a file fails
/// with a bare lookup error that names neither the face nor the kind, or the library leaves the
/// face out of the part without a word (CamCraftLabs#1656). The number is the place of the face
/// in the file: shell by shell, in the order of each shell. The page numbers the faces in the
/// same way when the STEP library drops none (shell_audit.rs).
pub(crate) fn unread_surfaces(all: &Entities) -> Vec<Refused> {
    let mut out = Vec::new();
    for (id, face) in shell_faces(all).into_iter().enumerate() {
        // ORIENTED_FACE('name', *, #face, .T.) stands for the face that it names.
        let mut face = all.get(face);
        if let Some(f) = face.filter(|f| f.kind == "ORIENTED_FACE") {
            face = refs(f.args).last().and_then(|f| all.get(*f));
        }
        let Some(f) = face.filter(|f| matches!(f.kind, "ADVANCED_FACE" | "FACE_SURFACE")) else {
            continue;
        };
        // ADVANCED_FACE('name', (bounds), #surface, .T.): the last reference is the surface.
        let Some(surface) = refs(f.args).last().and_then(|s| all.get(*s)) else {
            continue;
        };
        let kind = surface.kind;
        if let Some((_, words)) = UNREAD_SURFACES.iter().find(|(k, _)| *k == kind) {
            out.push(Refused {
                number: id,
                entity: surface.id,
                message: format!(
                    "face {id}: {words} ({kind}) is not supported yet; the page reads planes, cylinders, \
                     cones, spheres, tori, B-spline surfaces (rational ones too) and swept surfaces"
                ),
            });
        } else if matches!(kind, "TOROIDAL_SURFACE" | "DEGENERATE_TOROIDAL_SURFACE")
            && let Some(why) = torus_refusal(kind, surface.args)
        {
            out.push(Refused {
                number: id,
                entity: surface.id,
                message: format!(
                    "face {id}: the torus of this face is refused by the STEP library ({why}); \
                     the face is missing from the part"
                ),
            });
        }
    }
    out
}

/// The entity number of each face that the closed shells of the file list, in the order of the page.
pub(crate) fn shell_faces(all: &Entities) -> Vec<u64> {
    let shells = all.list.iter().filter(|e| e.kind == "CLOSED_SHELL");
    let mut shells: Vec<&Entity> = shells.collect();
    shells.sort_by_key(|e| e.id);
    shells.iter().flat_map(|e| refs(e.args)).collect()
}

/// One record `#id=KIND(args);` of the DATA section.
pub(crate) struct Entity<'a> {
    pub id: u64,
    pub kind: &'a str,
    pub args: &'a str,
    /// Where `KIND(args)` stands in the text.
    pub at: Range<usize>,
}

/// The records of the DATA section. A complex entity `#id=(A()B()...)` has no single kind and is left
/// out (no shell, face or surface listed above is written as one).
pub(crate) struct Entities<'a> {
    /// In the order of the text.
    pub list: Vec<Entity<'a>>,
    place: HashMap<u64, usize>,
}

impl<'a> Entities<'a> {
    /// The records of a [`bare`] text.
    pub fn new(bare: &'a str) -> Self {
        let mut at = bare.find(DATA).map_or(bare.len(), |i| i + DATA.len());
        let (mut list, mut place) = (Vec::new(), HashMap::new());
        for record in bare[at..].split(';') {
            let start = at;
            at += record.len() + 1;
            let Some((id, rest)) = record.split_once('=') else {
                continue;
            };
            let id = id.trim().strip_prefix('#').and_then(|n| n.parse().ok());
            let (Some(id), Some(open)) = (id, rest.find('(')) else {
                continue;
            };
            let kind = rest[..open].trim();
            if kind.is_empty() {
                continue;
            }
            let from = start + record.len() - rest.trim_start().len();
            let to = start + record.trim_end().len();
            place.entry(id).or_insert(list.len());
            list.push(Entity {
                id,
                kind,
                args: rest[open..].trim_end(),
                at: from..to,
            });
        }
        Entities { list, place }
    }

    pub fn get(&self, id: u64) -> Option<&Entity<'a>> {
        self.list.get(*self.place.get(&id)?)
    }
}

/// The start of the DATA section.
pub(crate) const DATA: &str = "DATA;";

/// The text with blanks in place of its comments and of what stands in its strings (ISO 10303-21), so
/// that a `;`, a `#7` or a kind there is not taken for one. Each byte keeps its place.
pub(crate) fn bare(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let (mut string, mut comment) = (false, false);
    let mut before = ' ';
    for c in text.chars() {
        let mut hide = string || comment;
        if comment {
            if before == '*' && c == '/' {
                comment = false;
                before = ' ';
                out.push(' ');
                continue;
            }
        } else if c == '\'' {
            // Two marks in a string stand for one: it ends and starts again, with nothing between.
            string = !string;
            hide = false;
        } else if !string && before == '/' && c == '*' {
            comment = true;
            out.pop();
            out.push_str("  ");
            before = ' ';
            continue;
        }
        before = c;
        if hide {
            out.extend(std::iter::repeat_n(' ', c.len_utf8()));
        } else {
            out.push(c);
        }
    }
    out
}

/// The `#n` references of an argument list, in order.
pub(crate) fn refs(args: &str) -> Vec<u64> {
    let digits = args.split('#').skip(1).map(|s| {
        let end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
        s[..end].parse().ok()
    });
    digits.flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_comment_and_a_string_hide_what_stands_in_them() {
        let text = "DATA;\n#1=PLANE /* #2=PLANE('');*/ ('it''s; #9 \u{e9} /*',#3);\n\
                    #2 = CIRCLE('',#4,1.) ;";
        let plain = bare(text);
        assert_eq!(plain.len(), text.len());
        let all = Entities::new(&plain);
        let kinds: Vec<(u64, &str)> = all.list.iter().map(|e| (e.id, e.kind)).collect();
        assert_eq!(kinds, [(1, "PLANE"), (2, "CIRCLE")]);
        assert_eq!(refs(all.list[0].args), [3]);
        assert_eq!(&text[all.list[1].at.clone()], "CIRCLE('',#4,1.)");
        assert!(text[all.list[0].at.clone()].starts_with("PLANE /*"));
        assert!(text[all.list[0].at.clone()].ends_with(",#3)"));
    }
}
