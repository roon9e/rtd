//! Configuration resolution.
//!
//! Configuration is resolved from the environment, with defaults applied. The
//! session file path is overridable through [`SESSION_ENV`]; credentials and the
//! login state are added by the account milestone.

use serde::Serialize;

/// The environment variable that overrides the session file path.
pub const SESSION_ENV: &str = "RTD_AGENT_SESSION";

/// The environment variable that overrides the home datacenter.
pub const DC_ENV: &str = "RTD_AGENT_DC";

/// The default session file name, used when [`SESSION_ENV`] is unset.
pub const DEFAULT_SESSION: &str = "rtd-agent.session";

/// The resolved agent configuration.
#[derive(Debug, Clone, Serialize)]
pub struct Config {
    /// The session file path.
    pub session_path: String,
    /// The home datacenter id.
    pub dc: i32,
}

impl Config {
    /// Resolves configuration from the environment, applying defaults.
    #[must_use]
    pub fn from_env() -> Self {
        let value = std::env::var(SESSION_ENV).ok();
        Self {
            session_path: session_path(value.as_deref()),
            dc: crate::account::dc_from_env(),
        }
    }
}

/// Resolves the session path, falling back to [`DEFAULT_SESSION`] when unset or blank.
#[must_use]
pub fn session_path(value: Option<&str>) -> String {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| DEFAULT_SESSION.to_owned())
}

#[cfg(test)]
mod tests {
    use super::{DEFAULT_SESSION, session_path};

    #[test]
    fn blank_value_falls_back_to_default() {
        assert_eq!(session_path(None), DEFAULT_SESSION);
        assert_eq!(session_path(Some("  ")), DEFAULT_SESSION);
    }

    #[test]
    fn provided_value_is_trimmed() {
        assert_eq!(session_path(Some(" /tmp/s.session ")), "/tmp/s.session");
    }
}
