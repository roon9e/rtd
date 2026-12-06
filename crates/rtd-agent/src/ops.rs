//! Account operations, defined once and reused by the CLI and the MCP server.
//!
//! An operation is transport-agnostic: it talks to an [`Invoker`], which the live
//! runtime implements over the connected client and tests implement over a fake.
//! Each operation is described once in the [`registry`], and both front-ends
//! render that description (a subcommand or an MCP tool), so they cannot drift.

use rtd_client::Result;
use rtd_tg::{
    AccountGetAuthorizations, AccountGetPrivacy, AccountResetAuthorization, AccountSetPrivacy,
    AuthLogOut, Chat, ContactsResolveUsername, HelpGetConfig, InputPeer, InputPrivacyKey,
    InputPrivacyRule, MessagesFilter, MessagesGetDialogs, MessagesGetForumTopics,
    MessagesGetHistory, MessagesGetMessagesViews, MessagesGetReplies, MessagesGetUnreadMentions,
    MessagesSearch, MessagesSearchGlobal, Method, Object, Peer, User,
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
        OpSpec {
            name: "messages.getDialogs",
            description: "List the account's dialogs",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.getHistory",
            description: "Read a peer's message history",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.getReplies",
            description: "Read a forum topic's messages",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.getForumTopics",
            description: "List a forum's topics",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.search",
            description: "Search messages within a peer",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.searchGlobal",
            description: "Search messages across all chats",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.getUnreadMentions",
            description: "List unread mentions in a peer",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.getMessagesViews",
            description: "Read message view counts",
            kind: OpKind::Read,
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

/// Resolves a username to an [`InputPeer`] (`contacts.resolveUsername`).
///
/// # Errors
///
/// Returns the invoker's error, or an unexpected-constructor error.
pub fn resolve_username(invoker: &mut impl Invoker, username: &str) -> Result<InputPeer> {
    let object = invoker.invoke(Method::ContactsResolveUsername(Box::new(
        ContactsResolveUsername {
            flags: 0,
            username: username.to_owned(),
            referer: None,
        },
    )))?;
    match object {
        Object::ContactsResolvedPeer(resolved) => {
            input_peer(&resolved.peer, &resolved.users, &resolved.chats)
        }
        other => Err(rtd_client::Error::Unexpected(format!(
            "contacts.resolveUsername returned unexpected constructor {:#010x}",
            other.type_id()
        ))),
    }
}

/// Builds an [`InputPeer`] from a resolved `Peer` and its entities.
fn input_peer(peer: &Peer, users: &[User], chats: &[Chat]) -> Result<InputPeer> {
    Ok(match peer {
        Peer::PeerUser { user_id } => {
            let access_hash = users
                .iter()
                .find_map(|user| match user {
                    User::User {
                        id, access_hash, ..
                    } if id == user_id => *access_hash,
                    _ => None,
                })
                .unwrap_or(0);
            InputPeer::InputPeerUser {
                user_id: *user_id,
                access_hash,
            }
        }
        Peer::PeerChat { chat_id } => InputPeer::InputPeerChat { chat_id: *chat_id },
        Peer::PeerChannel { channel_id } => {
            let access_hash = chats
                .iter()
                .find_map(|chat| match chat {
                    Chat::Channel {
                        id, access_hash, ..
                    } if id == channel_id => *access_hash,
                    _ => None,
                })
                .unwrap_or(0);
            InputPeer::InputPeerChannel {
                channel_id: *channel_id,
                access_hash,
            }
        }
    })
}

/// Lists dialogs (`messages.getDialogs`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_dialogs(invoker: &mut impl Invoker, limit: i32) -> Result<Object> {
    invoker.invoke(Method::MessagesGetDialogs(Box::new(MessagesGetDialogs {
        flags: 0,
        exclude_pinned: false,
        folder_id: None,
        offset_date: 0,
        offset_id: 0,
        offset_peer: Box::new(InputPeer::InputPeerEmpty),
        limit,
        hash: 0,
    })))
}

/// Reads a peer's message history (`messages.getHistory`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_history(invoker: &mut impl Invoker, peer: InputPeer, limit: i32) -> Result<Object> {
    invoker.invoke(Method::MessagesGetHistory(Box::new(MessagesGetHistory {
        peer: Box::new(peer),
        offset_id: 0,
        offset_date: 0,
        add_offset: 0,
        limit,
        max_id: 0,
        min_id: 0,
        hash: 0,
    })))
}

