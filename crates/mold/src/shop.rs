//! One mold check as a shop report (CamCraftLabs#574): the part, the process, material, pull,
//! parting plane and wall, the rating, and each finding with its faces and fix.
//! Provenance: our own code (the layout is the `findings` crate's).

use crate::Check;
use crate::catalog::{f2, t, tr, without_step};
use findings::ShopReport;

/// The process of the check: the casting process, else injection.
pub fn process(c: &Check) -> String {
    c.cast
        .as_ref()
        .map_or_else(|| "injection".to_string(), |f| f.process.clone())
}

/// The faces of each finding as `face <k>` (the check's own face numbers), for a caller that has
/// no names from the CAD program (the command line).
pub fn face_numbers(c: &Check) -> Vec<Vec<String>> {
    c.report
        .findings
        .iter()
        .enumerate()
        .map(|(n, f)| {
            c.marks
                .get(n)
                .filter(|m| m.rule_id == f.rule_id)
                .map(|m| m.faces.iter().map(|k| tr!("report.face", id = k)).collect())
                .unwrap_or_default()
        })
        .collect()
}

/// The nominal wall of the check in words: `2.00 mm`, or that it was not measured.
pub fn wall(c: &Check) -> String {
    c.nominal_wall.map_or_else(
        || t("report.wall.none").into(),
        |x| tr!("report.mm", x = f2(x)),
    )
}

/// The report of `c`; `faces[n]` names the faces of finding `n`. The part is the file name of
/// the check without its folder: a report goes to a shop, the folder does not.
pub fn report(c: &Check, faces: &[Vec<String>]) -> ShopReport {
    let settings = [
        ("report.process", process(c)),
        ("report.material", c.material.clone()),
        ("report.pull", c.pull_label.clone()),
        ("report.parting", tr!("report.mm", x = f2(c.parting))),
        ("report.wall", wall(c)),
    ];
    let settings = settings
        .map(|(id, value)| (t(id).to_string(), value))
        .into();
    let mut r = ShopReport::new(
        t("report.title"),
        &findings::part_name(&c.file),
        &c.rating.text,
        settings,
        &c.report.findings,
        faces,
    );
    for i in &mut r.items {
        i.fix = for_people(&i.fix);
    }
    r
}

/// A draft fix ends with the SolidCraft step's JSON, which is for a script or an agent (the
/// panel cuts it off too); a shop reads the sentence before it.
fn for_people(fix: &str) -> String {
    let sentence = without_step(fix);
    if sentence == fix {
        return fix.to_string();
    }
    format!("{}.", sentence.trim_end_matches('.'))
}
