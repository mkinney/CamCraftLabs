//! Rule generator (CamCraftLabs#8): writes nc-lint rule TOML from verified ncfacts
//! claims (our own data format, docs/ncfacts.md), through a per-control spec.
//! The predicate-to-rule-kind mapping is public design of ours; no vendor code.

use std::collections::BTreeSet;
use std::path::Path;

use ncfacts::Fact;

pub use crate::generate_spec::{Spec, SpecClaim, SpecRule};
use crate::rules::{FactRef, RuleSet};
use crate::token::parse_code;

fn q(s: &str) -> String {
    toml::Value::String(s.to_string()).to_string()
}

fn list(items: &[String]) -> String {
    let v: Vec<String> = items.iter().map(|s| q(s)).collect();
    format!("[{}]", v.join(", "))
}

/// Sort key of a code such as `G01` or `G43.4`.
fn code_key(s: &str) -> (char, i64) {
    parse_code(s).unwrap_or(('?', 0))
}

/// The claims of one control and predicate that a rule may rest on. Every trust
/// level counts (CamCraftLabs#2 v1): each names a check the claim passed.
fn verified<'a>(facts: &'a [Fact], control: &str, predicate: &str) -> Vec<&'a Fact> {
    facts
        .iter()
        .filter(|f| f.control == control && f.predicate == predicate && f.trust.is_verified())
        .collect()
}

fn fact_ref(f: &Fact) -> FactRef {
    FactRef {
        subject: f.subject.clone(),
        qualifier: f.qualifier.clone(),
        predicate: f.predicate.clone(),
        object: f.object.clone(),
        page: f.pdf_page,
    }
}

fn is_word(s: &str) -> bool {
    s.len() == 1 && s.chars().all(|c| c.is_ascii_uppercase())
}

/// The check keys (TOML lines), the fact sentence and the facts of one spec rule.
fn shape(
    r: &SpecRule,
    control: &str,
    skip_qualifiers: &[String],
    facts: &[Fact],
) -> Result<(Vec<String>, String, Vec<FactRef>), String> {
    let mut all = verified(facts, control, &r.predicate);
    all.retain(|f| {
        !skip_qualifiers
            .iter()
            .any(|p| f.qualifier.starts_with(p.as_str()))
    });
    let mut refs = Vec::new();
    let mut lines = Vec::new();
    let sentence = match r.predicate.as_str() {
        "claims" => return crate::generate_claims::shape(r, control, facts),
        "requires_word" => {
            let mut letters: Vec<String> = Vec::new();
            for subject in &r.subjects {
                for f in all
                    .iter()
                    .filter(|f| &f.subject == subject && is_word(&f.object))
                    .filter(|f| r.words.is_empty() || r.words.contains(&f.object))
                {
                    refs.push(fact_ref(f));
                    if f.pdf_page == r.page && !letters.contains(&f.object) {
                        letters.push(f.object.clone());
                    }
                }
            }
            if letters.is_empty() {
                return Err(format!(
                    "rule {}: no verified requires_word fact on page {} for {:?}",
                    r.id, r.page, r.subjects
                ));
            }
            lines.push("kind = \"requires_word\"".to_string());
            lines.push(format!("triggers = {}", list(&r.subjects)));
            if let Some(w) = &r.when {
                lines.push(format!("when = {}", q(w)));
            }
            lines.push(format!("any_of = {}", list(&letters)));
            if let Some(s) = &r.scope {
                lines.push(format!("scope = {}", q(s)));
            }
            if r.nonzero {
                lines.push("nonzero = true".to_string());
            }
            if r.positive {
                lines.push("positive = true".to_string());
            }
            format!(
                "{} needs the word {} (verified ncfacts claim, {control} p.{}).",
                r.subjects.join("/"),
                letters.join(" or "),
                r.page
            )
        }
        "needs_decimal_point" => {
            for subject in &r.subjects {
                let hit: Vec<_> = all
                    .iter()
                    .filter(|f| {
                        &f.subject == subject && f.object.starts_with("yes") && is_word(&f.subject)
                    })
                    .collect();
                if !hit.iter().any(|f| f.pdf_page == r.page) {
                    return Err(format!(
                        "rule {}: no verified needs_decimal_point fact on page {} for {subject}",
                        r.id, r.page
                    ));
                }
                refs.extend(hit.into_iter().map(|f| fact_ref(f)));
            }
            lines.push("kind = \"decimal_point\"".to_string());
            lines.push(format!("words = {}", list(&r.subjects)));
            format!(
                "A whole value of {} needs a decimal point (verified ncfacts claim, {control} p.{}).",
                r.subjects.join(", "),
                r.page
            )
        }
        "in_modal_group" => {
            let mut groups = Vec::new();
            // With `same_source`, only the claims of the manual of the cited page count.
            let src = all
                .iter()
                .find(|f| f.pdf_page == r.page && r.groups.contains(&f.object))
                .map(|f| f.source.clone());
            for g in &r.groups {
                let mut codes: Vec<&Fact> = all
                    .iter()
                    .copied()
                    .filter(|f| {
                        (!r.same_source || Some(&f.source) == src.as_ref())
                            && &f.object == g
                            && !r.exclude.contains(&f.subject)
                            && f.subject.starts_with('G')
                            && parse_code(&f.subject).is_ok()
                    })
                    .collect();
                codes.sort_by_key(|f| (code_key(&f.subject), f.pdf_page));
                let names: BTreeSet<&str> = codes.iter().map(|f| f.subject.as_str()).collect();
                if names.len() < 2 {
                    return Err(format!(
                        "rule {}: modal group {g} has fewer than two verified codes",
                        r.id
                    ));
                }
                let mut seen = BTreeSet::new();
                let members: Vec<String> = codes
                    .iter()
                    .filter(|f| seen.insert(f.subject.clone()))
                    .map(|f| f.subject.clone())
                    .collect();
                refs.extend(codes.iter().map(|f| fact_ref(f)));
                groups.push(members);
            }
            if !refs.iter().any(|x| x.page == r.page) {
                return Err(format!(
                    "rule {}: no modal group claim on page {}",
                    r.id, r.page
                ));
            }
            lines.push("kind = \"same_group\"".to_string());
            let rows: Vec<String> = groups.iter().map(|g| format!("  {},", list(g))).collect();
            lines.push(format!("groups = [\n{}\n]", rows.join("\n")));
            format!(
                "G codes of one modal group (groups {}) must not share a block (verified ncfacts claims, {control} p.{}).",
                r.groups.join(", "),
                r.page
            )
        }
        other => {
            return Err(format!(
                "rule {}: no rule kind is mapped to predicate `{other}`",
                r.id
            ));
        }
    };
    Ok((lines, sentence, refs))
}

