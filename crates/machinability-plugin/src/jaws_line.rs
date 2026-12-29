//! The line of the drawn jaws (CamCraftLabs#1546): it is true only while the jaws that it tells of are in
//! the design. So it is kept with those bodies, and whoever shows it compares them with the design as it is
//! then: an Undo, a Redo, a jaw that is deleted or changed each give the right line, whichever press kept it.
//! Provenance: our own code.

use crate::rated::Shape;
use crate::text::t;
use serde::{Deserialize, Serialize};

/// The line and the jaws that it tells of.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct JawsLine {
    pub line: String,
    /// The jaws as the design had them right after the draw (rated.rs `Shape::fixtures`).
    pub bodies: Vec<String>,
}

impl JawsLine {
    /// `line` for the jaws `names`, drawn in the design of the shape `shape`. Jaws that cannot be measured
    /// are not known to be there, so the line does not stand.
    pub fn new(line: &str, names: &[String], shape: Option<&Shape>) -> JawsLine {
        let own = |body: &&String| names.iter().any(|name| crate::rated::is_body(body, name));
        let fixtures = shape.map_or(&[][..], |s| &s.fixtures);
        JawsLine {
            line: line.into(),
            bodies: fixtures.iter().filter(own).cloned().collect(),
        }
    }

    /// Whether each of the jaws is in the design of the shape `shape` as it was drawn.
    pub fn is_drawn(&self, shape: Option<&Shape>) -> bool {
        let there = |s: &Shape| self.bodies.iter().all(|b| s.fixtures.contains(b));
        !self.bodies.is_empty() && shape.is_some_and(there)
    }
}

/// `jaws` when `status` is its line: another text has nothing to do with the jaws.
pub fn of<'a>(status: &str, jaws: Option<&'a JawsLine>) -> Option<&'a JawsLine> {
    jaws.filter(|j| j.line == status)
}

/// What the kept `status` says on the rated design as it is now, whose shape is `shape`: the line of the
/// jaws only while they are drawn, else that the design is as it was rated. Any other text stands.
pub fn now<'a>(status: &'a str, jaws: Option<&JawsLine>, shape: Option<&Shape>) -> &'a str {
    match of(status, jaws) {
        Some(jaws) if !jaws.is_drawn(shape) => t("status.rated"),
        _ => status,
    }
}
