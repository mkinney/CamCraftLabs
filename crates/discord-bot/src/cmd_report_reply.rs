//! The answer of `/report` (CamCraftLabs#105): the grade, the four numbers and the
//! pre-filled report link, kept inside Discord's limit of one message so the link and the
//! warnings are never cut. Our own code; the link parameters are the fields of the report
//! form (NeoTech/Camcraft#5162).

use serde_json::Value;

use crate::cmd_help::form_link;
use crate::cmd_report::{Grade, Machine, ORDER, Report, fixed3, num};
use crate::reply::{ADVICE, MAX_CHARS, Reply, opt_bool, opt_f64, opt_str};

/// Said when the reporter's note made the answer too long for one message: the link is
/// then made without it, and the note goes into the form by hand.
pub const NOTE_LEFT_OUT: &str =
    "Your note did not fit in the link: add it to the Notes field of the form.";

/// Said when the per-row lines were left out so that the link and the warnings fit: the
/// four numbers and their bands are still in the Notes of the link.
pub const ROWS_LEFT_OUT: &str =
    "The four rows did not fit here; they are in the Notes of the filled-in form.";

/// Said in place of both lines above when the rows and the note were both left out: one
/// short line, so that it cannot push the answer back over the limit.
pub const ROWS_AND_NOTE_LEFT_OUT: &str =
    "Rows and note did not fit: rows are in the form's Notes; add your note there.";

/// What one answer is about: the report data, the form's repository, the reporter, the
/// machine, the post and its pinned hash, and the grade.
struct Answer<'a> {
    r: &'a Report,
    repo: &'a str,
    tester: &'a str,
    machine: &'a Machine,
    post_name: &'a str,
    sha: &'a str,
    g: &'a Grade,
}

impl Answer<'_> {
    /// The answer text with `user_note` in the link (an empty note leaves it out);
    /// `left_out` adds the line that says the note was left out; `rows` false replaces
    /// the per-row lines with [`ROWS_LEFT_OUT`]; both together give the one line
    /// [`ROWS_AND_NOTE_LEFT_OUT`].
    fn text(&self, user_note: &str, left_out: bool, rows: bool) -> String {
        let (r, g) = (self.r, self.g);
        let notes = r.notes_text(self.post_name, &self.machine.model, g, user_note);
        let params = r.link_params(
            self.machine,
            self.post_name,
            self.sha,
            g,
            self.tester,
            &notes,
        );
        let fields: Vec<(&str, &str)> = params.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let link = form_link(self.repo, "support-report.yml", &fields);
        let mut text = format!(
            "**{} support test report**: {} on {}, {} program.\n",
            r.part, self.post_name, self.machine.model, g.units
        );
        if !rows {
            text.push_str(if left_out {
                ROWS_AND_NOTE_LEFT_OUT
            } else {
                ROWS_LEFT_OUT
            });
            text.push('\n');
        }
        let shown = if rows { g.results.as_slice() } else { &[] };
        for row in shown {
            let state = if row.in_band {
                "in band".to_string()
            } else {
                format!("OUT of band by {}", num(row.deviation.abs()))
            };
            text.push_str(&format!(
                "- {} {} (nominal {}, +/-{}): {state}\n",
                row.label,
                num(row.value),
                fixed3(row.nominal),
                fixed3(row.band)
            ));
        }
        if !g.out.is_empty() {
            text.push_str(&format!("Out of band: {}.\n", g.out.join(", ")));
        }
        text.push_str(&format!("The bands propose {}.\n", g.tier));
        text.push_str(&format!("Report form, filled in: {link}\n"));
        if left_out && rows {
            text.push_str(NOTE_LEFT_OUT);
            text.push('\n');
        }
        text.push_str(&format!(
            "Fill the NC software version, tick the box and submit. A person accepts each \
             report (`support/intake.py`, in a pull request).\n\
             A tier is not a safety certificate. Do not write an e-mail address or a phone \
             number in it.\n{ADVICE}"
        ));
        text
    }
}

/// `/report <post> <machine> <x> <y> <bore> <depth> [notes] [units]`.
pub fn run(r: &Report, repo: &str, tester: &str, options: &[Value]) -> Reply {
    let public = opt_bool(options, "post_to_channel");
    let (Some(post), Some(machine)) = (opt_str(options, "post"), opt_str(options, "machine"))
    else {
        return Reply::new(
            "Pick the post and the machine from the lists, and give the four measured numbers.",
        )
        .visible(public);
    };
    let Some((post_name, sha)) = r.find_post(post) else {
        return Reply::new(format!(
            "No post named `{post}`. Pick one from the list that appears while you type."
        ))
        .visible(public);
    };
    let Some(machine) = r.find_machine(machine) else {
        return Reply::new(format!(
            "`{machine}` is not a machine on the list. Pick one from the list that appears \
             while you type; for a machine not on the list, file the full form instead."
        ))
        .visible(public);
    };
    let values: Vec<f64> = ["x", "y", "bore", "depth"]
        .iter()
        .filter_map(|name| opt_f64(options, name))
        .collect();
    if values.len() != ORDER.len() {
        return Reply::new(
            "Give the four measured numbers: x (length), y (width), bore (diameter) and depth.",
        )
        .visible(public);
    }
    let units = match r.units(&values, opt_str(options, "units")) {
        Ok(u) => u,
        Err(e) => return Reply::new(e).visible(public),
    };
    let g = r.grade(&values, &units);
    let answer = Answer {
        r,
        repo,
        tester,
        machine,
        post_name,
        sha,
        g: &g,
    };
    let note = opt_str(options, "notes").unwrap_or("");
    let has_note = !note.trim().is_empty();
    let fits = |t: &String| t.chars().count() <= MAX_CHARS;
    let mut text = answer.text(note, false, true);
    // A note percent-encoded into the one-line link can push the answer past the limit,
    // and a cut there would drop the whole link line: then the link goes without the note.
    if !fits(&text) && has_note {
        text = answer.text("", true, true);
    }
    // Long machine and post names with long numbers can still be too long, and a cut
    // would drop the warnings: then the per-row lines go (the link's Notes keep them).
    if !fits(&text) {
        text = answer.text("", has_note, false);
    }
    Reply::new(text).visible(public)
}