/// Writes the rule file for a spec. Same facts and spec, same text.
pub fn generate(spec: &Spec, facts: &[Fact]) -> Result<String, String> {
    let mut out = format!(
        "# GENERATED by `nc-lint gen` from the verified claims in data/ncfacts/{c}.jsonl and\n\
         # rules/generated/spec/{c}.toml. Do not edit: change the spec or the facts and run it again.\n\
         # The drift test fails when a claim named in `from_facts` is gone or changed.\n\n\
         control = {}\ntitle = {}\n",
        q(&spec.control),
        q(&spec.title),
        c = spec.control
    );
    if let Some(d) = &spec.dialect {
        out.push_str(&format!("dialect = {}\n", q(d)));
    }
    if !spec.keywords.is_empty() {
        out.push_str(&format!("keywords = {}\n", list(&spec.keywords)));
    }
    if let Some(mark) = spec.continuation {
        out.push_str(&format!("continuation = {}\n", q(&mark.to_string())));
    }
    if !spec.cycles.is_empty() {
        out.push_str(&format!("cycles = {}\n", list(&spec.cycles)));
    }
    if !spec.motions.is_empty() {
        out.push_str(&format!("motions = {}\n", list(&spec.motions)));
    }
    if spec.cycle_wins_in_block {
        out.push_str("cycle_wins_in_block = true\n");
    }
    for r in &spec.rules {
        let (lines, sentence, refs) = shape(r, &spec.control, &spec.skip_qualifiers, facts)?;
        let page_fact = refs
            .iter()
            .find(|x| x.page == r.page)
            .ok_or_else(|| format!("rule {}: no fact on page {}", r.id, r.page))?;
        let title = facts
            .iter()
            .find(|f| {
                f.control == spec.control
                    && f.predicate == page_fact.predicate
                    && f.subject == page_fact.subject
                    && f.pdf_page == page_fact.page
                    && f.object == page_fact.object
            })
            .map(|f| f.source.clone())
            .ok_or_else(|| format!("rule {}: fact vanished", r.id))?;
        let doc = match &r.doc {
            Some(d) => d,
            None => spec.docs.get(&title).ok_or_else(|| {
                format!(
                    "rule {}: no short manual id for source `{title}` in the spec docs table",
                    r.id
                )
            })?,
        };
        out.push_str(&format!("\n[[rule]]\nid = {}\n", q(&r.id)));
        for l in lines {
            out.push_str(&l);
            out.push('\n');
        }
        if let Some(sev) = &r.severity {
            out.push_str(&format!("severity = {}\n", q(sev)));
        }
        out.push_str(&format!(
            "fact = {}\nsource = {{ doc = {}, page = {} }}\n",
            q(&sentence),
            q(doc),
            r.page
        ));
        out.push_str("from_facts = [\n");
        let mut seen = BTreeSet::new();
        for x in refs.iter().filter(|x| {
            seen.insert((*x).clone().subject + &x.object + &x.page.to_string() + &x.predicate)
        }) {
            let qual = if x.qualifier.is_empty() {
                String::new()
            } else {
                format!("qualifier = {}, ", q(&x.qualifier))
            };
            out.push_str(&format!(
                "  {{ subject = {}, {qual}predicate = {}, object = {}, page = {} }},\n",
                q(&x.subject),
                q(&x.predicate),
                q(&x.object),
                x.page
            ));
        }
        out.push_str("]\n");
        if let Some(v) = &r.impact {
            out.push_str(&format!("impact = {}\n", q(v)));
        }
        if let Some(v) = &r.why {
            out.push_str(&format!("why = {}\n", q(v)));
        }
        if let Some(v) = &r.no_safe_suggestion {
            out.push_str(&format!("no_safe_suggestion = {}\n", q(v)));
        }
        if !r.suggest.is_empty() {
            out.push_str(&format!(
                "suggest = {}\n",
                toml::Value::Array(r.suggest.clone())
            ));
        }
    }
    Ok(out)
}

