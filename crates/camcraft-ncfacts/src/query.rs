//! Query of a fact set by control, subject, qualifier, predicate and object.
//! Our own design (CamCraftLabs#10); no third-party source.

use crate::fact::Fact;

/// A filter over facts. A field that is not set matches anything. Text matches are exact and
/// ASCII case-insensitive for the subject (codes such as `g43` and `G43`), exact for the rest.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Query {
    control: Option<String>,
    subject: Option<String>,
    qualifier: Option<String>,
    predicate: Option<String>,
    object: Option<String>,
}

impl Query {
    /// A query that matches every fact.
    pub fn new() -> Self {
        Self::default()
    }

    pub fn control(mut self, control: &str) -> Self {
        self.control = Some(control.to_owned());
        self
    }

    pub fn subject(mut self, subject: &str) -> Self {
        self.subject = Some(subject.to_owned());
        self
    }

    pub fn qualifier(mut self, qualifier: &str) -> Self {
        self.qualifier = Some(qualifier.to_owned());
        self
    }

    pub fn predicate(mut self, predicate: &str) -> Self {
        self.predicate = Some(predicate.to_owned());
        self
    }

    pub fn object(mut self, object: &str) -> Self {
        self.object = Some(object.to_owned());
        self
    }

    /// Whether the fact matches every field that is set.
    pub fn matches(&self, f: &Fact) -> bool {
        self.control.as_ref().is_none_or(|c| *c == f.control)
            && self
                .subject
                .as_ref()
                .is_none_or(|s| s.eq_ignore_ascii_case(&f.subject))
            && self.qualifier.as_ref().is_none_or(|q| *q == f.qualifier)
            && self.predicate.as_ref().is_none_or(|p| *p == f.predicate)
            && self.object.as_ref().is_none_or(|o| *o == f.object)
    }
}
