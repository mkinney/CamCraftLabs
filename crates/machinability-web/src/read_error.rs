//! Why the STEP reader (step.rs) gives no part. A part over the triangle cap is a kind of its own,
//! so that a plugin can say it in the user's language.
//! Provenance: our own code.

use std::fmt::{Display, Formatter, Result};

#[derive(Debug, Clone, PartialEq)]
pub enum ReadError {
    /// The mesh has more than `most` triangles. The reader stops there, so the whole number is
    /// not known.
    TooLarge {
        most: usize,
    },
    Other(String),
}

impl From<String> for ReadError {
    fn from(e: String) -> Self {
        ReadError::Other(e)
    }
}

impl From<&str> for ReadError {
    fn from(e: &str) -> Self {
        ReadError::Other(e.into())
    }
}

impl Display for ReadError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            ReadError::TooLarge { most } => write!(
                f,
                "the part has more than {most} mesh triangles, the most that is read here. Use the command-line tool"
            ),
            ReadError::Other(e) => f.write_str(e),
        }
    }
}
