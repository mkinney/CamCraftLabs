//! One rating as a shop report (CamCraftLabs#574): the part, the material, tool radius,
//! coolant and setups, the score and verdict, the tap of each thread that has a finding, and each
//! finding with its faces and fix.
//! Provenance: our own code (the layout is the `findings` crate's).

use crate::Analysis;
use crate::text::{f0, f2, sentences, tr};
use findings::{Finding, ShopReport};

/// The ways to hold each setup as one bullet each (CamCraftLabs#1084); a setup with no way gets the
/// line of the plan, which names what is missing (a larger vise, a face to sit on).
fn hold_bullets(a: &Analysis) -> Vec<String> {
    a.setup_plan
        .iter()
        .zip(&a.hold_ways)
        .zip(&a.setup_hints)
        .flat_map(|((p, ways), hints)| {
            let ways = crate::holdways::lines_or_plan(p, ways);
            let ways = tr!("holdways.bullet", side = &p.side, ways = ways);
            // A report on paper opens nothing: it has every hint (CamCraftLabs#1290).
            let hints = crate::hints::line(hints, None);
            let hints = hints.map(|h| tr!("hints.panel", side = &p.side, line = h));
            std::iter::once(ways).chain(hints)
        })
        .collect()
}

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
                .map(|m| m.faces.iter().map(|k| tr!("shop.face", face = k)).collect())
                .unwrap_or_default()
        })
        .collect()
}

/// The score, the verdict and the count of the problems, as the report says them.
pub fn verdict(a: &Analysis) -> String {
    if a.unread.is_empty() {
        tr!(
            "shop.verdict",
            score = f0(a.score),
            verdict = a.verdict,
            problems = a.problems
        )
    } else {
        let verdict = crate::groups::capital(&a.verdict);
        format!("{verdict}: {}{}", a.problems, crate::text::full_stop())
    }
}

/// The report of `a`; `faces[n]` names the faces of finding `n`. The part is the file name
/// without its folder: a report goes to a shop, the folder does not.
pub fn report(a: &Analysis, faces: &[Vec<String>]) -> ShopReport {
    let verdict = verdict(a);
    // How to rotate the part comes first (CamCraftLabs#1642).
    let verdict = match &a.rotate {
        Some(rotate) => sentences(&[rotate.text.clone(), verdict]),
        None => verdict,
    };
    // Without the findings that go away when it is rotated: they are one line under the list's heading.
    let listed: Vec<usize> = (0..a.report.findings.len())
        .filter(|i| a.is_listed(*i))
        .collect();
    let found: Vec<Finding> = listed
        .iter()
        .filter_map(|i| a.report.findings.get(*i).cloned())
        .collect();
    let own: Vec<Vec<String>> = listed
        .iter()
        .map(|i| faces.get(*i).cloned().unwrap_or_default())
        .collect();
    let faces = &own[..];
    let settings = vec![
        (tr!("shop.material"), a.material.clone()),
        (
            tr!("shop.radius"),
            tr!("shop.mm", radius = f2(a.tool_min_radius)),
        ),
        (tr!("shop.coolant"), a.coolant.label().to_string()),
        (tr!("shop.setups"), a.setups_text.clone()),
    ];
    let mut report = ShopReport::new(
        &tr!("shop.title"),
        &findings::part_name(&a.file),
        &verdict,
        settings,
        &found,
        faces,
    );
    let ways: Vec<String> = a.other_ways.iter().map(|w| w.text()).collect();
    if !ways.is_empty() {
        report.add_section(&tr!("way.heading"), ways);
    }
    let hold = hold_bullets(a);
    if !hold.is_empty() {
        report.add_section(&tr!("shop.hold"), hold);
    }
    // The tap by the kind of the hole (CamCraftLabs#1288): the list of findings has no room for it.
    // The rules were read for the rating, so they load here too.
    let taps = crate::rules::rules()
        .map(|r| crate::tapstyle::lines(&r, &found, faces))
        .unwrap_or_default();
    if !taps.is_empty() {
        report.add_section(&tr!("shop.taps"), taps);
    }
    if let Some(line) = a.rotate.as_ref().and_then(|t| t.gone_text.clone()) {
        report.add_section(&tr!("sideup.heading"), vec![line]);
    }
    // What the file cannot say (CamCraftLabs#1293) comes last: the findings are first.
    if !a.questions.is_empty() {
        let all = a.questions.iter().map(|q| q.text.clone()).collect();
        report.add_closing(&tr!("shop.questions"), all);
    }
    report
}
