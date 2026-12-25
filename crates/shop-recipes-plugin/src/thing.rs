//! What a recipe is: the form, the plan that its sizes give, and the page's contents.
//! Provenance: our own code.

use crate::length::Unit;
use serde_json::Value;

/// One recipe, as its folder in `things/` declares it.
#[derive(Clone, Copy)]
pub struct Thing {
    /// The entry's name (`shop-recipes.<id>`) and the page's file name.
    pub id: &'static str,
    /// The catalog keys of the entry's title, its text and its button.
    pub title: &'static str,
    pub text: &'static str,
    pub button: &'static str,
    /// What the names of its design parameters start with. A design with such a parameter already
    /// has this thing.
    pub prefix: &'static str,
    /// The recipe's texts (`en.json`) and its sources (`sources.json`).
    pub texts: &'static str,
    pub sources: &'static str,
    /// The form: the properties of the entry's input schema.
    pub form: fn() -> Value,
    /// The plan for the form's values, or why there is none.
    pub plan: fn(&Value) -> Result<Plan, Refusal>,
}

impl Thing {
    /// The names in `params` that the form does not have, so that a misspelled one is not lost.
    pub fn unknown(&self, params: &Value) -> Vec<String> {
        let form = (self.form)();
        let names = params.as_object().into_iter().flat_map(|m| m.keys());
        names
            .filter(|name| form.get(name.as_str()).is_none())
            .cloned()
            .collect()
    }
}

/// Why a size is refused: the field, and the reason in plain words with what to do.
#[derive(Debug, Clone, PartialEq)]
pub struct Refusal {
    pub field: &'static str,
    pub reason: String,
}

impl Refusal {
    pub fn new(field: &'static str, reason: String) -> Self {
        Refusal { field, reason }
    }
}

/// A SolidCraft command with its parameters.
pub type Command = (&'static str, Value);

/// Everything one set of sizes gives.
#[derive(Debug, Clone)]
pub struct Plan {
    /// The commands that draw the design, in order.
    pub script: Vec<Command>,
    /// Each body of the design with the volume it must have, mm³.
    pub volumes: Vec<(String, f64)>,
    pub motion: Option<Motion>,
    /// The unit that the page prints.
    pub unit: Unit,
    pub recipe: Recipe,
}

/// A movement to check on the drawn bodies: the parameter that turns it, the values to try, the
/// value to leave it at, and how near two bodies may come.
#[derive(Debug, Clone, PartialEq)]
pub struct Motion {
    pub parameter: &'static str,
    pub unit: &'static str,
    pub values: Vec<f64>,
    pub rest: f64,
    pub pairs: Vec<Pair>,
}

/// Two bodies that must stay at least `gap` mm apart.
#[derive(Debug, Clone, PartialEq)]
pub struct Pair {
    pub a: &'static str,
    pub b: &'static str,
    pub gap: f64,
}

/// A picture of the page: an SVG and the words under it.
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    pub svg: String,
    pub caption: String,
}

/// A table of the page.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Table {
    pub head: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub note: String,
}

/// One step of the work.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub title: String,
    pub text: String,
}

/// The page, in the order in which it is read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Recipe {
    pub title: String,
    /// What the thing does, so that one finds it by the need.
    pub does: String,
    /// What can hurt somebody. Never empty: it stands first.
    pub dangers: Vec<String>,
    /// Whether it was made once for real.
    pub made: String,
    pub words: Vec<(String, String)>,
    pub sizes: Vec<(String, String)>,
    pub buy: Vec<String>,
    pub tools: Vec<String>,
    pub pictures: Vec<Picture>,
    pub steps: Vec<Step>,
    /// The ways to make it, side by side.
    pub ways: Table,
    pub limits: Vec<String>,
    /// The ids of the sources used, in the order of `sources.json`.
    pub sources: Vec<&'static str>,
}
