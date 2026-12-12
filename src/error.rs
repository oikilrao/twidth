//! Error type shared by the probe, the wrapper, and the CLI.

use std::fmt;

/// Failure modes reported by `twidth`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WidthError {
    /// A flag expected a value and did not get one.
    EmptyFallback,
    /// A width value was not a positive integer.
    InvalidFallback(String),
    /// A width of zero cannot hold any output.
    ZeroWidth,
    /// The width is below what the wrapper needs to make progress.
    TooNarrow { requested: usize, minimum: usize },
    /// The environment override held something that is not a number.
    BadEnvValue(String),
    /// An unknown flag was passed on the command line.
    UnknownFlag(String),
    /// Standard input could not be read.
    StdinUnreadable(String),
    /// Standard output went away mid-write.
    StdoutClosed,
}

impl fmt::Display for WidthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WidthError::EmptyFallback => write!(f, "a width flag was given without a value"),
            WidthError::InvalidFallback(raw) => write!(f, "width {raw:?} is not a positive integer"),
            WidthError::ZeroWidth => write!(f, "width must be greater than zero"),
            WidthError::TooNarrow { requested, minimum } => {
                write!(f, "width {requested} is below the minimum of {minimum}")
            }
            WidthError::BadEnvValue(raw) => write!(f, "TWIDTH_COLUMNS={raw:?} is not a number"),
            WidthError::UnknownFlag(flag) => write!(f, "unknown flag {flag:?}"),
            WidthError::StdinUnreadable(detail) => write!(f, "cannot read stdin: {detail}"),
            WidthError::StdoutClosed => write!(f, "stdout closed before the last line"),
        }
    }
}

impl std::error::Error for WidthError {}

/// Crate result alias.
pub type Result<T> = std::result::Result<T, WidthError>;
