//! Width resolution for the `twidth` probe.

use crate::error::{Result, WidthError};

/// Environment variable consulted before the fallback.
pub const COLUMNS_ENV: &str = "TWIDTH_COLUMNS";

/// Width assumed when neither the flag nor the environment provides one.
pub const DEFAULT_FALLBACK: usize = 80;

/// Where a resolved width came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Flag,
    Env,
    Fallback,
}

impl Source {
    /// Short label used by `--print-source`.
    pub fn label(self) -> &'static str {
        match self {
            Source::Flag => "flag",
            Source::Env => "env",
            Source::Fallback => "fallback",
        }
    }
}

/// A resolved width together with its provenance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Width {
    pub columns: usize,
    pub source: Source,
}

/// Parse a width given on the command line.
pub fn parse_width(raw: &str) -> Result<usize> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(WidthError::EmptyFallback);
    }
    let columns: usize = trimmed
        .parse()
        .map_err(|_| WidthError::InvalidFallback(trimmed.to_string()))?;
    if columns == 0 {
        return Err(WidthError::ZeroWidth);
    }
    Ok(columns)
}

/// Resolve a width from the environment, falling back when it is absent.
pub fn resolve(env_value: Option<&str>, fallback: usize) -> Result<Width> {
    if fallback == 0 {
        return Err(WidthError::ZeroWidth);
    }
    if let Some(raw) = env_value {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            let columns: usize = trimmed
                .parse()
                .map_err(|_| WidthError::BadEnvValue(trimmed.to_string()))?;
            if columns == 0 {
                return Err(WidthError::ZeroWidth);
            }
            return Ok(Width { columns, source: Source::Env });
        }
    }
    Ok(Width { columns: fallback, source: Source::Fallback })
}

/// Read the override variable, ignoring non-UTF-8 values.
pub fn env_override() -> Option<String> {
    std::env::var(COLUMNS_ENV).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn env_value_wins_over_the_fallback() {
        let width = resolve(Some("132"), DEFAULT_FALLBACK).expect("valid width");
        assert_eq!(width, Width { columns: 132, source: Source::Env });
    }

    #[test]
    fn blank_env_value_falls_back() {
        let width = resolve(Some("   "), 72).expect("valid width");
        assert_eq!(width, Width { columns: 72, source: Source::Fallback });
    }

    #[test]
    fn non_numeric_env_value_is_reported() {
        assert_eq!(resolve(Some("wide"), 80), Err(WidthError::BadEnvValue("wide".to_string())));
    }

    #[test]
    fn zero_fallback_is_rejected() {
        assert_eq!(resolve(None, 0), Err(WidthError::ZeroWidth));
    }
}
