//! A non-GUI Telegram client for scripts and AI agents.
//!
//! `rtd-agent` is one shared operation layer ([`ops`]) rendered through two
//! surfaces: the `rtd-tg` command-line client and the `rtd-tgmcp` Model Context
//! Protocol server. Operations are transport-agnostic over [`ops::Invoker`], so
//! they are testable without a live connection, and the [`mcp`] module implements
//! the protocol framing that both the MCP binary and its tests use.
//!
//! The crate is built on the [`rtd_client`] synchronous client: a dedicated
//! runtime thread ([`runtime`]) owns the connection and serves operations, and
//! [`account`] resolves credentials and the persisted session.
#![warn(missing_docs)]

pub mod account;
pub mod config;
pub mod cursor;
pub mod dispatch;
pub mod mcp;
pub mod media;
pub mod ops;
pub mod proxy;
pub mod records;
pub mod runtime;
pub mod schedule;
pub mod schema;

#[cfg(test)]
mod testkit;

/// The crate-wide boxed error type.
pub type Error = Box<dyn std::error::Error + Send + Sync>;

/// The crate-wide result alias.
pub type Result<T> = std::result::Result<T, Error>;
