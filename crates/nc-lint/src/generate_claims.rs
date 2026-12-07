//! `claims` rules of the rule generator (CamCraftLabs#8): the claim object is free
//! text (`alarm_if`, `same_block`, `limit`), so the spec states the check and the
//! generator cites the claims it rests on. A missing or unverified claim is an
//! error, and the drift test watches each claim afterwards.

use ncfacts::{Fact, Verified};

use crate::generate_spec::SpecRule;
use crate::rules::FactRef;

/// The check lines, the fact sentence and the claim references of a `claims` rule.
pub fn shape(
    r: &SpecRule,
    control: &str,
    facts: &[Fact],
) -> Result<(Vec<String>, String, Vec<FactRef>), String> {
    let check = r
        .check
        .as_ref()
        .ok_or_else(|| format!("rule {}: a `claims` rule needs a `check` table", r.id))?;
    if r.claims.is_empty() {
        return Err(format!(
            "rule {}: a `claims` rule needs at least one claim",
            r.id
        ));
    }
    let mut refs = Vec::new();
    let mut said = Vec::new();
    for c in &r.claims {
        let f = facts
            .iter()
            .find(|f| {
                f.control == control
                    && f.subject == c.subject
                    && f.qualifier == c.qualifier
                    && f.predicate == c.predicate
                    && f.object == c.object
                    && f.pdf_page == c.page
                    && f.verified == Verified::Yes
            })
            .ok_or_else(|| {
                format!(
                    "rule {}: no verified claim {}/{}/{} = `{}` on page {}",
                    r.id, control, c.subject, c.predicate, c.object, c.page
                )
            })?;
        refs.push(FactRef {
            subject: f.subject.clone(),
            qualifier: f.qualifier.clone(),
            predicate: f.predicate.clone(),
            object: f.object.clone(),
            page: f.pdf_page,
        });
        said.push(format!("{} {}: {}", f.subject, f.predicate, f.object));
    }
    if !refs.iter().any(|x| x.page == r.page) {
        return Err(format!("rule {}: no claim on page {}", r.id, r.page));
    }
    // `kind` first, then the other keys in key order.
    let mut lines = Vec::new();
    if let Some(k) = check.get("kind") {
        lines.push(format!("kind = {k}"));
    }
    for (k, v) in check.iter().filter(|(k, _)| k.as_str() != "kind") {
        lines.push(format!("{k} = {v}"));
    }
    let sentence = format!(
        "Check of the spec, from verified ncfacts claims ({control} p.{}): {}.",
        r.page,
        said.join("; ")
    );
    Ok((lines, sentence, refs))
}
