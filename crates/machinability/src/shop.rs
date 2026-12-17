//! One rating as a shop report (CamCraftLabs#574): the part, the material, tool radius,
//! coolant and setups, the score and verdict, and each finding with its faces and fix.
//! Provenance: our own code (the layout is the `findings` crate's).

use crate::Analysis;
use findings::ShopReport;

/// The faces of each finding as `face <k>` (the analysis's own face numbers), for a caller that
/// has no names from the CAD program (the command line).
pub fn face_numbers(a: &Analysis) -> Vec<Vec<String>> {
    a.report
        .findings
        .iter()
        .enumerate()
        .map(|(n, f)| {
            a.marks
                .get(n)
                .filter(|m| m.rule_id == f.rule_id)
                .map(|m| m.faces.iter().map(|k| format!("face {k}")).collect())
                .unwrap_or_default()
        })
        .collect()
}

/// The report of `a`; `faces[n]` names the faces of finding `n`. The part is the file name
/// without its folder: a report goes to a shop, the folder does not.
pub fn report(a: &Analysis, faces: &[Vec<String>]) -> ShopReport {
    let verdict = format!(
        "Score {:.0} of 100 ({}): {}.",
        a.score, a.verdict, a.problems
    );
    let settings = vec![
        ("Material".to_string(), a.material.clone()),
        (
            "Smallest tool radius".to_string(),
            format!("{:.2} mm", a.tool_min_radius),
        ),
        ("Coolant".to_string(), a.coolant.label().to_string()),
        ("Setups".to_string(), a.setups_text.clone()),
    ];
    ShopReport::new(
        "Machinability",
        &findings::part_name(&a.file),
        &verdict,
        settings,
        &a.report.findings,
        faces,
    )
}
