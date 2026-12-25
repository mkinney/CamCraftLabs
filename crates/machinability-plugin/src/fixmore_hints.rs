//! What the hole and radius buttons do on each finding of a rating (CamCraftLabs#312), for the
//! panel's fix area when a row is clicked (list::chosen): each fix of the finding's rule with what
//! it would do, or why it cannot here. A rule with no automatic fix (MACH-THIN-WALL,
//! MACH-UNDERCUT, MACH-TRAVEL, ...) shows its suggested changes there instead (list.rs).
//! Split from fixmore.rs.
//! Provenance: our own code.

use crate::list::FixLines;
use machinability::holefix;
use machinability::text::full_stop;

/// The longest line, in bytes.
pub const LINE_BYTES: usize = 300;

/// The fix lines of each finding that has hole or radius fixes; `offers` are
/// [`holefix::offers`] of the rated part.
pub fn fix_lines(offers: &[holefix::Offer]) -> Vec<FixLines> {
    let mut out: Vec<FixLines> = Vec::new();
    for o in offers {
        let line = if o.ok {
            format!("{}: {}{}", o.title, o.text, full_stop())
        } else {
            crate::text::tf("fix.not_here", &[("fix", &o.title), ("why", &o.text)])
        };
        let line = crate::fix::clip(&line, LINE_BYTES);
        match out.iter_mut().find(|f| f.finding == o.finding) {
            Some(f) => f.lines.push(line),
            None => out.push(FixLines {
                finding: o.finding,
                lines: vec![line],
                first: o.first,
            }),
        }
    }
    out
}
