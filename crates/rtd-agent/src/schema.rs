//! Tool argument schemas for the MCP and CLI surfaces.
//!
//! [`tool_args`] declares each operation's arguments (name, JSON type, whether
//! required) so `rtd-tgmcp` can publish a usable `inputSchema` for every tool.
//! Without it an agent sees a tool name but not how to call it, and falls back
//! to discovering raw TL methods.

use serde_json::{Value, json};

/// The JSON type of a tool argument.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arg {
    /// A string.
    Str,
    /// An integer.
    Int,
    /// A floating-point number.
    Float,
    /// A boolean.
    Bool,
    /// An array of strings.
    StrArray,
    /// An array of integers.
    IntArray,
    /// An unconstrained raw JSON value.
    Raw,
}

impl Arg {
    /// The JSON Schema fragment describing this argument.
    #[must_use]
    pub fn schema(self) -> Value {
        match self {
            Self::Str => json!({ "type": "string" }),
            Self::Int => json!({ "type": "integer" }),
            Self::Float => json!({ "type": "number" }),
            Self::Bool => json!({ "type": "boolean" }),
            Self::StrArray => json!({ "type": "array", "items": { "type": "string" } }),
            Self::IntArray => json!({ "type": "array", "items": { "type": "integer" } }),
            Self::Raw => json!({}),
        }
    }
}

