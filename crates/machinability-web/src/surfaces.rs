//! The kinds of the STEP face surfaces (ISO 10303-42 entity names), in the words of the reader's
//! messages, and the check that names a surface kind the reader does not take yet
//! (CamCraftLabs#258). Provenance: our own code; the entity names are those of ISO 10303-42.

use monstertruck_io::step::load::step_geometry::{ElementarySurface, Surface, SweepSurface};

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

/// The faces (numbered as the page numbers faces: shell by shell, in the order of each
/// shell) whose surface is a kind that the reader does not take, each with the error to show. Without
/// it such a file fails with a bare lookup error that names neither the face nor the kind.
pub fn unread_surfaces(text: &str) -> Vec<(usize, String)> {
    let entities = entity_table(text);
    let kind_of = |id: &str| {
        entities
            .iter()
            .find(|(i, _, _)| *i == id)
            .map(|(_, k, a)| (*k, *a))
    };
    let mut shells: Vec<(u64, &str)> = entities
        .iter()
        .filter(|(_, k, _)| *k == "CLOSED_SHELL")
        .filter_map(|(i, _, a)| Some((i.parse().ok()?, *a)))
        .collect();
    shells.sort_unstable_by_key(|(i, _)| *i);
    let mut n = 0;
    let mut out = Vec::new();
    for (_, args) in shells {
        for face in refs(args) {
            let Some(("ADVANCED_FACE" | "FACE_SURFACE", fargs)) = kind_of(face) else {
                continue;
            };
            let id = n;
            n += 1;
            // ADVANCED_FACE('name', (bounds), #surface, .T.): the last reference is the surface.
            let Some((sk, _)) = refs(fargs).last().and_then(|s| kind_of(s)) else {
                continue;
            };
            if let Some((_, words)) = UNREAD_SURFACES.iter().find(|(k, _)| *k == sk) {
                let e = format!(
                    "face {id}: {words} ({sk}) is not supported yet; the page reads planes, cylinders, \
                     cones, spheres, tori, B-spline surfaces (rational ones too) and swept surfaces"
                );
                out.push((id, e));
            }
        }
    }
    out
}

/// The `#id=KIND(args);` records of the DATA section as (id, kind, args). A complex entity
/// `#id=(A()B()...)` has no single kind and is left out (no shell, face or surface listed
/// above is written as one).
pub(crate) fn entity_table(text: &str) -> Vec<(&str, &str, &str)> {
    let data = text.split_once("DATA;").map_or("", |(_, d)| d);
    data.split(';')
        .filter_map(|rec| {
            let (id, rest) = rec.trim().split_once('=')?;
            let id = id.trim().strip_prefix('#')?;
            let rest = rest.trim();
            let open = rest.find('(')?;
            let kind = rest[..open].trim();
            (!kind.is_empty()).then_some((id, kind, &rest[open..]))
        })
        .collect()
}

/// The `#n` references of an argument list, in order, without the `#`.
pub(crate) fn refs(args: &str) -> Vec<&str> {
    args.match_indices('#')
        .map(|(at, _)| {
            let digits = &args[at + 1..];
            let end = digits
                .find(|c: char| !c.is_ascii_digit())
                .unwrap_or(digits.len());
            &digits[..end]
        })
        .filter(|d| !d.is_empty())
        .collect()
}
