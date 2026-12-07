//! Merge of two ncfacts sets: union of claims by key, disagreements flagged, coverage counted.
//! Our own rules (docs/ncfacts.md, CamCraftLabs#2); no third-party source.

use crate::{Error, Fact, FactSet};
use std::collections::{BTreeMap, BTreeSet};

type KeyOwned = (String, String, String, String);

/// A key that both sets hold with different objects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Disagreement {
    pub key: KeyOwned,
    /// Objects only set A claims, only set B claims, and both claim.
    pub only_a: Vec<String>,
    pub only_b: Vec<String>,
    pub shared: Vec<String>,
}

/// Claim counts of one control in the merged set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coverage {
    pub control: String,
    pub claims: usize,
    pub subjects: usize,
    pub predicates: usize,
    /// Fewer claims than the thin threshold.
    pub thin: bool,
}

/// What a merge found. `merged` holds every claim of both sets.
#[derive(Debug)]
pub struct MergeReport {
    pub merged: FactSet,
    /// Claims (same key, object, source, page) that both sets hold. The A line is kept.
    pub matched_claims: usize,
    /// Keys in both sets where the objects agree (the same object set, so the claims confirm each other).
    pub matched_keys: usize,
    /// Claims (kept) whose key only B holds.
    pub added_from_b: usize,
    /// Claims whose key only A holds.
    pub only_in_a: usize,
    /// Claims of a shared key with agreeing objects that add a new source or page.
    pub extra_sources: usize,
    pub disagreements: Vec<Disagreement>,
    pub coverage: Vec<Coverage>,
}

trait KeyOwnedExt {
    fn key_owned(&self) -> KeyOwned;
}

impl KeyOwnedExt for Fact {
    fn key_owned(&self) -> KeyOwned {
        (
            self.control.clone(),
            self.subject.clone(),
            self.qualifier.clone(),
            self.predicate.clone(),
        )
    }
}

fn group(s: &FactSet) -> BTreeMap<KeyOwned, Vec<&Fact>> {
    let mut m: BTreeMap<KeyOwned, Vec<&Fact>> = BTreeMap::new();
    for f in s.iter() {
        m.entry(f.key_owned()).or_default().push(f);
    }
    m
}

/// Merges `a` and `b`. Never drops a claim: the result holds the union.
pub fn merge(a: &FactSet, b: &FactSet, thin_below: usize) -> Result<MergeReport, Error> {
    let (ga, gb) = (group(a), group(b));
    let mut r = MergeReport {
        merged: FactSet::default(),
        matched_claims: 0,
        matched_keys: 0,
        added_from_b: 0,
        only_in_a: 0,
        extra_sources: 0,
        disagreements: Vec::new(),
        coverage: Vec::new(),
    };
    let sig = |f: &Fact| (f.object.clone(), f.source.clone(), f.pdf_page);
    let a_sigs: BTreeSet<_> = a.iter().map(|f| (f.key_owned(), sig(f))).collect();
    // Status of each shared key: do both sets claim the same objects?
    let mut agree: BTreeSet<&KeyOwned> = BTreeSet::new();
    for (k, fa) in &ga {
        let Some(fb) = gb.get(k) else {
            r.only_in_a += fa.len();
            continue;
        };
        let oa: BTreeSet<&str> = fa.iter().map(|f| f.object.as_str()).collect();
        let ob: BTreeSet<&str> = fb.iter().map(|f| f.object.as_str()).collect();
        if oa == ob {
            r.matched_keys += 1;
            agree.insert(k);
        } else {
            let own = |it: Vec<&&str>| it.into_iter().map(|s| (*s).to_string()).collect();
            r.disagreements.push(Disagreement {
                key: k.clone(),
                only_a: own(oa.difference(&ob).collect()),
                only_b: own(ob.difference(&oa).collect()),
                shared: own(oa.intersection(&ob).collect()),
            });
        }
    }
    let mut all: Vec<Fact> = a.iter().cloned().collect();
    for f in b.iter() {
        let k = f.key_owned();
        if a_sigs.contains(&(k.clone(), sig(f))) {
            r.matched_claims += 1;
            continue;
        }
        if !ga.contains_key(&k) {
            r.added_from_b += 1;
        } else if agree.contains(&k) {
            r.extra_sources += 1;
        }
        all.push(f.clone());
    }
    r.merged = FactSet::from_facts(all)?;
    let mut per: BTreeMap<&str, (usize, BTreeSet<&str>, BTreeSet<&str>)> = BTreeMap::new();
    for f in r.merged.iter() {
        let e = per.entry(f.control.as_str()).or_default();
        e.0 += 1;
        e.1.insert(f.subject.as_str());
        e.2.insert(f.predicate.as_str());
    }
    r.coverage = per
        .into_iter()
        .map(|(c, (n, s, p))| Coverage {
            control: c.to_string(),
            claims: n,
            subjects: s.len(),
            predicates: p.len(),
            thin: n < thin_below,
        })
        .collect();
    Ok(r)
}
