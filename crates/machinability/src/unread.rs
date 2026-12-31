//! The faces that the reader could not read (MACH-FACE-UNREAD, CamCraftLabs#1630): one such face does
//! not take the rating of the whole part away. Its stand-in only closes the part for the rays of the
//! other checks, so what they say about it is left out, and the finding says that it is not checked.
//! Provenance: our own code.

use crate::brep::{Brep, UNREAD};
use crate::rules::{Hit, HitSpec, Rules, hit};
use crate::text::{face_near, tr};

pub const RULE: &str = "MACH-FACE-UNREAD";

/// Leaves out what the checks say about the stand-ins, and adds one finding for each, without
/// points: a face that nobody looked at is no fault of the part.
pub fn settle(rules: &Rules, brep: &Brep, hits: &mut Vec<Hit>) {
    let is_unread = |f: &usize| brep.faces.get(*f).is_some_and(|f| f.kind == UNREAD);
    hits.retain(|h| !h.faces.iter().any(is_unread));
    for f in brep.faces.iter().filter(|f| f.kind == UNREAD) {
        let at = brep.centre(f);
        let mut h = hit(
            rules,
            HitSpec {
                rule: RULE,
                severity: None,
                what: tr!("unread.what", face = f.id),
                detail: face_near(f.id, &crate::rules::p3(at)),
                measure: None,
                extra: String::new(),
                faces: vec![f.id],
                at,
            },
        );
        h.points = Some(0.0);
        hits.push(h);
    }
}
