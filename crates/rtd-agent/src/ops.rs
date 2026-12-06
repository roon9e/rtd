//! Account operations, defined once and reused by the CLI and the MCP server.
//!
//! An operation is transport-agnostic: it talks to an [`Invoker`], which the live
//! runtime implements over the connected client and tests implement over a fake.
//! Each operation is described once in the [`registry`], and both front-ends
//! render that description (a subcommand or an MCP tool), so they cannot drift.

use rtd_client::Result;
use rtd_tg::{HelpGetConfig, Method, Object};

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
    &[OpSpec {
        name: "help.getConfig",
        description: "Fetch the server configuration",
        kind: OpKind::Read,
    }]
}

/// Runs `help.getConfig` through `invoker`.
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_config(invoker: &mut impl Invoker) -> Result<Object> {
    invoker.invoke(Method::HelpGetConfig(Box::new(HelpGetConfig)))
}

#[cfg(test)]
mod tests {
    use rtd_client::Result;
    use rtd_tg::{Bool, Method, Object};

    use super::{Invoker, OpKind, get_config, registry};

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
    fn registry_describes_get_config_as_read() {
        let spec = registry()
            .iter()
            .find(|spec| spec.name == "help.getConfig")
            .expect("registry entry");
        assert_eq!(spec.kind, OpKind::Read);
    }
}
