//! What the stretch of one neck is compared with (CamCraftLabs#961): the elongation at break of
//! the silicone, or of a face coat and of its backing, which stretch together, and the maker's
//! stress at 100 % stretch. That stress is one point of the curve: it is named only for a stretch
//! of at most 100 %, as a value that the stress stays under, and it is never scaled.
//! Provenance: our own comparison; the values are the maker's (data/mold/materials.json), and
//! docs/decisions/961-silicone-grade-data.md says what is not worked out from them.

use crate::catalog::{f1, f2, t, tr};
use crate::stretch::{Neck, Silicone, StretchSettings};
use findings::Severity;

/// One psi in MPa.
pub const PSI_TO_MPA: f64 = 0.00689476;
/// The stretch that the maker's stress belongs to, per cent.
const COVERED_PCT: f64 = 100.0;
/// A stretch under this is written as 0.0 %, and one this close to 100 % as 100.0 %.
const SHOWN_PCT: f64 = 0.05;

/// The layer on the part and the one behind it. A backing alone is the one silicone of the mold.
fn layers(s: &StretchSettings) -> (Option<&Silicone>, Option<&Silicone>) {
    match (&s.silicone, &s.backing) {
        (None, alone) => (alone.as_ref(), None),
        (face, backing) => (face.as_ref(), backing.as_ref()),
    }
}

/// True for a neck that holds the silicone and asks for no stretch.
pub fn no_stretch(n: &Neck) -> bool {
    n.stretch_pct < SHOWN_PCT
}

/// The elongation at break of a layer, when it is a length to compare with.
fn breaks(k: &Silicone) -> Option<f64> {
    k.elongation_pct.filter(|e| e.is_finite() && *e > 0.0)
}

fn at_covered(pct: f64) -> bool {
    (pct - COVERED_PCT).abs() < SHOWN_PCT
}

/// The maker's stress at 100 % stretch, when the stretch is at most that: the stress there is at
/// or under it, as long as it rises with the stretch.
fn stress_under(k: Option<&Silicone>, pct: f64) -> Option<f64> {
    let covered = pct < COVERED_PCT || at_covered(pct);
    k?.modulus_100_psi.filter(|_| covered)
}

/// Writes the stress of each layer to the neck.
pub fn stress(n: &mut Neck, s: &StretchSettings) {
    let (face, backing) = layers(s);
    n.stress_under_psi = stress_under(face, n.stretch_pct);
    n.backing_stress_under_psi = stress_under(backing, n.stretch_pct);
}

/// At or over the elongation at break of either layer the mold tears when it comes straight off.
pub fn severity(n: &Neck, s: &StretchSettings) -> Severity {
    let (face, backing) = layers(s);
    let tears = |k: Option<&Silicone>| k.and_then(breaks).is_some_and(|e| n.stretch_pct >= e);
    if tears(face) || tears(backing) {
        Severity::WillFail
    } else {
        Severity::Note
    }
}

fn source(text: &str) -> &str {
    if text.trim().is_empty() {
        t("stretch.source.none")
    } else {
        text
    }
}

/// One layer beside the stretch: its elongation at break and the share of it that the stretch is.
fn compared(k: &Silicone, pct: f64, missing: &'static str) -> String {
    let Some(e) = breaks(k) else {
        return tr!(missing, silicone = k.name);
    };
    let id = if pct >= e {
        "stretch.limit.over"
    } else {
        "stretch.limit"
    };
    tr!(
        id,
        pct = f1(e),
        silicone = k.name,
        source = source(&k.source),
        share = f1(100.0 * pct / e)
    )
}

/// What the stretch of the neck is compared with.
pub fn limit(n: &Neck, s: &StretchSettings) -> String {
    let pct = n.stretch_pct;
    let (face, backing) = match layers(s) {
        (None, _) => return t("stretch.limit.none").into(),
        (Some(k), None) => return compared(k, pct, "stretch.limit.missing"),
        (Some(face), Some(backing)) => (face, backing),
    };
    let sets = match (breaks(face), breaks(backing)) {
        (Some(a), Some(b)) if a < b => "stretch.sets.face",
        (Some(a), Some(b)) if b < a => "stretch.sets.backing",
        (Some(_), Some(_)) => "stretch.sets.same",
        _ => "stretch.sets.unknown",
    };
    tr!(
        "stretch.limit.layers",
        face = compared(face, pct, "stretch.limit.missing"),
        backing = compared(backing, pct, "stretch.limit.missing.backing"),
        sets = t(sets)
    )
}

/// The sentence on the stress of one layer, when its maker gives the stress at 100 % stretch.
fn stress_note(k: &Silicone, name: &str, pct: f64) -> Option<String> {
    let psi = k.modulus_100_psi?;
    let id = if at_covered(pct) {
        "stretch.stress.at"
    } else if pct < COVERED_PCT {
        "stretch.stress.under"
    } else {
        "stretch.stress.beyond"
    };
    Some(tr!(
        id,
        silicone = name,
        psi = f1(psi),
        mpa = f2(psi * PSI_TO_MPA),
        source = source(&k.modulus_source),
        pct = f1(pct)
    ))
}

/// The sentences on the stress, one for each layer with a value. A neck that asks for no stretch
/// has none.
pub fn stress_notes(n: &Neck, s: &StretchSettings) -> String {
    if no_stretch(n) {
        return String::new();
    }
    let notes = match layers(s) {
        (Some(k), None) => vec![stress_note(k, &k.name, n.stretch_pct)],
        (Some(face), Some(backing)) => vec![
            stress_note(
                face,
                &tr!("stretch.layer.face", silicone = face.name),
                n.stretch_pct,
            ),
            stress_note(
                backing,
                &tr!("stretch.layer.backing", silicone = backing.name),
                n.stretch_pct,
            ),
        ],
        _ => Vec::new(),
    };
    let notes: Vec<String> = notes.into_iter().flatten().collect();
    notes.join(" ")
}