/// Reads a forum topic's messages (`messages.getReplies`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_replies(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    topic_id: i32,
    limit: i32,
) -> Result<Object> {
    invoker.invoke(Method::MessagesGetReplies(Box::new(MessagesGetReplies {
        peer: Box::new(peer),
        msg_id: topic_id,
        offset_id: 0,
        offset_date: 0,
        add_offset: 0,
        limit,
        max_id: 0,
        min_id: 0,
        hash: 0,
    })))
}

/// Lists a forum's topics (`messages.getForumTopics`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_forum_topics(invoker: &mut impl Invoker, peer: InputPeer, limit: i32) -> Result<Object> {
    invoker.invoke(Method::MessagesGetForumTopics(Box::new(
        MessagesGetForumTopics {
            flags: 0,
            peer: Box::new(peer),
            q: None,
            icon_emoji_id: None,
            closed: None,
            offset_date: 0,
            offset_id: 0,
            offset_topic: 0,
            limit,
        },
    )))
}

/// Searches messages within a peer (`messages.search`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn search(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    query: &str,
    limit: i32,
) -> Result<Object> {
    invoker.invoke(Method::MessagesSearch(Box::new(MessagesSearch {
        flags: 0,
        peer: Box::new(peer),
        q: query.to_owned(),
        from_id: None,
        saved_peer_id: None,
        saved_reaction: None,
        top_msg_id: None,
        filter: Box::new(MessagesFilter::InputMessagesFilterEmpty),
        min_date: 0,
        max_date: 0,
        offset_id: 0,
        add_offset: 0,
        limit,
        max_id: 0,
        min_id: 0,
        hash: 0,
    })))
}

/// Searches messages across all chats (`messages.searchGlobal`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn search_global(invoker: &mut impl Invoker, query: &str, limit: i32) -> Result<Object> {
    invoker.invoke(Method::MessagesSearchGlobal(Box::new(
        MessagesSearchGlobal {
            flags: 0,
            broadcasts_only: false,
            groups_only: false,
            users_only: false,
            folder_id: None,
            community: None,
            q: query.to_owned(),
            filter: Box::new(MessagesFilter::InputMessagesFilterEmpty),
            min_date: 0,
            max_date: 0,
            offset_rate: 0,
            offset_peer: Box::new(InputPeer::InputPeerEmpty),
            offset_id: 0,
            limit,
        },
    )))
}

/// Lists unread mentions in a peer (`messages.getUnreadMentions`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_unread_mentions(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    limit: i32,
) -> Result<Object> {
    invoker.invoke(Method::MessagesGetUnreadMentions(Box::new(
        MessagesGetUnreadMentions {
            flags: 0,
            peer: Box::new(peer),
            top_msg_id: None,
            offset_id: 0,
            add_offset: 0,
            limit,
            max_id: 0,
            min_id: 0,
        },
    )))
}

/// Reads message view counts (`messages.getMessagesViews`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_messages_views(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    ids: Vec<i32>,
) -> Result<Object> {
    invoker.invoke(Method::MessagesGetMessagesViews(Box::new(
        MessagesGetMessagesViews {
            peer: Box::new(peer),
            id: ids,
            increment: false,
        },
    )))
}

#[cfg(test)]
mod tests {
    use rtd_client::Result;
    use rtd_tg::{Bool, InputPeer, Method, Object};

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
    fn history_uses_get_history() {
        let mut fake = Fake { seen: None };
        let _ = super::get_history(&mut fake, InputPeer::InputPeerSelf, 10).expect("invoke");
        match fake.seen {
            Some(Method::MessagesGetHistory(request)) => assert_eq!(request.limit, 10),
            _ => panic!("expected messages.getHistory"),
        }
    }

    #[test]
    fn topic_history_uses_get_replies() {
        let mut fake = Fake { seen: None };
        let _ = super::get_replies(&mut fake, InputPeer::InputPeerSelf, 42, 5).expect("invoke");
        match fake.seen {
            Some(Method::MessagesGetReplies(request)) => assert_eq!(request.msg_id, 42),
            _ => panic!("expected messages.getReplies"),
        }
    }

    #[test]
    fn search_uses_the_empty_filter() {
        let mut fake = Fake { seen: None };
        let _ = super::search(&mut fake, InputPeer::InputPeerSelf, "hi", 5).expect("invoke");
        match fake.seen {
            Some(Method::MessagesSearch(request)) => {
                assert!(matches!(
                    *request.filter,
                    rtd_tg::MessagesFilter::InputMessagesFilterEmpty
                ));
            }
            _ => panic!("expected messages.search"),
        }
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
