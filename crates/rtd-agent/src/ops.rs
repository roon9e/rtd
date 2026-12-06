//! Account operations, defined once and reused by the CLI and the MCP server.
//!
//! An operation is transport-agnostic: it talks to an [`Invoker`], which the live
//! runtime implements over the connected client and tests implement over a fake.
//! Each operation is described once in the [`registry`], and both front-ends
//! render that description (a subcommand or an MCP tool), so they cannot drift.

use rtd_client::Result;
use rtd_tg::{
    AccountGetAuthorizations, AccountGetPrivacy, AccountResetAuthorization, AccountSetPrivacy,
    AuthLogOut, HelpGetConfig, InputPrivacyKey, InputPrivacyRule, Method, Object,
};

/// A sink for canonical-layer method invocations.
///
/// Implemented by the live runtime over the connected client; tests implement it
/// over a fake that records the last [`Method`] and returns a canned result.
pub trait Invoker {
    /// Invokes `method`, returning its result.
    ///
    /// # Errors
    ///
    /// Returns a transport, crypto, decode or RPC error.
    fn invoke(&mut self, method: Method) -> Result<Object>;
}

/// How an operation affects account state, for safety annotations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpKind {
    /// Reads state and changes nothing.
    Read,
    /// Changes state.
    Write,
    /// Changes state destructively (deletes or removes).
    Destructive,
}

/// A description of one operation, shared by the CLI and MCP surfaces.
#[derive(Debug, Clone, Copy)]
pub struct OpSpec {
    /// The command/tool name (for example `help.getConfig`).
    pub name: &'static str,
    /// A one-line human description.
    pub description: &'static str,
    /// The safety classification.
    pub kind: OpKind,
}

/// Returns the operation registry.
///
/// The registry is the single source of truth for what the CLI and the MCP
/// server expose; it grows as operations are implemented.
#[must_use]
pub fn registry() -> &'static [OpSpec] {
    &[
        OpSpec {
            name: "help.getConfig",
            description: "Fetch the server configuration",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "auth.logOut",
            description: "Log out the current session",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "account.getAuthorizations",
            description: "List the account's active authorizations",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "account.resetAuthorization",
            description: "Terminate an authorization by hash",
            kind: OpKind::Destructive,
        },
        OpSpec {
            name: "account.getPrivacy",
            description: "Read a privacy setting",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "account.setPrivacy",
            description: "Write a privacy setting",
            kind: OpKind::Write,
        },
    ]
}

/// Runs `help.getConfig` through `invoker`.
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_config(invoker: &mut impl Invoker) -> Result<Object> {
    invoker.invoke(Method::HelpGetConfig(Box::new(HelpGetConfig)))
}

/// Logs out the current session (`auth.logOut`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn log_out(invoker: &mut impl Invoker) -> Result<Object> {
    invoker.invoke(Method::AuthLogOut(Box::new(AuthLogOut)))
}

/// Lists the account's active authorizations (`account.getAuthorizations`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_authorizations(invoker: &mut impl Invoker) -> Result<Object> {
    invoker.invoke(Method::AccountGetAuthorizations(Box::new(
        AccountGetAuthorizations,
    )))
}

/// Terminates an authorization by hash (`account.resetAuthorization`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn reset_authorization(invoker: &mut impl Invoker, hash: i64) -> Result<Object> {
    invoker.invoke(Method::AccountResetAuthorization(Box::new(
        AccountResetAuthorization { hash },
    )))
}

/// Reads a privacy setting (`account.getPrivacy`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_privacy(invoker: &mut impl Invoker, key: InputPrivacyKey) -> Result<Object> {
    invoker.invoke(Method::AccountGetPrivacy(Box::new(AccountGetPrivacy {
        key: Box::new(key),
    })))
}

/// Writes a privacy setting (`account.setPrivacy`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn set_privacy(
    invoker: &mut impl Invoker,
    key: InputPrivacyKey,
    rules: Vec<InputPrivacyRule>,
) -> Result<Object> {
    invoker.invoke(Method::AccountSetPrivacy(Box::new(AccountSetPrivacy {
        key: Box::new(key),
        rules,
    })))
}

#[cfg(test)]
mod tests {
    use rtd_client::Result;
    use rtd_tg::{Bool, Method, Object};

    use super::{Invoker, OpKind, get_config, log_out, registry};

    /// A fake invoker that records the last method and returns a canned result.
    struct Fake {
        seen: Option<Method>,
    }

    impl Invoker for Fake {
        fn invoke(&mut self, method: Method) -> Result<Object> {
            self.seen = Some(method);
            Ok(Object::Bool(Box::new(Bool::BoolTrue)))
        }
    }

    #[test]
    fn get_config_invokes_help_get_config() {
        let mut fake = Fake { seen: None };
        let _ = get_config(&mut fake).expect("invoke");
        assert!(matches!(fake.seen, Some(Method::HelpGetConfig(_))));
    }

    #[test]
    fn log_out_invokes_auth_log_out() {
        let mut fake = Fake { seen: None };
        let _ = log_out(&mut fake).expect("invoke");
        assert!(matches!(fake.seen, Some(Method::AuthLogOut(_))));
    }

    #[test]
    fn registry_entries_are_classified() {
        let read = |name: &str| {
            registry()
                .iter()
                .find(|spec| spec.name == name)
                .map(|spec| spec.kind)
        };
        assert_eq!(read("help.getConfig"), Some(OpKind::Read));
        assert_eq!(
            read("account.resetAuthorization"),
            Some(OpKind::Destructive)
        );
        assert_eq!(read("account.setPrivacy"), Some(OpKind::Write));
    }
}
