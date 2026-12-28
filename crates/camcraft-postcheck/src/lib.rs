//! camcraft-postcheck: checks a posted G-code program against cited facts of its control
//! (ncfacts data): modal groups, G codes that the control does not have, M codes in a block, canned cycles, state before motion, tool change,
//! spindle, arcs, feed, dwell and offset words, required I/O words, probe moves, G53 moves, cutter compensation,
//! codes in a G68 rotation, tool numbers, O-word structure, parameters, the end of the program, and soft limits from the user's machine limits. Original design over
//! RS-274/NGC (NIST IR 6556), ISO 6983 and the controls' manuals as cited in ncfacts; no
//! third-party code.
//!
//! API: [`Binding::builtin`] (or [`Binding::from_json`]), optional [`Limits`], then [`check`],
//! which returns a [`Report`]. [`verify`] confirms that every fact a binding cites is in an
//! ncfacts data set, with the same key, object, source and page.

mod arc;
mod arc_checks;
mod axis_word;
pub mod binding;
mod block_words;
mod blocks;
mod builtin;
mod call_depth;
mod comp;
mod cycle;
mod cycle_words;
mod flow;
mod frame;
mod g_codes;
mod io_words;
pub mod known;
pub mod limits;
mod m_words;
mod machine_move;
mod o_words;
mod offset_number;
mod params;
mod probe;
mod program_end;
pub mod report;
mod rotation;
mod rule;
mod run;
mod saved;
mod skip;
pub mod state;
mod steps;
mod tool_number;
mod transform;
mod travel;
mod unread;
pub mod words;

pub use camcraft_nclint::token::lines;

pub use binding::{Binding, FactRef, Item, Rule, Severity, Switch};
pub use block_words::WordForm;
pub use g_codes::GCodeSet;
pub use limits::{Limits, Tools};
pub use m_words::MWordLimit;
pub use o_words::{OFault, OForm, OKey};
pub use params::ParamForm;
pub use program_end::EndForm;
pub use report::{Category, Checked, Cite, Coverage, Finding, Report};
pub use tool_number::{TableUse, ToolWord, Zero};

use camcraft_ncfacts::{FactSet, Query};

/// An error of the checker's inputs (never of the program under check: that gives findings).
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("binding: {0}")]
    Binding(String),
    #[error("unknown control: {0}")]
    UnknownControl(String),
    #[error("machine limits: {0}")]
    Limits(String),
}

/// Checks `program` (the text of a posted program) with the rules of `binding` and, when given,
/// the machine `limits`.
pub fn check(program: &str, binding: &Binding, limits: Option<&Limits>) -> Result<Report, Error> {
    if let Some(limits) = limits {
        limits.validate()?;
    }
    let blocks = blocks::read(program, binding.semicolon_ends_block.is_some());
    let mut cx = run::Ctx::new(binding, limits, flow::Jumps::of(&blocks))?;
    cx.state.transforms = transform::Transforms::of(&blocks);
    cx.state.frame = frame::JobFrame::of(&blocks);
    if camcraft_nclint::unread::lone_return(program) {
        cx.report.skip(1, camcraft_nclint::unread::LINE_ENDS);
    }
    // Before the walk: the report keeps only the first lines that are not checked.
    o_words::check(&mut cx, &blocks);
    params::check(&mut cx, &blocks);
    for b in &blocks {
        if !cx.unreadable(b) {
            cx.block(b);
        }
    }
    program_end::check(&mut cx, &blocks);
    travel::finish(&mut cx);
    let mut report = cx.report;
    report.findings.sort_by_key(|f| f.line);
    Ok(report)
}

/// The problems of a binding against a fact set: a cited fact that is not in the data (key,
/// object, source and page must all match one fact of the control), and a modal-group code
/// with no `in_modal_group` fact naming that group. Empty when the binding is sound.
pub fn verify(binding: &Binding, facts: &FactSet) -> Vec<String> {
    let in_data = |f: &FactRef| {
        let q = Query::new()
            .control(&binding.control)
            .subject(&f.subject)
            .qualifier(&f.qualifier)
            .predicate(&f.predicate)
            .object(&f.object);
        facts
            .query(&q)
            .any(|x| x.subject == f.subject && x.source == f.source && x.pdf_page == f.page)
    };
    let mut problems: Vec<String> = binding
        .behaviour_facts()
        .filter(|f| !in_data(f))
        .map(|f| format!("control behaviour: fact not in the data: {f}"))
        .collect();
    for (n, rule) in binding.rules.iter().enumerate() {
        let f = rule.fact();
        if !in_data(f) {
            problems.push(format!(
                "rule {} ({:?}): fact not in the data: {f}",
                n + 1,
                rule.category()
            ));
        }
        if let Rule::GCodes { set, .. } = rule {
            for code in set.listed() {
                let named = |x: &camcraft_ncfacts::Fact| {
                    x.control == binding.control && names(&x.subject, code)
                };
                if !facts.iter().any(named) {
                    problems.push(format!(
                        "rule {}: {code} has no fact for {}",
                        n + 1,
                        binding.control
                    ));
                }
            }
        }
        if let Rule::Parameters { form, .. } = rule {
            for name in form.not_read_only(&binding.control, facts) {
                problems.push(format!(
                    "rule {}: no fact says that {name} is read-only",
                    n + 1
                ));
            }
        }
        if let Rule::ModalGroup { group, codes, .. } = rule {
            for code in codes {
                let q = Query::new()
                    .control(&binding.control)
                    .subject(code)
                    .predicate("in_modal_group")
                    .object(group);
                if facts.query(&q).next().is_none() {
                    problems.push(format!(
                        "rule {} : {code} has no in_modal_group fact \"{group}\" for {}",
                        n + 1,
                        binding.control
                    ));
                }
            }
        }
    }
    problems
}

/// Whether the subject of a fact is this code, alone or with a word (`G10 L2`), also `G08` for `G8`.
fn names(subject: &str, code: &str) -> bool {
    let first = subject.split(' ').next().unwrap_or_default();
    let parse = camcraft_nclint::token::parse_code;
    matches!((parse(first), parse(code)), (Ok(a), Ok(b)) if a == b)
}
