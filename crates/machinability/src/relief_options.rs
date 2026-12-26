//! What a corner relief is asked to be (CamCraftLabs#1285): its shape, the wall it lies in and
//! its radius, in the same words in the CLI, the MCP tool and the plugin.
//! Provenance: our own words.

use crate::text::tr;
use serde::Serialize;

/// The shape of a relief.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    Diagonal,
    Side,
}

/// The word for the round of fix.rs, where a shape is asked for.
pub const ROUND: &str = "round";

impl Shape {
    pub fn id(self) -> &'static str {
        match self {
            Shape::Diagonal => "diagonal",
            Shape::Side => "side",
        }
    }
}

/// The wall that a relief to one side lies in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wall {
    Short,
    Long,
    /// The number of a face, as the findings name it.
    Face(usize),
}

/// What a relief is asked to be.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Options {
    pub shape: Shape,
    pub wall: Wall,
    /// mm; none: from the smallest cutter that reaches the depth ([`radius_for`]).
    pub radius: Option<f64>,
}

impl Options {
    pub fn new(shape: Shape) -> Options {
        Options {
            shape,
            wall: Wall::Short,
            radius: None,
        }
    }

    /// Reads `shape` (`round`, `diagonal`, `side`) and `wall` (`short`, `long` or a face
    /// number), the same words in the CLI, the MCP tool and the plugin. `None`: the round.
    pub fn parse(
        shape: Option<&str>,
        wall: Option<&str>,
        radius: Option<f64>,
    ) -> Result<Option<Options>, String> {
        let given = |x: Option<&str>| x.map(|x| x.trim().to_ascii_lowercase());
        let shape = match given(shape).as_deref() {
            None | Some("" | ROUND) => None,
            Some("diagonal") => Some(Shape::Diagonal),
            Some("side") => Some(Shape::Side),
            Some(_) => return Err(tr!("fix.relief.bad_shape")),
        };
        let wall = match given(wall).as_deref() {
            None | Some("") => None,
            Some("short") => Some(Wall::Short),
            Some("long") => Some(Wall::Long),
            Some(n) => Some(Wall::Face(
                n.parse().map_err(|_| tr!("fix.relief.bad_wall"))?,
            )),
        };
        if wall.is_some() && shape != Some(Shape::Side) {
            return Err(tr!("fix.relief.bad_wall"));
        }
        if radius.is_some_and(|r| !(r.is_finite() && r > 0.0 && r <= 100.0)) {
            return Err(tr!("fix.bad_radius"));
        }
        Ok(shape.map(|shape| Options {
            shape,
            wall: wall.unwrap_or(Wall::Short),
            radius,
        }))
    }
}
