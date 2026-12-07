//! Load and validation errors of the ncfacts loader. Our own code, no third-party source.

use std::path::{Path, PathBuf};

use thiserror::Error;

/// A load or validation error, with the file and line where it happened.
#[derive(Debug, Error)]
pub enum Error {
    /// A file or directory could not be read.
    #[error("{}cannot read: {source}", place(Some(.path), None))]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    /// The data breaks a rule of the format.
    #[error("{}{message}", place(.path.as_deref(), *.line))]
    Invalid {
        path: Option<PathBuf>,
        line: Option<usize>,
        message: String,
    },
}

/// `path:line: `, `path: `, `line N: `, or nothing.
fn place(path: Option<&Path>, line: Option<usize>) -> String {
    match (path, line) {
        (Some(p), Some(l)) => format!("{}:{l}: ", p.display()),
        (Some(p), None) => format!("{}: ", p.display()),
        (None, Some(l)) => format!("line {l}: "),
        (None, None) => String::new(),
    }
}

impl Error {
    pub(crate) fn invalid(path: Option<&Path>, line: Option<usize>, message: String) -> Self {
        Error::Invalid {
            path: path.map(Path::to_path_buf),
            line,
            message,
        }
    }

    /// Adds the file to an error that has none yet.
    pub(crate) fn in_file(self, file: &Path) -> Self {
        match self {
            Error::Invalid {
                path: None,
                line,
                message,
            } => Error::invalid(Some(file), line, message),
            other => other,
        }
    }
}
