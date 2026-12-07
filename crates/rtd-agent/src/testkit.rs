//! Shared test fixtures for the operation and dispatch layers.

use rtd_tg::{Chat, ChatPhoto, MessagesDialogs, Object};

/// Builds a minimal `Chat::Channel` with the given identity fields set.
pub(crate) fn channel(id: i64, access_hash: i64) -> Chat {
    Chat::Channel {
        flags: 0,
        creator: false,
        left: false,
        broadcast: false,
        verified: false,
        megagroup: false,
        restricted: false,
        signatures: false,
        min: false,
        scam: false,
        has_link: false,
        has_geo: false,
        slowmode_enabled: false,
        call_active: false,
        call_not_empty: false,
        fake: false,
        gigagroup: false,
        noforwards: false,
        join_to_send: false,
        join_request: false,
        forum: false,
        flags2: 0,
        stories_hidden: false,
        stories_hidden_min: false,
        stories_unavailable: false,
        signature_profiles: false,
        autotranslation: false,
        broadcast_messages_allowed: false,
        monoforum: false,
        forum_tabs: false,
        in_news: false,
        forum_sidebar: false,
        id,
        access_hash: Some(access_hash),
        title: String::new(),
        username: None,
        photo: Box::new(ChatPhoto::ChatPhotoEmpty),
        date: 0,
        restriction_reason: None,
        admin_rights: None,
        banned_rights: None,
        default_banned_rights: None,
        participants_count: None,
        usernames: None,
        stories_max_id: None,
        color: None,
        profile_color: None,
        emoji_status: None,
        level: None,
        subscription_until_date: None,
        bot_verification_icon: None,
        send_paid_messages_stars: None,
        linked_monoforum_id: None,
        linked_community_id: None,
        pinned_msg_id: None,
    }
}

/// Builds a `messages.getDialogs` result carrying one channel and no dialogs.
pub(crate) fn dialogs_with_channel(id: i64, access_hash: i64) -> Object {
    Object::MessagesDialogs(Box::new(MessagesDialogs::Dialogs {
        flags: 0,
        topics: None,
        dialogs: Vec::new(),
        messages: Vec::new(),
        chats: vec![channel(id, access_hash)],
        users: Vec::new(),
    }))
}
