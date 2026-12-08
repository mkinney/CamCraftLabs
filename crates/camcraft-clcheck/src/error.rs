//! The errors of the check, through thiserror (a CamCraft convention). Our
//! own code, no third-party source.

use std::path::PathBuf;

use thiserror::Error;

/// One error of the check, by the file or the step that caused it. The
/// message of each variant is the one the checks have always printed.
#[derive(Debug, Error)]
pub enum Error {
    /// A file could not be read.
    #[error("cannot read {}: {source}", .path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    /// A case file (TOML) is broken, or a case cannot be run as it states.
    #[error("{0}")]
    Case(String),
    /// A machine definition (`.mch`) is broken, or its kinematics is not
    /// supported by the check.
    #[error("{0}")]
    Machine(String),
    /// A posted program cannot be read, or states something the check
    /// refuses (arcs, canned cycles, frames it does not model).
    #[error("{0}")]
    Program(String),
    /// A CamCraft project file (`.camproj`) is broken, or states something
    /// the check does not model.
    #[error("{0}")]
    Project(String),
    /// A tool, obstacle or fixture shape cannot be built from its fields.
    #[error("{0}")]
    Shape(String),
    /// The check itself could not run.
    #[error("{0}")]
    Check(String),
}