/// Drift check: every claim that a rule names must still be in the data, verified,
/// with the same value and page. Returns one message for each lost or changed claim.
pub fn drift(set: &RuleSet, facts: &[Fact]) -> Vec<String> {
    let mut out = Vec::new();
    for rule in &set.rules {
        for x in &rule.from_facts {
            let found = facts.iter().any(|f| {
                f.control == set.control
                    && f.subject == x.subject
                    && f.qualifier == x.qualifier
                    && f.predicate == x.predicate
                    && f.object == x.object
                    && f.pdf_page == x.page
                    && f.trust.is_verified()
            });
            if !found {
                out.push(format!(
                    "rule {}: fact {}/{}/{} = `{}` p.{} is gone or changed in the data",
                    rule.id, set.control, x.subject, x.predicate, x.object, x.page
                ));
            }
        }
    }
    out
}

/// `nc-lint gen <spec.toml> [--facts-dir D] [--check <rules.toml>]`: prints the rule
/// file, or with `--check` compares it with the committed file (true when it differs).
pub fn run_gen(args: &[String]) -> Result<bool, String> {
    let mut spec_path = None;
    let mut dir = "data/ncfacts";
    let mut check = None;
    let mut out = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--facts-dir" => dir = it.next().ok_or("--facts-dir needs a value")?,
            "--check" => check = Some(it.next().ok_or("--check needs a file")?),
            "--out" => out = Some(it.next().ok_or("--out needs a file")?),
            _ if spec_path.is_none() => spec_path = Some(a),
            _ => return Err(format!("unexpected argument `{a}`")),
        }
    }
    let sp = spec_path.ok_or("gen needs a spec file")?;
    let spec = Spec::from_toml(&std::fs::read_to_string(sp).map_err(|e| format!("{sp}: {e}"))?)?;
    let facts = ncfacts::load_file(&Path::new(dir).join(format!("{}.jsonl", spec.control)))
        .map_err(|e| e.to_string())?;
    let text = generate(&spec, &facts)?;
    match check {
        None => {
            match out {
                Some(f) => std::fs::write(f, &text).map_err(|e| format!("{f}: {e}"))?,
                None => print!("{text}"),
            }
            Ok(false)
        }
        Some(f) => {
            let have = std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}"))?;
            if have != text {
                println!("{f} is out of date: run `nc-lint gen {sp} > {f}`");
            }
            Ok(have != text)
        }
    }
}

/// `nc-lint drift --rules <rules.toml> [--facts-dir D]`: exit 1 when a claim is lost or changed.
pub fn run_drift(args: &[String]) -> Result<bool, String> {
    let mut rules = None;
    let mut dir = "data/ncfacts";
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--rules" => rules = Some(it.next().ok_or("--rules needs a file")?),
            "--facts-dir" => dir = it.next().ok_or("--facts-dir needs a value")?,
            _ => return Err(format!("unexpected argument `{a}`")),
        }
    }
    let f = rules.ok_or("--rules is required")?;
    let set = RuleSet::from_toml(&std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}"))?)?;
    let facts = ncfacts::load_file(&Path::new(dir).join(format!("{}.jsonl", set.control)))
        .map_err(|e| e.to_string())?;
    let lost = drift(&set, &facts);
    for m in &lost {
        println!("{f}: {m}");
    }
    Ok(!lost.is_empty())
}