/// Returns the declared arguments of the tool named `name`.
///
/// Each entry is `(argument name, JSON type, required)`.
#[must_use]
pub fn tool_args(name: &str) -> &'static [(&'static str, Arg, bool)] {
    match name {
        "help.getConfig" => &[],
        "auth.logOut" => &[],
        "account.getAuthorizations" => &[],
        "account.resetAuthorization" => &[("hash", Arg::Int, false)],
        "account.getPrivacy" => &[("key", Arg::Str, true)],
        "account.setPrivacy" => &[("key", Arg::Str, true), ("rule", Arg::Str, true)],
        "messages.getDialogs" => &[("limit", Arg::Int, false)],
        "messages.getHistory" => &[("peer", Arg::Str, true), ("limit", Arg::Int, false)],
        "messages.records" => &[
            ("peer", Arg::Str, true),
            ("topic", Arg::Int, false),
            ("limit", Arg::Int, false),
        ],
        "messages.fromLink" => &[("link", Arg::Str, true)],
        "messages.getReplies" => &[
            ("peer", Arg::Str, true),
            ("topic", Arg::Int, false),
            ("limit", Arg::Int, false),
        ],
        "messages.getForumTopics" => &[("peer", Arg::Str, true), ("limit", Arg::Int, false)],
        "messages.search" => &[
            ("peer", Arg::Str, true),
            ("query", Arg::Str, true),
            ("limit", Arg::Int, false),
        ],
        "messages.searchGlobal" => &[("query", Arg::Str, true), ("limit", Arg::Int, false)],
        "messages.getUnreadMentions" => &[("peer", Arg::Str, true), ("limit", Arg::Int, false)],
        "messages.getMessagesViews" => &[("peer", Arg::Str, true), ("ids", Arg::IntArray, true)],
        "messages.getMessages" => &[("ids", Arg::IntArray, true)],
        "messages.sendMessage" => &[
            ("peer", Arg::Str, true),
            ("text", Arg::Str, true),
            ("silent", Arg::Bool, false),
            ("no_webpage", Arg::Bool, false),
            ("schedule", Arg::Int, false),
            ("topic", Arg::Int, false),
            ("reply", Arg::Int, false),
        ],
        "messages.sendRichMessage" => &[
            ("peer", Arg::Str, true),
            ("markdown", Arg::Str, false),
            ("html", Arg::Str, false),
            ("blocks", Arg::Raw, false),
            ("silent", Arg::Bool, false),
            ("no_webpage", Arg::Bool, false),
            ("schedule", Arg::Int, false),
            ("topic", Arg::Int, false),
            ("reply", Arg::Int, false),
        ],
        "messages.sendMedia" => &[("peer", Arg::Str, true), ("emoticon", Arg::Str, true)],
        "messages.editMessage" => &[
            ("peer", Arg::Str, true),
            ("id", Arg::Int, false),
            ("text", Arg::Str, true),
        ],
        "messages.editRichMessage" => &[
            ("peer", Arg::Str, true),
            ("id", Arg::Int, false),
            ("markdown", Arg::Str, false),
            ("html", Arg::Str, false),
            ("blocks", Arg::Raw, false),
        ],
        "messages.deleteMessages" => &[("ids", Arg::IntArray, true), ("revoke", Arg::Bool, false)],
        "messages.forwardMessages" => &[
            ("from", Arg::Str, true),
            ("to", Arg::Str, true),
            ("ids", Arg::IntArray, true),
        ],
        "messages.readHistory" => &[("peer", Arg::Str, true), ("max_id", Arg::Int, false)],
        "messages.updatePinnedMessage" => &[
            ("peer", Arg::Str, true),
            ("id", Arg::Int, false),
            ("unpin", Arg::Bool, false),
        ],
        "messages.setTyping" => &[("peer", Arg::Str, true), ("action", Arg::Str, false)],
        "messages.saveDraft" => &[("peer", Arg::Str, true), ("text", Arg::Str, true)],
        "messages.sendReaction" => &[
            ("peer", Arg::Str, true),
            ("msg_id", Arg::Int, false),
            ("emoticon", Arg::Str, true),
        ],
        "messages.createChat" => &[("title", Arg::Str, true), ("users", Arg::StrArray, true)],
        "channels.createChannel" => &[
            ("title", Arg::Str, true),
            ("about", Arg::Str, false),
            ("broadcast", Arg::Bool, false),
            ("megagroup", Arg::Bool, false),
            ("forum", Arg::Bool, false),
        ],
        "channels.joinChannel" => &[("peer", Arg::Str, true)],
        "channels.leaveChannel" => &[("peer", Arg::Str, true)],
        "channels.deleteChannel" => &[("peer", Arg::Str, true)],
        "channels.editTitle" => &[("peer", Arg::Str, true), ("title", Arg::Str, true)],
        "channels.editAdmin" => &[
            ("peer", Arg::Str, true),
            ("user", Arg::Str, true),
            ("full", Arg::Bool, false),
            ("rank", Arg::Str, false),
        ],
        "channels.editBanned" => &[
            ("peer", Arg::Str, true),
            ("user", Arg::Str, true),
            ("banned", Arg::Bool, false),
            ("until", Arg::Int, false),
        ],
        "channels.getParticipants" => &[
            ("peer", Arg::Str, true),
            ("offset", Arg::Int, false),
            ("limit", Arg::Int, false),
        ],
        "channels.getAdminLog" => &[
            ("peer", Arg::Str, true),
            ("max_id", Arg::Int, false),
            ("min_id", Arg::Int, false),
            ("limit", Arg::Int, false),
        ],
        "channels.toggleSlowMode" => &[("peer", Arg::Str, true), ("seconds", Arg::Int, false)],
        "channels.toggleForum" => &[("peer", Arg::Str, true), ("enabled", Arg::Bool, false)],
        "messages.deleteHistory" => &[
            ("peer", Arg::Str, true),
            ("max_id", Arg::Int, false),
            ("revoke", Arg::Bool, false),
        ],
        "messages.markDialogUnread" => &[("peer", Arg::Str, true), ("unread", Arg::Bool, false)],
        "folders.editPeerFolders" => &[("peer", Arg::Str, true), ("folder_id", Arg::Int, false)],
        "contacts.getContacts" => &[("hash", Arg::Int, false)],
        "contacts.search" => &[("query", Arg::Str, true), ("limit", Arg::Int, false)],
        "contacts.addContact" => &[
            ("user", Arg::Str, true),
            ("first", Arg::Str, false),
            ("last", Arg::Str, false),
            ("phone", Arg::Str, false),
        ],
        "contacts.deleteContacts" => &[("users", Arg::StrArray, true)],
        "contacts.block" => &[("peer", Arg::Str, true)],
        "contacts.unblock" => &[("peer", Arg::Str, true)],
        "messages.getCommonChats" => &[("user", Arg::Str, true), ("limit", Arg::Int, false)],
        "account.updateProfile" => &[
            ("first", Arg::Str, false),
            ("last", Arg::Str, false),
            ("about", Arg::Str, false),
        ],
        "account.updateUsername" => &[("username", Arg::Str, true)],
        "messages.createForumTopic" => &[
            ("peer", Arg::Str, true),
            ("title", Arg::Str, true),
            ("emoji", Arg::Int, false),
        ],
        "messages.editForumTopic" => &[
            ("peer", Arg::Str, true),
            ("topic_id", Arg::Int, false),
            ("title", Arg::Str, false),
            ("closed", Arg::Bool, false),
        ],
        "messages.updatePinnedForumTopic" => &[
            ("peer", Arg::Str, true),
            ("topic_id", Arg::Int, false),
            ("pinned", Arg::Bool, false),
        ],
        "stories.sendStory" => &[
            ("peer", Arg::Str, false),
            ("url", Arg::Str, true),
            ("caption", Arg::Str, false),
            ("period", Arg::Int, false),
        ],
        "stories.getPeerStories" => &[("peer", Arg::Str, true)],
        "stories.getStoriesArchive" => &[("peer", Arg::Str, true), ("limit", Arg::Int, false)],
        "stories.readStories" => &[("peer", Arg::Str, true), ("max_id", Arg::Int, false)],
        "stories.sendReaction" => &[
            ("peer", Arg::Str, true),
            ("story_id", Arg::Int, false),
            ("emoticon", Arg::Str, true),
        ],
        "messages.getInlineBotResults" => &[("bot", Arg::Str, true), ("query", Arg::Str, true)],
        "messages.sendInlineBotResult" => &[
            ("peer", Arg::Str, true),
            ("query_id", Arg::Int, false),
            ("id", Arg::Str, true),
        ],
        "messages.getBotCallbackAnswer" => &[("peer", Arg::Str, true), ("msg_id", Arg::Int, false)],
        "account.getConnectedBots" => &[],
        "messages.getQuickReplies" => &[("hash", Arg::Int, false)],
        "account.getBusinessChatLinks" => &[],
        "account.resolveBusinessChatLink" => &[("slug", Arg::Str, true)],
        "updates.getDifference" => &[
            ("pts", Arg::Int, false),
            ("qts", Arg::Int, false),
            ("date", Arg::Int, false),
        ],
        "phone.discardCall" => &[
            ("call_id", Arg::Int, false),
            ("access_hash", Arg::Int, false),
            ("busy", Arg::Bool, false),
            ("duration", Arg::Int, false),
            ("video", Arg::Bool, false),
        ],
        "phone.joinGroupCall" => &[
            ("call_id", Arg::Int, false),
            ("access_hash", Arg::Int, false),
            ("params", Arg::Str, true),
            ("muted", Arg::Bool, false),
        ],
        "phone.leaveGroupCall" => &[
            ("call_id", Arg::Int, false),
            ("access_hash", Arg::Int, false),
            ("source", Arg::Int, false),
        ],
        "payments.getStarGifts" => &[("hash", Arg::Int, false)],
        "payments.getStarsGiftOptions" => &[],
        "payments.getSavedStarGifts" => &[("peer", Arg::Str, true), ("limit", Arg::Int, false)],
        "payments.getUniqueStarGift" => &[("slug", Arg::Str, true)],
        "payments.getStarGiftCollections" => &[("peer", Arg::Str, true), ("hash", Arg::Int, false)],
        "payments.saveStarGift" => &[
            ("slug", Arg::Str, false),
            ("msg_id", Arg::Int, false),
            ("unsave", Arg::Bool, false),
        ],
        "payments.convertStarGift" => &[("slug", Arg::Str, false), ("msg_id", Arg::Int, false)],
        "payments.upgradeStarGift" => &[
            ("slug", Arg::Str, false),
            ("msg_id", Arg::Int, false),
            ("keep_original", Arg::Bool, false),
        ],
        "payments.transferStarGift" => &[
            ("slug", Arg::Str, false),
            ("msg_id", Arg::Int, false),
            ("to", Arg::Str, true),
        ],
        "payments.displayStarGift" => &[("slug", Arg::Str, true), ("peer", Arg::Str, true)],
        "payments.deleteStarGift" => &[("slug", Arg::Str, false), ("msg_id", Arg::Int, false)],
        "wallet.getState" => &[],
        "wallet.getTransactions" => &[
            ("inbound", Arg::Bool, false),
            ("outbound", Arg::Bool, false),
            ("offset", Arg::Str, false),
            ("limit", Arg::Int, false),
        ],
        "wallet.sendTransfer" => &[
            ("user", Arg::Str, true),
            ("data", Arg::Str, true),
            ("random_id", Arg::Int, false),
        ],
        "payments.checkCanSendGift" => &[("gift_id", Arg::Int, false)],
        "payments.sendGift" => &[
            ("peer", Arg::Str, true),
            ("gift_id", Arg::Int, false),
            ("message", Arg::Str, false),
            ("hide_name", Arg::Bool, false),
            ("include_upgrade", Arg::Bool, false),
        ],
        "payments.sendGiftResale" => &[
            ("peer", Arg::Str, true),
            ("slug", Arg::Str, true),
            ("message", Arg::Str, false),
            ("ton", Arg::Bool, false),
            ("show_name", Arg::Bool, false),
        ],
        "messages.requestEncryption" => &[
            ("user", Arg::Str, true),
            ("g_a", Arg::Str, true),
            ("random_id", Arg::Int, false),
        ],
        "messages.acceptEncryption" => &[
            ("chat_id", Arg::Int, false),
            ("access_hash", Arg::Int, false),
            ("g_b", Arg::Str, true),
            ("key_fingerprint", Arg::Int, false),
        ],
        "messages.sendEncrypted" => &[
            ("chat_id", Arg::Int, false),
            ("access_hash", Arg::Int, false),
            ("random_id", Arg::Int, false),
            ("data", Arg::Str, true),
        ],
        "messages.sendEncryptedService" => &[
            ("chat_id", Arg::Int, false),
            ("access_hash", Arg::Int, false),
            ("random_id", Arg::Int, false),
            ("data", Arg::Str, true),
        ],
        "messages.sendVote" => &[
            ("peer", Arg::Str, true),
            ("msg_id", Arg::Int, false),
            ("options", Arg::StrArray, true),
        ],
        "messages.getPollResults" => &[
            ("peer", Arg::Str, true),
            ("msg_id", Arg::Int, false),
            ("poll_hash", Arg::Int, false),
        ],
        "messages.transcribeAudio" => &[("peer", Arg::Str, true), ("msg_id", Arg::Int, false)],
        "messages.getUnreadReactions" => &[("peer", Arg::Str, true), ("limit", Arg::Int, false)],
        "messages.readReactions" => &[("peer", Arg::Str, true)],
        "messages.getMessageReactionsList" => &[
            ("peer", Arg::Str, true),
            ("id", Arg::Int, false),
            ("limit", Arg::Int, false),
        ],
        "messages.sendPaidReaction" => &[
            ("peer", Arg::Str, true),
            ("msg_id", Arg::Int, false),
            ("count", Arg::Int, false),
            ("random_id", Arg::Int, false),
        ],
        "messages.setGameScore" => &[
            ("peer", Arg::Str, true),
            ("user", Arg::Str, true),
            ("id", Arg::Int, false),
            ("score", Arg::Int, false),
            ("edit", Arg::Bool, false),
        ],
        "messages.getGameHighScores" => &[
            ("peer", Arg::Str, true),
            ("user", Arg::Str, true),
            ("id", Arg::Int, false),
        ],
        "bots.setBotCommands" => &[("commands", Arg::Raw, true)],
        "bots.getBotCommands" => &[],
        "bots.resetBotCommands" => &[],
        "bots.setBotMenuButton" => &[
            ("user", Arg::Str, true),
            ("kind", Arg::Str, true),
            ("url", Arg::Str, false),
            ("text", Arg::Str, false),
        ],
        "bots.getBotMenuButton" => &[("user", Arg::Str, true)],
        "payments.getStarsStatus" => &[("peer", Arg::Str, true)],
        "payments.getStarsTransactions" => &[("peer", Arg::Str, true), ("limit", Arg::Int, false)],
        "payments.getStarsRevenueStats" => &[("peer", Arg::Str, true)],
        "payments.getStarsRevenueWithdrawalUrl" => &[
            ("peer", Arg::Str, true),
            ("amount", Arg::Int, false),
            ("password", Arg::Str, false),
        ],
        "stories.incrementStoryViews" => &[("peer", Arg::Str, true), ("ids", Arg::IntArray, true)],
        "stories.getStoriesViews" => &[("peer", Arg::Str, true), ("ids", Arg::IntArray, true)],
        "premium.getBoostsStatus" => &[("peer", Arg::Str, true)],
        "premium.getBoostsList" => &[("peer", Arg::Str, true), ("limit", Arg::Int, false)],
        "premium.getMyBoosts" => &[],
        "premium.applyBoost" => &[("peer", Arg::Str, true), ("slots", Arg::IntArray, true)],
        "premium.getUserBoosts" => &[("peer", Arg::Str, true), ("user", Arg::Str, true)],
        "account.getNotifySettings" => &[("peer", Arg::Str, false)],
        "account.updateNotifySettings" => &[
            ("peer", Arg::Str, false),
            ("mute_until", Arg::Int, false),
            ("silent", Arg::Bool, false),
        ],
        "users.getFullUser" => &[("peer", Arg::Str, true)],
        "stats.getBroadcastStats" => &[("peer", Arg::Str, true), ("dark", Arg::Bool, false)],
        "stats.getMegagroupStats" => &[("peer", Arg::Str, true), ("dark", Arg::Bool, false)],
        "messages.exportChatInvite" => &[("peer", Arg::Str, true)],
        "messages.getExportedChatInvites" => &[
            ("peer", Arg::Str, true),
            ("revoked", Arg::Bool, false),
            ("limit", Arg::Int, false),
        ],
        "messages.getExportedChatInvite" => &[("peer", Arg::Str, true), ("link", Arg::Str, true)],
        "messages.editExportedChatInvite" => &[("peer", Arg::Str, true), ("link", Arg::Str, true)],
        "messages.deleteExportedChatInvite" => {
            &[("peer", Arg::Str, true), ("link", Arg::Str, true)]
        }
        "messages.importChatInvite" => &[("hash", Arg::Str, true)],
        "messages.checkChatInvite" => &[("hash", Arg::Str, true)],
        "messages.getChatInviteImporters" => &[
            ("peer", Arg::Str, true),
            ("link", Arg::Str, false),
            ("requested", Arg::Bool, false),
            ("limit", Arg::Int, false),
        ],
        "messages.hideChatJoinRequest" => &[
            ("peer", Arg::Str, true),
            ("user", Arg::Str, true),
            ("approve", Arg::Bool, false),
        ],
        "messages.hideAllChatJoinRequests" => &[
            ("peer", Arg::Str, true),
            ("link", Arg::Str, false),
            ("approve", Arg::Bool, false),
        ],
        "messages.getScheduledHistory" => &[("peer", Arg::Str, true), ("hash", Arg::Int, false)],
        "messages.getScheduledMessages" => {
            &[("peer", Arg::Str, true), ("ids", Arg::IntArray, true)]
        }
        "messages.sendScheduledMessages" => {
            &[("peer", Arg::Str, true), ("ids", Arg::IntArray, true)]
        }
        "messages.deleteScheduledMessages" => {
            &[("peer", Arg::Str, true), ("ids", Arg::IntArray, true)]
        }
        "messages.sendPoll" => &[
            ("peer", Arg::Str, true),
            ("answers", Arg::StrArray, true),
            ("question", Arg::Str, true),
            ("multiple_choice", Arg::Bool, false),
            ("quiz", Arg::Bool, false),
            ("public_voters", Arg::Bool, false),
        ],
        "messages.sendGeo" => &[
            ("peer", Arg::Str, true),
            ("lat", Arg::Float, false),
            ("long", Arg::Float, false),
        ],
        "messages.sendVenue" => &[
            ("peer", Arg::Str, true),
            ("lat", Arg::Float, false),
            ("long", Arg::Float, false),
            ("title", Arg::Str, true),
            ("address", Arg::Str, false),
        ],
        "messages.sendContact" => &[
            ("peer", Arg::Str, true),
            ("phone", Arg::Str, true),
            ("first_name", Arg::Str, false),
            ("last_name", Arg::Str, false),
        ],
        "messages.sendUrl" => &[
            ("peer", Arg::Str, true),
            ("url", Arg::Str, true),
            ("as_document", Arg::Bool, false),
            ("caption", Arg::Str, false),
        ],
        "media.sendFile" => &[
            ("peer", Arg::Str, true),
            ("path", Arg::Str, true),
            ("caption", Arg::Str, false),
            ("silent", Arg::Bool, false),
        ],
        "media.sendMarkdownFile" => &[
            ("peer", Arg::Str, true),
            ("path", Arg::Str, true),
            ("split", Arg::Bool, false),
            ("limit", Arg::Int, false),
            ("silent", Arg::Bool, false),
            ("no_webpage", Arg::Bool, false),
            ("schedule", Arg::Int, false),
            ("topic", Arg::Int, false),
            ("reply", Arg::Int, false),
        ],
        "media.download" => &[("id", Arg::Int, true), ("path", Arg::Str, true)],
        "messages.sendEncryptedFile" => &[
            ("chat_id", Arg::Int, false),
            ("chat_access_hash", Arg::Int, false),
            ("file_id", Arg::Int, false),
            ("file_access_hash", Arg::Int, false),
            ("data", Arg::Str, true),
            ("random_id", Arg::Int, false),
        ],
        "messages.requestWebView" => &[
            ("peer", Arg::Str, true),
            ("bot", Arg::Str, true),
            ("url", Arg::Str, false),
            ("start_param", Arg::Str, false),
        ],
        "messages.requestSimpleWebView" => &[
            ("bot", Arg::Str, true),
            ("url", Arg::Str, false),
            ("start_param", Arg::Str, false),
        ],
        "messages.prolongWebView" => &[
            ("peer", Arg::Str, true),
            ("bot", Arg::Str, true),
            ("query_id", Arg::Int, false),
        ],
        "messages.sendGame" => &[
            ("peer", Arg::Str, true),
            ("bot", Arg::Str, true),
            ("short_name", Arg::Str, true),
        ],
        "messages.requestAppWebView" => &[
            ("peer", Arg::Str, true),
            ("bot", Arg::Str, true),
            ("short_name", Arg::Str, true),
            ("start_param", Arg::Str, false),
        ],
        "account.updateBusinessIntro" => {
            &[("title", Arg::Str, false), ("description", Arg::Str, false)]
        }
        "account.updateBusinessLocation" => &[
            ("lat", Arg::Float, false),
            ("long", Arg::Float, false),
            ("address", Arg::Str, false),
        ],
        "account.updateBusinessWorkHours" => &[
            ("weekly", Arg::Str, false),
            ("clear", Arg::Bool, false),
            ("timezone", Arg::Str, false),
        ],
        "account.updateBusinessGreetingMessage" => &[
            ("clear", Arg::Bool, false),
            ("shortcut_id", Arg::Int, false),
            ("no_activity_days", Arg::Int, false),
        ],
        "account.updateBusinessAwayMessage" => &[
            ("clear", Arg::Bool, false),
            ("shortcut_id", Arg::Int, false),
            ("offline_only", Arg::Bool, false),
        ],
        "messages.editChatAbout" => &[("peer", Arg::Str, true), ("about", Arg::Str, true)],
        "account.getPassword" => &[],
        "account.getPasswordSettings" => &[],
        "account.updatePasswordSettings" => {
            &[("new_password", Arg::Str, false), ("hint", Arg::Str, false)]
        }
        "help.getAppConfig" => &[("hash", Arg::Int, false)],
        "help.getNearestDc" => &[],
        "help.getCdnConfig" => &[],
        "messages.getPinnedDialogs" => &[("folder_id", Arg::Int, false)],
        "channels.getFullChannel" => &[("peer", Arg::Str, true)],
        "messages.getFullChat" => &[("chat_id", Arg::Int, false)],
        "messages.getMessageEditData" => &[("peer", Arg::Str, true), ("id", Arg::Int, false)],
        "photos.getUserPhotos" => &[
            ("peer", Arg::Str, true),
            ("offset", Arg::Int, false),
            ("max_id", Arg::Int, false),
            ("limit", Arg::Int, false),
        ],
        "messages.getPeerDialogs" => &[("peers", Arg::StrArray, true)],
        "messages.getStickerSet" => &[("hash", Arg::Int, false)],
        "messages.getAllStickers" => &[("hash", Arg::Int, false)],
        "messages.searchStickerSets" => &[("q", Arg::Str, true), ("hash", Arg::Int, false)],
        "tl.invoke" => &[("method", Arg::Str, true)],
        "tl.call" => &[("method", Arg::Str, true), ("params", Arg::Raw, false)],
        "tl.methods" => &[("query", Arg::Str, false), ("limit", Arg::Int, false)],
        "tl.describe" => &[("name", Arg::Str, true)],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::{Arg, tool_args};

    #[test]
    fn known_tools_declare_their_arguments() {
        let send = tool_args("messages.sendMessage");
        assert!(send.contains(&("peer", Arg::Str, true)));
        assert!(send.contains(&("text", Arg::Str, true)));
        assert!(send.contains(&("schedule", Arg::Int, false)));

        let link = tool_args("messages.fromLink");
        assert_eq!(link, &[("link", Arg::Str, true)]);

        let send_rich = tool_args("messages.sendRichMessage");
        assert!(send_rich.contains(&("markdown", Arg::Str, false)));
        assert!(send_rich.contains(&("blocks", Arg::Raw, false)));
        assert!(tool_args("messages.editRichMessage").contains(&("markdown", Arg::Str, false)));

        let send_markdown = tool_args("media.sendMarkdownFile");
        assert!(send_markdown.contains(&("path", Arg::Str, true)));
        assert!(send_markdown.contains(&("split", Arg::Bool, false)));
    }

    #[test]
    fn file_tools_declare_their_arguments() {
        let send = tool_args("media.sendFile");
        assert!(send.contains(&("peer", Arg::Str, true)));
        assert!(send.contains(&("path", Arg::Str, true)));
        assert!(send.contains(&("silent", Arg::Bool, false)));

        let download = tool_args("media.download");
        assert!(download.contains(&("id", Arg::Int, true)));
        assert!(download.contains(&("path", Arg::Str, true)));
    }

    #[test]
    fn unknown_tools_have_no_arguments() {
        assert!(tool_args("nope.nope").is_empty());
    }

    #[test]
    fn argument_types_map_to_json_schema() {
        assert_eq!(Arg::Int.schema()["type"], "integer");
        assert_eq!(Arg::StrArray.schema()["items"]["type"], "string");
        assert!(Arg::Raw.schema().is_object());
    }
}
