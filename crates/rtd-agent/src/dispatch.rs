//! Maps MCP tool names to operations.
//!
//! Each registered tool is dispatched here: the JSON arguments are parsed into
//! the operation's parameters, peer arguments are resolved to `InputPeer`s, and
//! the result is rendered as JSON text.

use serde_json::Value;

use rtd_client::rich::RichMessage;
use rtd_tg::{
    BotCommand, BotMenuButton, InputChannel, InputEncryptedChat, InputEncryptedFile,
    InputGroupCall, InputMedia, InputNotifyPeer, InputPeer, InputPhoneCall, InputPrivacyRule,
    InputSavedStarGift, InputStickerSet, InputUser, PhoneCallDiscardReason,
};

use crate::ops::{self, Invoker};

/// Dispatches a `tools/call`, returning the result as JSON text.
///
/// # Errors
///
/// Returns a human-readable message when the tool is unknown, its arguments are
/// invalid, or the operation fails.
pub fn call(tool: &str, args: &Value, invoker: &mut impl Invoker) -> Result<String, String> {
    dispatch(tool, args, invoker).map_err(structured_error)
}

/// Runs one tool, returning its JSON text.
fn dispatch(tool: &str, args: &Value, invoker: &mut impl Invoker) -> Result<String, String> {
    if let Some(text) = local_tool(tool, args)? {
        return Ok(text);
    }
    if tool == "tl.call" {
        return tl_call(args, invoker);
    }
    if tool == "messages.records" {
        let peer = peer(args, "peer", invoker)?;
        let limit = i32_arg(args, "limit", 20);
        let object = match opt_i32(args, "topic") {
            Some(topic) => ops::get_replies(invoker, peer, topic, limit),
            None => ops::get_history(invoker, peer, limit),
        }
        .map_err(|error| error.to_string())?;
        return serde_json::to_string_pretty(&crate::records::message_records(&object))
            .map_err(|error| error.to_string());
    }
    if tool == "messages.fromLink" {
        return message_from_link(args, invoker);
    }
    if tool == "media.download" {
        let id = i32_arg(args, "id", 0);
        let path = str_arg(args, "path")?;
        let bytes = ops::download_media(invoker, id, &path).map_err(|error| error.to_string())?;
        return Ok(serde_json::json!({ "path": path, "bytes": bytes }).to_string());
    }
    if tool == "media.sendMarkdownFile" {
        return send_markdown_file(args, invoker);
    }
    let object = run(tool, args, invoker)?;
    Ok(rtd_client::json::format(&object))
}

/// Renders a flood-wait error as structured JSON carrying its `retry_after`.
fn structured_error(message: String) -> String {
    match flood_wait_seconds(&message) {
        Some(retry_after) => serde_json::json!({
            "error": "FLOOD_WAIT",
            "retry_after": retry_after,
            "message": message,
        })
        .to_string(),
        None => message,
    }
}

/// Parses a `FLOOD_WAIT_<seconds>` retry duration from an error message.
fn flood_wait_seconds(message: &str) -> Option<u32> {
    let rest = message.split("FLOOD_WAIT_").nth(1)?;
    rest.chars()
        .take_while(char::is_ascii_digit)
        .collect::<String>()
        .parse()
        .ok()
}

/// Resolves a private-post link and returns the referenced message as curated
/// records.
fn message_from_link(args: &Value, invoker: &mut impl Invoker) -> Result<String, String> {
    let target = str_arg(args, "link")?;
    let post = rtd_client::parse_private_post(&target)
        .ok_or_else(|| format!("not a private-post link: {target:?}"))?;
    let post_id = post
        .post_id
        .ok_or_else(|| "private-post link has no message id".to_owned())?;
    let object = ops::messages_from_link(invoker, post.channel_id, post_id)
        .map_err(|error| error.to_string())?;
    serde_json::to_string_pretty(&crate::records::message_records(&object))
        .map_err(|error| error.to_string())
}

/// Reads a local Markdown file and sends it as rich text, returning the number
/// of parts and their message ids.
fn send_markdown_file(args: &Value, invoker: &mut impl Invoker) -> Result<String, String> {
    let peer = peer(args, "peer", invoker)?;
    let path = str_arg(args, "path")?;
    let split = opt_bool(args, "split").unwrap_or(true);
    let limit = usize::try_from(i32_arg(args, "limit", 8000).max(1)).unwrap_or(8000);
    let sent = ops::send_markdown_file(invoker, peer, &path, send_options(args), split, limit)
        .map_err(|error| error.to_string())?;
    serde_json::to_string_pretty(&serde_json::json!({
        "path": path,
        "parts": sent.parts,
        "message_ids": sent.message_ids,
    }))
    .map_err(|error| error.to_string())
}

/// Builds the send options shared by the text and rich send commands.
fn send_options(args: &Value) -> ops::SendOptions {
    ops::SendOptions {
        silent: bool_arg(args, "silent"),
        no_webpage: bool_arg(args, "no_webpage"),
        schedule_date: opt_i32(args, "schedule"),
        reply_to: reply_to(opt_i32(args, "topic"), opt_i32(args, "reply")),
    }
}

/// Builds a rich message from exactly one of `markdown`, `html` or `blocks`.
fn rich_arg(args: &Value) -> Result<RichMessage, String> {
    let markdown = opt_str(args, "markdown").filter(|text| !text.is_empty());
    let html = opt_str(args, "html").filter(|text| !text.is_empty());
    let blocks = args.get("blocks").filter(|value| !value.is_null());
    let named =
        u8::from(markdown.is_some()) + u8::from(html.is_some()) + u8::from(blocks.is_some());
    if named != 1 {
        return Err("provide exactly one of markdown, html or blocks".to_owned());
    }
    if let Some(text) = markdown {
        return Ok(RichMessage::markdown(text));
    }
    if let Some(text) = html {
        return Ok(RichMessage::html(text));
    }
    let items = blocks
        .and_then(Value::as_array)
        .ok_or_else(|| "blocks must be an array of page blocks".to_owned())?;
    let mut pages = Vec::with_capacity(items.len());
    for item in items {
        match rtd_json::decode_object(item).map_err(|error| error.to_string())? {
            rtd_tg::Object::PageBlock(block) => pages.push(*block),
            other => {
                return Err(format!(
                    "blocks items must be page blocks, got {}",
                    rtd_client::json::describe(&other)
                ));
            }
        }
    }
    Ok(RichMessage::blocks(pages))
}

/// Invokes an arbitrary method from named JSON, rendering a named-JSON result
/// (objects, and bare vectors as a JSON array).
fn tl_call(args: &Value, invoker: &mut impl Invoker) -> Result<String, String> {
    let name = str_arg(args, "method")?;
    let params = args.get("params").cloned().unwrap_or(Value::Null);
    let value = named_method(&name, params)?;
    let method = rtd_json::decode_method(&value).map_err(|error| error.to_string())?;
    let result = invoker
        .invoke_result(method)
        .map_err(|error| error.to_string())?;
    render_result(result)
}

/// Renders an invoke result as pretty named JSON.
fn render_result(result: rtd_client::InvokeResult) -> Result<String, String> {
    match result {
        rtd_client::InvokeResult::Object(object) => {
            let value = rtd_json::encode_object(&object).map_err(|error| error.to_string())?;
            serde_json::to_string_pretty(&value).map_err(|error| error.to_string())
        }
        rtd_client::InvokeResult::Vector(items) => {
            let mut values = Vec::with_capacity(items.len());
            for object in &items {
                values.push(rtd_json::encode_object(object).map_err(|error| error.to_string())?);
            }
            serde_json::to_string_pretty(&Value::Array(values)).map_err(|error| error.to_string())
        }
    }
}

/// Handles offline discovery tools that need no connection.
fn local_tool(tool: &str, args: &Value) -> Result<Option<String>, String> {
    let text = match tool {
        "tl.methods" => {
            let query = opt_str(args, "query").unwrap_or_default();
            let limit = usize::try_from(i32_arg(args, "limit", 40).clamp(1, 200)).unwrap_or(40);
            serde_json::to_string_pretty(&rtd_json::search_methods(&query, limit))
                .map_err(|error| error.to_string())?
        }
        "tl.describe" => {
            let name = str_arg(args, "name")?;
            let value = rtd_json::describe(&name)
                .ok_or_else(|| format!("unknown method or type {name:?}"))?;
            serde_json::to_string_pretty(&value).map_err(|error| error.to_string())?
        }
        _ => return Ok(None),
    };
    Ok(Some(text))
}

/// Runs the operation named `tool`, returning its result object.
fn run(tool: &str, args: &Value, invoker: &mut impl Invoker) -> Result<rtd_tg::Object, String> {
    match tool {
        "help.getConfig" => call0(ops::get_config(invoker)),
        "auth.logOut" => call0(ops::log_out(invoker)),
        "account.getAuthorizations" => call0(ops::get_authorizations(invoker)),
        "account.resetAuthorization" => {
            call0(ops::reset_authorization(invoker, i64_arg(args, "hash", 0)))
        }
        "account.getPrivacy" => {
            let key = privacy_key(&str_arg(args, "key")?)?;
            call0(ops::get_privacy(invoker, key))
        }
        "account.setPrivacy" => {
            let key = privacy_key(&str_arg(args, "key")?)?;
            let rules = vec![privacy_rule(&str_arg(args, "rule")?)?];
            call0(ops::set_privacy(invoker, key, rules))
        }
        "messages.getDialogs" => call0(ops::get_dialogs(invoker, i32_arg(args, "limit", 20))),
        "messages.getHistory" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::get_history(invoker, peer, i32_arg(args, "limit", 20)))
        }
        "messages.getReplies" => {
            let peer = peer(args, "peer", invoker)?;
            let topic = i32_arg(args, "topic", 0);
            call0(ops::get_replies(
                invoker,
                peer,
                topic,
                i32_arg(args, "limit", 20),
            ))
        }
        "messages.getForumTopics" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::get_forum_topics(
                invoker,
                peer,
                i32_arg(args, "limit", 20),
            ))
        }
        "messages.search" => {
            let peer = peer(args, "peer", invoker)?;
            let query = str_arg(args, "query")?;
            call0(ops::search(
                invoker,
                peer,
                &query,
                i32_arg(args, "limit", 20),
            ))
        }
        "messages.searchGlobal" => {
            let query = str_arg(args, "query")?;
            call0(ops::search_global(
                invoker,
                &query,
                i32_arg(args, "limit", 20),
            ))
        }
        "messages.getUnreadMentions" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::get_unread_mentions(
                invoker,
                peer,
                i32_arg(args, "limit", 20),
            ))
        }
        "messages.getMessagesViews" => {
            let peer = peer(args, "peer", invoker)?;
            let ids = vec_i32(args, "ids")?;
            call0(ops::get_messages_views(invoker, peer, ids))
        }
        "messages.getMessages" => call0(ops::get_messages(invoker, vec_i32(args, "ids")?)),
        "messages.sendMessage" => {
            let peer = peer(args, "peer", invoker)?;
            let text = str_arg(args, "text")?;
            call0(ops::send_text(invoker, peer, &text, send_options(args)))
        }
        "messages.sendRichMessage" => {
            let peer = peer(args, "peer", invoker)?;
            let rich = rich_arg(args)?;
            call0(ops::send_rich(invoker, peer, rich, send_options(args)))
        }
        "messages.editMessage" => {
            let peer = peer(args, "peer", invoker)?;
            let id = i32_arg(args, "id", 0);
            let text = str_arg(args, "text")?;
            call0(ops::edit_message(invoker, peer, id, &text))
        }
        "messages.editRichMessage" => {
            let peer = peer(args, "peer", invoker)?;
            let id = i32_arg(args, "id", 0);
            let rich = rich_arg(args)?;
            call0(ops::edit_rich(invoker, peer, id, rich))
        }
        "messages.deleteMessages" => {
            let ids = vec_i32(args, "ids")?;
            call0(ops::delete_messages(invoker, ids, bool_arg(args, "revoke")))
        }
        "messages.forwardMessages" => {
            let from = peer(args, "from", invoker)?;
            let to = peer(args, "to", invoker)?;
            let ids = vec_i32(args, "ids")?;
            call0(ops::forward_messages(invoker, from, to, ids))
        }
        "messages.readHistory" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::read_history(invoker, peer, i32_arg(args, "max_id", 0)))
        }
        "messages.updatePinnedMessage" => {
            let peer = peer(args, "peer", invoker)?;
            let id = i32_arg(args, "id", 0);
            call0(ops::update_pinned_message(
                invoker,
                peer,
                id,
                bool_arg(args, "unpin"),
            ))
        }
        "messages.setTyping" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::set_typing(invoker, peer, typing_action(args)))
        }
        "messages.saveDraft" => {
            let peer = peer(args, "peer", invoker)?;
            let text = str_arg(args, "text")?;
            call0(ops::save_draft(invoker, peer, &text))
        }
        "messages.sendReaction" => {
            let peer = peer(args, "peer", invoker)?;
            let msg_id = i32_arg(args, "msg_id", 0);
            let emoticon = str_arg(args, "emoticon")?;
            call0(ops::send_reaction(invoker, peer, msg_id, &emoticon))
        }
        "messages.createChat" => {
            let title = str_arg(args, "title")?;
            let users = users_arg(args, "users", invoker)?;
            call0(ops::create_group(invoker, &title, users))
        }
        "channels.createChannel" => {
            let title = str_arg(args, "title")?;
            let about = opt_str(args, "about").unwrap_or_default();
            let broadcast = bool_arg(args, "broadcast");
            let megagroup = bool_arg(args, "megagroup") || !broadcast;
            let forum = bool_arg(args, "forum");
            call0(ops::create_channel(
                invoker, &title, &about, broadcast, megagroup, forum,
            ))
        }
        "channels.joinChannel" => {
            let channel = channel(args, "peer", invoker)?;
            call0(ops::join_channel(invoker, channel))
        }
        "channels.leaveChannel" => {
            let channel = channel(args, "peer", invoker)?;
            call0(ops::leave_channel(invoker, channel))
        }
        "channels.deleteChannel" => {
            let channel = channel(args, "peer", invoker)?;
            call0(ops::delete_channel(invoker, channel))
        }
        "channels.editTitle" => {
            let channel = channel(args, "peer", invoker)?;
            let title = str_arg(args, "title")?;
            call0(ops::edit_channel_title(invoker, channel, &title))
        }
        "channels.editAdmin" => {
            let channel = channel(args, "peer", invoker)?;
            let user = user(args, "user", invoker)?;
            call0(ops::edit_admin(
                invoker,
                channel,
                user,
                bool_arg(args, "full"),
                opt_str(args, "rank"),
            ))
        }
        "channels.editBanned" => {
            let channel = channel(args, "peer", invoker)?;
            let participant = peer(args, "user", invoker)?;
            call0(ops::edit_banned(
                invoker,
                channel,
                participant,
                bool_arg(args, "banned"),
                i32_arg(args, "until", 0),
            ))
        }
        "channels.getParticipants" => {
            let channel = channel(args, "peer", invoker)?;
            call0(ops::get_participants(
                invoker,
                channel,
                i32_arg(args, "offset", 0),
                i32_arg(args, "limit", 20),
            ))
        }
        "channels.getAdminLog" => {
            let channel = channel(args, "peer", invoker)?;
            call0(ops::get_admin_log(
                invoker,
                channel,
                i64_arg(args, "max_id", 0),
                i64_arg(args, "min_id", 0),
                i32_arg(args, "limit", 20),
            ))
        }
        "channels.toggleSlowMode" => {
            let channel = channel(args, "peer", invoker)?;
            call0(ops::toggle_slow_mode(
                invoker,
                channel,
                i32_arg(args, "seconds", 0),
            ))
        }
        "channels.toggleForum" => {
            let channel = channel(args, "peer", invoker)?;
            call0(ops::toggle_forum(
                invoker,
                channel,
                bool_arg(args, "enabled"),
            ))
        }
        "messages.deleteHistory" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::delete_history(
                invoker,
                peer,
                i32_arg(args, "max_id", 0),
                bool_arg(args, "revoke"),
            ))
        }
        "messages.markDialogUnread" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::mark_dialog_unread(
                invoker,
                peer,
                bool_arg(args, "unread"),
            ))
        }
        "folders.editPeerFolders" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::edit_peer_folders(
                invoker,
                peer,
                i32_arg(args, "folder_id", 0),
            ))
        }
        "contacts.getContacts" => call0(ops::get_contacts(invoker, i64_arg(args, "hash", 0))),
        "contacts.search" => {
            let query = str_arg(args, "query")?;
            call0(ops::search_contacts(
                invoker,
                &query,
                i32_arg(args, "limit", 20),
            ))
        }
        "contacts.addContact" => {
            let user = user(args, "user", invoker)?;
            let first = opt_str(args, "first").unwrap_or_default();
            let last = opt_str(args, "last").unwrap_or_default();
            let phone = opt_str(args, "phone").unwrap_or_default();
            call0(ops::add_contact(invoker, user, &first, &last, &phone))
        }
        "contacts.deleteContacts" => {
            let users = users_arg(args, "users", invoker)?;
            call0(ops::delete_contacts(invoker, users))
        }
        "contacts.block" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::block(invoker, peer))
        }
        "contacts.unblock" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::unblock(invoker, peer))
        }
        "messages.getCommonChats" => {
            let user = user(args, "user", invoker)?;
            call0(ops::get_common_chats(
                invoker,
                user,
                i32_arg(args, "limit", 20),
            ))
        }
        "account.updateProfile" => call0(ops::update_profile(
            invoker,
            opt_str(args, "first"),
            opt_str(args, "last"),
            opt_str(args, "about"),
        )),
        "account.updateUsername" => {
            let username = str_arg(args, "username")?;
            call0(ops::update_username(invoker, &username))
        }
        "messages.createForumTopic" => {
            let peer = peer(args, "peer", invoker)?;
            let title = str_arg(args, "title")?;
            call0(ops::create_topic(
                invoker,
                peer,
                &title,
                opt_i64(args, "emoji"),
            ))
        }
        "messages.editForumTopic" => {
            let peer = peer(args, "peer", invoker)?;
            let topic_id = i32_arg(args, "topic_id", 0);
            call0(ops::edit_topic(
                invoker,
                peer,
                topic_id,
                opt_str(args, "title"),
                opt_bool(args, "closed"),
            ))
        }
        "messages.updatePinnedForumTopic" => {
            let peer = peer(args, "peer", invoker)?;
            let topic_id = i32_arg(args, "topic_id", 0);
            call0(ops::pin_topic(
                invoker,
                peer,
                topic_id,
                bool_arg(args, "pinned"),
            ))
        }
        "stories.getPeerStories" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::get_peer_stories(invoker, peer))
        }
        "stories.getStoriesArchive" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::get_stories_archive(
                invoker,
                peer,
                i32_arg(args, "limit", 20),
            ))
        }
        "stories.readStories" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::read_stories(invoker, peer, i32_arg(args, "max_id", 0)))
        }
        "stories.sendReaction" => {
            let peer = peer(args, "peer", invoker)?;
            let story_id = i32_arg(args, "story_id", 0);
            let emoticon = str_arg(args, "emoticon")?;
            call0(ops::react_story(invoker, peer, story_id, &emoticon))
        }
        "messages.getInlineBotResults" => {
            let bot = user(args, "bot", invoker)?;
            let query = str_arg(args, "query")?;
            let peer = InputPeer::InputPeerSelf;
            call0(ops::inline_query(invoker, bot, peer, &query))
        }
        "messages.sendInlineBotResult" => {
            let peer = peer(args, "peer", invoker)?;
            let query_id = i64_arg(args, "query_id", 0);
            let id = str_arg(args, "id")?;
            call0(ops::send_inline_result(invoker, peer, query_id, &id))
        }
        "messages.getBotCallbackAnswer" => {
            let peer = peer(args, "peer", invoker)?;
            let msg_id = i32_arg(args, "msg_id", 0);
            call0(ops::request_callback_answer(invoker, peer, msg_id, None))
        }
        "account.getConnectedBots" => call0(ops::get_connected_bots(invoker)),
        "messages.getQuickReplies" => {
            call0(ops::get_quick_replies(invoker, i64_arg(args, "hash", 0)))
        }
        "account.getBusinessChatLinks" => call0(ops::get_business_chat_links(invoker)),
        "account.resolveBusinessChatLink" => {
            let slug = str_arg(args, "slug")?;
            call0(ops::resolve_business_chat_link(invoker, &slug))
        }
        "updates.getDifference" => call0(ops::get_difference(
            invoker,
            i32_arg(args, "pts", 0),
            i32_arg(args, "qts", 0),
            i32_arg(args, "date", 0),
        )),
        "phone.discardCall" => {
            let peer = InputPhoneCall {
                id: i64_arg(args, "call_id", 0),
                access_hash: i64_arg(args, "access_hash", 0),
            };
            let reason = if bool_arg(args, "busy") {
                PhoneCallDiscardReason::PhoneCallDiscardReasonBusy
            } else {
                PhoneCallDiscardReason::PhoneCallDiscardReasonHangup
            };
            call0(ops::discard_call(
                invoker,
                peer,
                i32_arg(args, "duration", 0),
                reason,
                bool_arg(args, "video"),
            ))
        }
        "phone.leaveGroupCall" => {
            let call = InputGroupCall::InputGroupCall {
                id: i64_arg(args, "call_id", 0),
                access_hash: i64_arg(args, "access_hash", 0),
            };
            call0(ops::leave_group_call(
                invoker,
                call,
                i32_arg(args, "source", 0),
            ))
        }
        "phone.joinGroupCall" => {
            let call = InputGroupCall::InputGroupCall {
                id: i64_arg(args, "call_id", 0),
                access_hash: i64_arg(args, "access_hash", 0),
            };
            let params = str_arg(args, "params")?;
            call0(ops::join_group_call(
                invoker,
                call,
                InputPeer::InputPeerSelf,
                &params,
                bool_arg(args, "muted"),
            ))
        }
        "payments.getStarGifts" => call0(ops::get_star_gifts(invoker, i32_arg(args, "hash", 0))),
        "payments.getStarsGiftOptions" => call0(ops::get_stars_gift_options(invoker)),
        "payments.getSavedStarGifts" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::get_saved_star_gifts(
                invoker,
                peer,
                i32_arg(args, "limit", 20),
            ))
        }
        "payments.getUniqueStarGift" => {
            let slug = str_arg(args, "slug")?;
            call0(ops::get_unique_star_gift(invoker, &slug))
        }
        "payments.getStarGiftCollections" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::get_star_gift_collections(
                invoker,
                peer,
                i64_arg(args, "hash", 0),
            ))
        }
        "payments.saveStarGift" => {
            let gift = saved_gift(args)?;
            call0(ops::save_star_gift(invoker, gift, bool_arg(args, "unsave")))
        }
        "payments.convertStarGift" => {
            let gift = saved_gift(args)?;
            call0(ops::convert_star_gift(invoker, gift))
        }
        "payments.upgradeStarGift" => {
            let gift = saved_gift(args)?;
            call0(ops::upgrade_star_gift(
                invoker,
                gift,
                bool_arg(args, "keep_original"),
            ))
        }
        "payments.transferStarGift" => {
            let gift = saved_gift(args)?;
            let to = peer(args, "to", invoker)?;
            call0(ops::transfer_star_gift(invoker, gift, to))
        }
        "payments.displayStarGift" => {
            let slug = str_arg(args, "slug")?;
            let target = if args.get("peer").is_some() {
                Some(peer(args, "peer", invoker)?)
            } else {
                None
            };
            call0(ops::display_star_gift(invoker, &slug, target))
        }
        "payments.deleteStarGift" => {
            let gift = saved_gift(args)?;
            call0(ops::delete_star_gift(invoker, gift))
        }
        "wallet.getState" => call0(ops::wallet_get_state(invoker)),
        "wallet.getTransactions" => call0(ops::wallet_get_transactions(
            invoker,
            bool_arg(args, "inbound"),
            bool_arg(args, "outbound"),
            &opt_str(args, "offset").unwrap_or_default(),
            i32_arg(args, "limit", 20),
        )),
        "wallet.sendTransfer" => {
            let user = user(args, "user", invoker)?;
            let data = rtd_client::json::base64_decode(&str_arg(args, "data")?)
                .ok_or("data must be base64")?;
            call0(ops::wallet_send_transfer(
                invoker,
                user,
                i64_arg(args, "random_id", 0),
                data,
            ))
        }
        "payments.checkCanSendGift" => call0(ops::check_can_send_gift(
            invoker,
            i64_arg(args, "gift_id", 0),
        )),
        "payments.sendGift" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::send_star_gift(
                invoker,
                peer,
                i64_arg(args, "gift_id", 0),
                opt_str(args, "message").as_deref(),
                bool_arg(args, "hide_name"),
                bool_arg(args, "include_upgrade"),
            ))
        }
        "payments.sendGiftResale" => {
            let to = peer(args, "peer", invoker)?;
            call0(ops::send_star_gift_resale(
                invoker,
                &str_arg(args, "slug")?,
                to,
                opt_str(args, "message").as_deref(),
                bool_arg(args, "ton"),
                bool_arg(args, "show_name"),
            ))
        }
        "messages.getPollResults" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::get_poll_results(
                invoker,
                peer,
                i32_arg(args, "msg_id", 0),
                i64_arg(args, "poll_hash", 0),
            ))
        }
        "messages.transcribeAudio" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::transcribe_audio(
                invoker,
                peer,
                i32_arg(args, "msg_id", 0),
            ))
        }
        "messages.getUnreadReactions" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::get_unread_reactions(
                invoker,
                peer,
                i32_arg(args, "limit", 20),
            ))
        }
        "messages.readReactions" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::read_reactions(invoker, peer))
        }
        "messages.getMessageReactionsList" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::get_message_reactions_list(
                invoker,
                peer,
                i32_arg(args, "id", 0),
                i32_arg(args, "limit", 20),
            ))
        }
        "messages.sendPaidReaction" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::send_paid_reaction(
                invoker,
                peer,
                i32_arg(args, "msg_id", 0),
                i32_arg(args, "count", 1),
                i64_arg(args, "random_id", 0),
            ))
        }
        "messages.setGameScore" => {
            let peer = peer(args, "peer", invoker)?;
            let user = user(args, "user", invoker)?;
            call0(ops::set_game_score(
                invoker,
                peer,
                i32_arg(args, "id", 0),
                user,
                i32_arg(args, "score", 0),
                bool_arg(args, "edit"),
            ))
        }
        "messages.getGameHighScores" => {
            let peer = peer(args, "peer", invoker)?;
            let user = user(args, "user", invoker)?;
            call0(ops::get_game_high_scores(
                invoker,
                peer,
                i32_arg(args, "id", 0),
                user,
            ))
        }
        "bots.getBotCommands" => call0(ops::get_bot_commands(invoker)),
        "bots.resetBotCommands" => call0(ops::reset_bot_commands(invoker)),
        "bots.getBotMenuButton" => {
            let user = user(args, "user", invoker)?;
            call0(ops::get_bot_menu_button(invoker, user))
        }
        "payments.getStarsStatus" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::get_stars_status(invoker, peer))
        }
        "payments.getStarsTransactions" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::get_stars_transactions(
                invoker,
                peer,
                i32_arg(args, "limit", 20),
            ))
        }
        "payments.getStarsRevenueStats" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::get_stars_revenue_stats(invoker, peer))
        }
        "stories.incrementStoryViews" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::increment_story_views(
                invoker,
                peer,
                vec_i32(args, "ids")?,
            ))
        }
        "stories.getStoriesViews" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::get_stories_views(invoker, peer, vec_i32(args, "ids")?))
        }
        "premium.getBoostsStatus" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::get_boosts_status(invoker, peer))
        }
        "premium.getBoostsList" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::get_boosts_list(
                invoker,
                peer,
                i32_arg(args, "limit", 20),
            ))
        }
        "premium.getMyBoosts" => call0(ops::get_my_boosts(invoker)),
        "premium.applyBoost" => {
            let peer = peer(args, "peer", invoker)?;
            let slots = if args.get("slots").is_some() {
                Some(vec_i32(args, "slots")?)
            } else {
                None
            };
            call0(ops::apply_boost(invoker, peer, slots))
        }
        "premium.getUserBoosts" => {
            let peer = peer(args, "peer", invoker)?;
            let user = user(args, "user", invoker)?;
            call0(ops::get_user_boosts(invoker, peer, user))
        }
        "account.getNotifySettings" => {
            let target = notify_peer(args, "peer", invoker)?;
            call0(ops::get_notify_settings(invoker, target))
        }
        "account.updateNotifySettings" => {
            let target = notify_peer(args, "peer", invoker)?;
            call0(ops::set_notify_mute(
                invoker,
                target,
                i32_arg(args, "mute_until", 0),
                bool_arg(args, "silent"),
            ))
        }
        "users.getFullUser" => {
            let target = user(args, "peer", invoker)?;
            call0(ops::get_full_user(invoker, target))
        }
        "stats.getBroadcastStats" => {
            let channel = channel(args, "peer", invoker)?;
            call0(ops::get_broadcast_stats(
                invoker,
                channel,
                bool_arg(args, "dark"),
            ))
        }
        "stats.getMegagroupStats" => {
            let channel = channel(args, "peer", invoker)?;
            call0(ops::get_megagroup_stats(
                invoker,
                channel,
                bool_arg(args, "dark"),
            ))
        }
        "messages.exportChatInvite" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::export_invite(invoker, peer, invite_options(args)))
        }
        "messages.getExportedChatInvites" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::list_invites(
                invoker,
                peer,
                bool_arg(args, "revoked"),
                i32_arg(args, "limit", 50),
            ))
        }
        "messages.getExportedChatInvite" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::get_invite(invoker, peer, &str_arg(args, "link")?))
        }
        "messages.editExportedChatInvite" => {
            let peer = peer(args, "peer", invoker)?;
            let link = str_arg(args, "link")?;
            call0(ops::edit_invite(invoker, peer, &link, invite_options(args)))
        }
        "messages.deleteExportedChatInvite" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::delete_invite(invoker, peer, &str_arg(args, "link")?))
        }
        "messages.importChatInvite" => call0(ops::import_invite(invoker, &str_arg(args, "hash")?)),
        "messages.checkChatInvite" => call0(ops::check_invite(invoker, &str_arg(args, "hash")?)),
        "messages.getChatInviteImporters" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::get_invite_importers(
                invoker,
                peer,
                opt_str(args, "link"),
                bool_arg(args, "requested"),
                i32_arg(args, "limit", 50),
            ))
        }
        "messages.hideChatJoinRequest" => {
            let peer = peer(args, "peer", invoker)?;
            let user = user(args, "user", invoker)?;
            call0(ops::hide_join_request(
                invoker,
                peer,
                user,
                bool_arg(args, "approve"),
            ))
        }
        "messages.hideAllChatJoinRequests" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::hide_all_join_requests(
                invoker,
                peer,
                opt_str(args, "link"),
                bool_arg(args, "approve"),
            ))
        }
        "messages.getScheduledHistory" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::get_scheduled_history(
                invoker,
                peer,
                i64_arg(args, "hash", 0),
            ))
        }
        "messages.getScheduledMessages" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::get_scheduled_messages(
                invoker,
                peer,
                vec_i32(args, "ids")?,
            ))
        }
        "messages.sendScheduledMessages" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::send_scheduled_messages(
                invoker,
                peer,
                vec_i32(args, "ids")?,
            ))
        }
        "messages.deleteScheduledMessages" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::delete_scheduled_messages(
                invoker,
                peer,
                vec_i32(args, "ids")?,
            ))
        }
        "messages.sendPoll" => {
            let peer = peer(args, "peer", invoker)?;
            let answers = str_vec(args, "answers")?;
            let answers = answers.iter().map(String::as_str).collect();
            call0(ops::send_poll(
                invoker,
                peer,
                &str_arg(args, "question")?,
                answers,
                bool_arg(args, "multiple_choice"),
                bool_arg(args, "quiz"),
                bool_arg(args, "public_voters"),
            ))
        }
        "messages.sendGeo" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::send_geo(
                invoker,
                peer,
                f64_arg(args, "lat", 0.0),
                f64_arg(args, "long", 0.0),
            ))
        }
        "messages.sendVenue" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::send_venue(
                invoker,
                peer,
                f64_arg(args, "lat", 0.0),
                f64_arg(args, "long", 0.0),
                &str_arg(args, "title")?,
                &opt_str(args, "address").unwrap_or_default(),
            ))
        }
        "messages.sendContact" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::send_contact(
                invoker,
                peer,
                &str_arg(args, "phone")?,
                &opt_str(args, "first_name").unwrap_or_default(),
                &opt_str(args, "last_name").unwrap_or_default(),
            ))
        }
        "messages.sendUrl" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::send_url(
                invoker,
                peer,
                &str_arg(args, "url")?,
                bool_arg(args, "as_document"),
                &opt_str(args, "caption").unwrap_or_default(),
            ))
        }
        "media.sendFile" => {
            let peer = peer(args, "peer", invoker)?;
            let path = str_arg(args, "path")?;
            let caption = opt_str(args, "caption").unwrap_or_default();
            call0(ops::send_file(
                invoker,
                peer,
                &path,
                &caption,
                bool_arg(args, "silent"),
            ))
        }
        "messages.sendEncryptedFile" => {
            let peer = InputEncryptedChat {
                chat_id: i32_arg(args, "chat_id", 0),
                access_hash: i64_arg(args, "chat_access_hash", 0),
            };
            let file = InputEncryptedFile::InputEncryptedFile {
                id: i64_arg(args, "file_id", 0),
                access_hash: i64_arg(args, "file_access_hash", 0),
            };
            let data = rtd_client::json::base64_decode(&str_arg(args, "data")?)
                .ok_or("data must be base64")?;
            call0(ops::send_encrypted_file(
                invoker,
                peer,
                i64_arg(args, "random_id", 0),
                data,
                file,
            ))
        }
        "messages.sendMedia" => {
            let peer = peer(args, "peer", invoker)?;
            let emoticon = str_arg(args, "emoticon")?;
            call0(ops::send_dice(invoker, peer, &emoticon))
        }
        "stories.sendStory" => {
            let target = if args.get("peer").is_some() {
                peer(args, "peer", invoker)?
            } else {
                InputPeer::InputPeerSelf
            };
            let media = InputMedia::InputMediaDocumentExternal {
                flags: 0,
                spoiler: false,
                url: str_arg(args, "url")?,
                ttl_seconds: None,
                video_cover: None,
                video_timestamp: None,
            };
            let caption = opt_str(args, "caption").unwrap_or_default();
            let privacy = vec![InputPrivacyRule::InputPrivacyValueAllowAll];
            call0(ops::send_story(
                invoker,
                target,
                media,
                &caption,
                opt_i32(args, "period"),
                privacy,
            ))
        }
        "messages.requestEncryption" => {
            let user = user(args, "user", invoker)?;
            let g_a = rtd_client::json::base64_decode(&str_arg(args, "g_a")?)
                .ok_or("g_a must be base64")?;
            call0(ops::request_encryption(
                invoker,
                user,
                i32_arg(args, "random_id", 0),
                g_a,
            ))
        }
        "messages.acceptEncryption" => {
            let peer = InputEncryptedChat {
                chat_id: i32_arg(args, "chat_id", 0),
                access_hash: i64_arg(args, "access_hash", 0),
            };
            let g_b = rtd_client::json::base64_decode(&str_arg(args, "g_b")?)
                .ok_or("g_b must be base64")?;
            call0(ops::accept_encryption(
                invoker,
                peer,
                g_b,
                i64_arg(args, "key_fingerprint", 0),
            ))
        }
        "messages.sendEncrypted" => {
            let peer = InputEncryptedChat {
                chat_id: i32_arg(args, "chat_id", 0),
                access_hash: i64_arg(args, "access_hash", 0),
            };
            let data = rtd_client::json::base64_decode(&str_arg(args, "data")?)
                .ok_or("data must be base64")?;
            call0(ops::send_encrypted(
                invoker,
                peer,
                i64_arg(args, "random_id", 0),
                data,
            ))
        }
        "messages.sendEncryptedService" => {
            let peer = InputEncryptedChat {
                chat_id: i32_arg(args, "chat_id", 0),
                access_hash: i64_arg(args, "access_hash", 0),
            };
            let data = rtd_client::json::base64_decode(&str_arg(args, "data")?)
                .ok_or("data must be base64")?;
            call0(ops::send_encrypted_service(
                invoker,
                peer,
                i64_arg(args, "random_id", 0),
                data,
            ))
        }
        "messages.sendVote" => {
            let peer = peer(args, "peer", invoker)?;
            let options = base64_list(args, "options")?;
            call0(ops::send_vote(
                invoker,
                peer,
                i32_arg(args, "msg_id", 0),
                options,
            ))
        }
        "bots.setBotCommands" => {
            let commands = bot_commands(args)?;
            call0(ops::set_bot_commands(invoker, commands))
        }
        "bots.setBotMenuButton" => {
            let user = user(args, "user", invoker)?;
            let kind = str_arg(args, "kind")?;
            let button = match kind.as_str() {
                "commands" => BotMenuButton::BotMenuButtonCommands,
                "default" => BotMenuButton::BotMenuButtonDefault,
                "url" => BotMenuButton::BotMenuButton {
                    text: str_arg(args, "text")?,
                    url: str_arg(args, "url")?,
                },
                other => return Err(format!("unknown menu button kind {other:?}")),
            };
            call0(ops::set_bot_menu_button(invoker, user, button))
        }
        "payments.getStarsRevenueWithdrawalUrl" => {
            let peer = peer(args, "peer", invoker)?;
            let password = opt_str(args, "password").unwrap_or_default();
            call0(ops::withdraw_stars_revenue(
                invoker,
                peer,
                opt_i64(args, "amount"),
                &password,
            ))
        }
        "messages.requestWebView" => {
            let peer = peer(args, "peer", invoker)?;
            let bot = user(args, "bot", invoker)?;
            call0(ops::open_web_view(
                invoker,
                peer,
                bot,
                opt_str(args, "url"),
                opt_str(args, "start_param"),
            ))
        }
        "messages.requestSimpleWebView" => {
            let bot = user(args, "bot", invoker)?;
            call0(ops::request_simple_web_view(
                invoker,
                bot,
                opt_str(args, "url"),
                opt_str(args, "start_param"),
            ))
        }
        "messages.prolongWebView" => {
            let peer = peer(args, "peer", invoker)?;
            let bot = user(args, "bot", invoker)?;
            call0(ops::prolong_web_view(
                invoker,
                peer,
                bot,
                i64_arg(args, "query_id", 0),
            ))
        }
        "messages.sendGame" => {
            let peer = peer(args, "peer", invoker)?;
            let bot = user(args, "bot", invoker)?;
            call0(ops::send_game(
                invoker,
                peer,
                bot,
                &str_arg(args, "short_name")?,
            ))
        }
        "messages.requestAppWebView" => {
            let peer = peer(args, "peer", invoker)?;
            let bot = user(args, "bot", invoker)?;
            call0(ops::open_app_web_view(
                invoker,
                peer,
                bot,
                &str_arg(args, "short_name")?,
                opt_str(args, "start_param"),
            ))
        }
        "account.updateBusinessIntro" => {
            let title = opt_str(args, "title");
            let description = opt_str(args, "description");
            call0(ops::update_business_intro(
                invoker,
                title.as_deref(),
                description.as_deref(),
            ))
        }
        "account.updateBusinessLocation" => call0(ops::update_business_location(
            invoker,
            f64_arg(args, "lat", 0.0),
            f64_arg(args, "long", 0.0),
            opt_str(args, "address").as_deref(),
        )),
        "account.updateBusinessWorkHours" => call0(ops::update_business_work_hours(
            invoker,
            bool_arg(args, "clear"),
            &opt_str(args, "timezone").unwrap_or_default(),
            weekly_arg(args)?,
        )),
        "account.updateBusinessGreetingMessage" => call0(ops::update_business_greeting(
            invoker,
            bool_arg(args, "clear"),
            i32_arg(args, "shortcut_id", 0),
            i32_arg(args, "no_activity_days", 0),
        )),
        "account.updateBusinessAwayMessage" => call0(ops::update_business_away(
            invoker,
            bool_arg(args, "clear"),
            i32_arg(args, "shortcut_id", 0),
            bool_arg(args, "offline_only"),
        )),
        "messages.editChatAbout" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::edit_chat_about(
                invoker,
                peer,
                &str_arg(args, "about")?,
            ))
        }
        "account.getPassword" => call0(ops::get_password(invoker)),
        "account.getPasswordSettings" => {
            let password = current_password(args);
            call0(ops::get_password_settings(invoker, &password))
        }
        "account.updatePasswordSettings" => {
            let password = current_password(args);
            match opt_str(args, "new_password") {
                Some(new_password) => call0(ops::set_password(
                    invoker,
                    &password,
                    &new_password,
                    opt_str(args, "hint").as_deref(),
                )),
                None => call0(ops::remove_password(invoker, &password)),
            }
        }
        "help.getAppConfig" => call0(ops::get_app_config(invoker, i32_arg(args, "hash", 0))),
        "help.getNearestDc" => call0(ops::get_nearest_dc(invoker)),
        "help.getCdnConfig" => call0(ops::get_cdn_config(invoker)),
        "messages.getPinnedDialogs" => call0(ops::get_pinned_dialogs(
            invoker,
            i32_arg(args, "folder_id", 0),
        )),
        "channels.getFullChannel" => {
            let channel = channel(args, "peer", invoker)?;
            call0(ops::get_full_channel(invoker, channel))
        }
        "messages.getFullChat" => call0(ops::get_full_chat(invoker, i64_arg(args, "chat_id", 0))),
        "messages.getMessageEditData" => {
            let peer = peer(args, "peer", invoker)?;
            call0(ops::get_message_edit_data(
                invoker,
                peer,
                i32_arg(args, "id", 0),
            ))
        }
        "photos.getUserPhotos" => {
            let user = user(args, "peer", invoker)?;
            call0(ops::get_user_photos(
                invoker,
                user,
                i32_arg(args, "offset", 0),
                i64_arg(args, "max_id", 0),
                i32_arg(args, "limit", 100),
            ))
        }
        "messages.getPeerDialogs" => {
            let peers = peers_arg(args, "peers", invoker)?;
            call0(ops::get_peer_dialogs(invoker, peers))
        }
        "messages.getStickerSet" => {
            let set = sticker_set(args)?;
            call0(ops::get_sticker_set(invoker, set, i32_arg(args, "hash", 0)))
        }
        "messages.getAllStickers" => {
            call0(ops::get_all_stickers(invoker, i64_arg(args, "hash", 0)))
        }
        "messages.searchStickerSets" => call0(ops::search_sticker_sets(
            invoker,
            &str_arg(args, "q")?,
            i64_arg(args, "hash", 0),
        )),
        "tl.invoke" => {
            let text = str_arg(args, "method")?;
            let value = rtd_client::json::parse(&text).map_err(|error| error.to_string())?;
            let method =
                rtd_client::json::decode_method(&value).map_err(|error| error.to_string())?;
            call0(ops::invoke_any(invoker, method))
        }
        other => Err(format!("tool {other:?} is not dispatched")),
    }
}

/// Builds a named-fields method value from a method name and parameter object.
fn named_method(method: &str, params: Value) -> Result<Value, String> {
    let mut map = match params {
        Value::Object(map) => map,
        Value::Null => serde_json::Map::new(),
        _ => return Err("params must be a JSON object".to_owned()),
    };
    map.insert(
        rtd_json::TYPE_FIELD.to_owned(),
        Value::String(method.to_owned()),
    );
    Ok(Value::Object(map))
}

/// Builds invite options from JSON arguments.
fn invite_options(args: &Value) -> ops::InviteOptions {
    ops::InviteOptions {
        request_needed: bool_arg(args, "request_needed"),
        revoke: bool_arg(args, "revoke"),
        expire_date: opt_i32(args, "expire_date"),
        usage_limit: opt_i32(args, "usage_limit"),
        title: opt_str(args, "title"),
    }
}

/// Maps an operation result to the dispatch error type.
fn call0(result: rtd_client::Result<rtd_tg::Object>) -> Result<rtd_tg::Object, String> {
    result.map_err(|error| error.to_string())
}

/// Builds a saved-gift reference from `slug` or `msg_id`.
fn saved_gift(args: &Value) -> Result<InputSavedStarGift, String> {
    if let Some(slug) = opt_str(args, "slug") {
        return Ok(InputSavedStarGift::InputSavedStarGiftSlug { slug });
    }
    if let Some(msg_id) = opt_i32(args, "msg_id") {
        return Ok(InputSavedStarGift::InputSavedStarGiftUser { msg_id });
    }
    Err("gift requires slug or msg_id".to_owned())
}

/// Resolves a peer argument (`me`, `@username`, or a `t.me` link).
fn peer(args: &Value, key: &str, invoker: &mut impl Invoker) -> Result<InputPeer, String> {
    peer_target(&str_arg(args, key)?, invoker)
}

/// Resolves a notification-peer argument.
fn notify_peer(
    args: &Value,
    key: &str,
    invoker: &mut impl Invoker,
) -> Result<InputNotifyPeer, String> {
    let target = str_arg(args, key)?;
    match target.as_str() {
        "users" | "@users" => Ok(InputNotifyPeer::InputNotifyUsers),
        "chats" | "@chats" => Ok(InputNotifyPeer::InputNotifyChats),
        "broadcasts" | "@broadcasts" => Ok(InputNotifyPeer::InputNotifyBroadcasts),
        _ => Ok(InputNotifyPeer::InputNotifyPeer {
            peer: Box::new(peer(args, key, invoker)?),
        }),
    }
}

/// Resolves a channel argument.
fn channel(args: &Value, key: &str, invoker: &mut impl Invoker) -> Result<InputChannel, String> {
    match peer(args, key, invoker)? {
        InputPeer::InputPeerChannel {
            channel_id,
            access_hash,
        } => Ok(InputChannel::InputChannel {
            channel_id,
            access_hash,
        }),
        _ => Err("peer is not a channel".to_owned()),
    }
}

/// Resolves a user argument.
fn user(args: &Value, key: &str, invoker: &mut impl Invoker) -> Result<InputUser, String> {
    match peer(args, key, invoker)? {
        InputPeer::InputPeerUser {
            user_id,
            access_hash,
        } => Ok(InputUser::InputUser {
            user_id,
            access_hash,
        }),
        _ => Err("peer is not a user".to_owned()),
    }
}

/// Resolves an array of usernames into users.
fn users_arg(
    args: &Value,
    key: &str,
    invoker: &mut impl Invoker,
) -> Result<Vec<InputUser>, String> {
    let values = args
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("missing array {key}"))?;
    let mut users = Vec::with_capacity(values.len());
    for value in values {
        let target = value
            .as_str()
            .ok_or_else(|| format!("{key} must be an array of strings"))?;
        let username = target.strip_prefix('@').unwrap_or(target);
        match peer_target(username, invoker)? {
            InputPeer::InputPeerUser {
                user_id,
                access_hash,
            } => users.push(InputUser::InputUser {
                user_id,
                access_hash,
            }),
            _ => return Err("not a user".to_owned()),
        }
    }
    Ok(users)
}

/// Resolves a peer target string (`me`, a username, or a `t.me` link, including
/// a private-post link).
fn peer_target(target: &str, invoker: &mut impl Invoker) -> Result<InputPeer, String> {
    if target == "me" || target == "self" {
        return Ok(InputPeer::InputPeerSelf);
    }
    if let Some(post) = rtd_client::parse_private_post(target) {
        return ops::resolve_private_channel(invoker, post.channel_id)
            .map_err(|error| error.to_string());
    }
    let username = target.strip_prefix('@').unwrap_or(target);
    let username = username
        .strip_prefix("https://t.me/")
        .or_else(|| username.strip_prefix("t.me/"))
        .unwrap_or(username);
    ops::resolve_username(invoker, username).map_err(|error| error.to_string())
}

/// Resolves an array of peer target strings.
fn peers_arg(
    args: &Value,
    key: &str,
    invoker: &mut impl Invoker,
) -> Result<Vec<InputPeer>, String> {
    let values = args
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("missing array {key}"))?;
    let mut peers = Vec::with_capacity(values.len());
    for value in values {
        let target = value
            .as_str()
            .ok_or_else(|| format!("{key} must be an array of strings"))?;
        peers.push(peer_target(target, invoker)?);
    }
    Ok(peers)
}

/// Parses an array of base64 strings into byte vectors.
fn base64_list(args: &Value, key: &str) -> Result<Vec<Vec<u8>>, String> {
    let values = args
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("missing array {key}"))?;
    let mut out = Vec::with_capacity(values.len());
    for value in values {
        let text = value
            .as_str()
            .ok_or_else(|| format!("{key} must be an array of base64 strings"))?;
        out.push(
            rtd_client::json::base64_decode(text)
                .ok_or_else(|| format!("{key} entries must be base64"))?,
        );
    }
    Ok(out)
}

/// Parses a `commands` array of `{command, description}` into `BotCommand`s.
fn bot_commands(args: &Value) -> Result<Vec<BotCommand>, String> {
    let values = args
        .get("commands")
        .and_then(Value::as_array)
        .ok_or_else(|| "missing array commands".to_owned())?;
    let mut commands = Vec::with_capacity(values.len());
    for value in values {
        let command = value
            .get("command")
            .and_then(Value::as_str)
            .ok_or_else(|| "each command needs a command string".to_owned())?;
        let description = value
            .get("description")
            .and_then(Value::as_str)
            .unwrap_or_default();
        commands.push(BotCommand {
            flags: 0,
            ephemeral: false,
            command: command.to_owned(),
            description: description.to_owned(),
        });
    }
    Ok(commands)
}

/// Builds a sticker-set reference from `short_name` or `id`.
fn sticker_set(args: &Value) -> Result<InputStickerSet, String> {
    if let Some(short_name) = opt_str(args, "short_name") {
        return Ok(InputStickerSet::InputStickerSetShortName { short_name });
    }
    if let Some(id) = opt_i64(args, "id") {
        return Ok(InputStickerSet::InputStickerSetID {
            id,
            access_hash: i64_arg(args, "access_hash", 0),
        });
    }
    Err("sticker set requires short_name or id".to_owned())
}

/// Builds a reply/topic target from optional ids.
fn reply_to(topic: Option<i32>, reply: Option<i32>) -> Option<rtd_tg::InputReplyTo> {
    if topic.is_none() && reply.is_none() {
        return None;
    }
    Some(rtd_tg::InputReplyTo::InputReplyToMessage {
        flags: 0,
        reply_to_msg_id: reply.unwrap_or(0),
        top_msg_id: topic,
        reply_to_peer_id: None,
        quote_text: None,
        quote_entities: None,
        quote_offset: None,
        monoforum_peer_id: None,
        todo_item_id: None,
        poll_option: None,
        quote_rich: None,
    })
}

/// Parses a typing action name.
fn typing_action(args: &Value) -> rtd_tg::SendMessageAction {
    match opt_str(args, "action").as_deref() {
        Some("cancel") => rtd_tg::SendMessageAction::SendMessageCancelAction,
        _ => rtd_tg::SendMessageAction::SendMessageTypingAction,
    }
}

/// Parses a privacy key name.
fn privacy_key(name: &str) -> Result<rtd_tg::InputPrivacyKey, String> {
    Ok(match name {
        "status" => rtd_tg::InputPrivacyKey::InputPrivacyKeyStatusTimestamp,
        "profile_photo" => rtd_tg::InputPrivacyKey::InputPrivacyKeyProfilePhoto,
        "phone_number" => rtd_tg::InputPrivacyKey::InputPrivacyKeyPhoneNumber,
        "call" => rtd_tg::InputPrivacyKey::InputPrivacyKeyPhoneCall,
        "forwards" => rtd_tg::InputPrivacyKey::InputPrivacyKeyForwards,
        "chat_invite" => rtd_tg::InputPrivacyKey::InputPrivacyKeyChatInvite,
        "voice_messages" => rtd_tg::InputPrivacyKey::InputPrivacyKeyVoiceMessages,
        "about" => rtd_tg::InputPrivacyKey::InputPrivacyKeyAbout,
        "added_by_phone" => rtd_tg::InputPrivacyKey::InputPrivacyKeyAddedByPhone,
        other => return Err(format!("unknown privacy key {other:?}")),
    })
}

/// Parses a privacy rule name.
fn privacy_rule(name: &str) -> Result<rtd_tg::InputPrivacyRule, String> {
    Ok(match name {
        "allow_all" => rtd_tg::InputPrivacyRule::InputPrivacyValueAllowAll,
        "allow_contacts" => rtd_tg::InputPrivacyRule::InputPrivacyValueAllowContacts,
        "disallow_all" => rtd_tg::InputPrivacyRule::InputPrivacyValueDisallowAll,
        "disallow_contacts" => rtd_tg::InputPrivacyRule::InputPrivacyValueDisallowContacts,
        other => return Err(format!("unknown privacy rule {other:?}")),
    })
}

/// Returns the current 2FA password from arguments, falling back to the
/// `RTD_AGENT_2FA` environment variable.
fn current_password(args: &Value) -> String {
    opt_str(args, "password")
        .or_else(|| std::env::var("RTD_AGENT_2FA").ok())
        .unwrap_or_default()
}

/// Returns a required string argument.
fn str_arg(args: &Value, key: &str) -> Result<String, String> {
    args.get(key)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("missing string {key}"))
}

/// Returns an optional string argument.
fn opt_str(args: &Value, key: &str) -> Option<String> {
    args.get(key).and_then(Value::as_str).map(str::to_owned)
}

/// Returns an optional boolean argument.
fn opt_bool(args: &Value, key: &str) -> Option<bool> {
    args.get(key).and_then(Value::as_bool)
}

/// Returns a boolean argument, defaulting to false.
fn bool_arg(args: &Value, key: &str) -> bool {
    opt_bool(args, key).unwrap_or(false)
}

/// Returns an optional 32-bit integer argument.
fn opt_i32(args: &Value, key: &str) -> Option<i32> {
    args.get(key)
        .and_then(Value::as_i64)
        .and_then(|value| i32::try_from(value).ok())
}

/// Returns a 32-bit integer argument, or `default`.
fn i32_arg(args: &Value, key: &str, default: i32) -> i32 {
    opt_i32(args, key).unwrap_or(default)
}

/// Returns a 64-bit integer argument, or `default`.
fn i64_arg(args: &Value, key: &str, default: i64) -> i64 {
    args.get(key).and_then(Value::as_i64).unwrap_or(default)
}

/// Returns an optional 64-bit integer argument.
fn opt_i64(args: &Value, key: &str) -> Option<i64> {
    args.get(key).and_then(Value::as_i64)
}

/// Returns an array of strings.
fn str_vec(args: &Value, key: &str) -> Result<Vec<String>, String> {
    let values = args
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("missing array {key}"))?;
    values
        .iter()
        .map(|value| {
            value
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("{key} must be an array of strings"))
        })
        .collect()
}

/// Returns a 64-bit float argument, or `default`.
fn f64_arg(args: &Value, key: &str, default: f64) -> f64 {
    args.get(key).and_then(Value::as_f64).unwrap_or(default)
}

/// Parses a `weekly` array of `[start, end]` minute pairs.
fn weekly_arg(args: &Value) -> Result<Vec<(i32, i32)>, String> {
    let mut out = Vec::new();
    let Some(values) = args.get("weekly") else {
        return Ok(out);
    };
    let values = values
        .as_array()
        .ok_or_else(|| "weekly must be an array of [start, end] pairs".to_owned())?;
    for pair in values {
        let pair = pair
            .as_array()
            .ok_or_else(|| "weekly must be an array of [start, end] pairs".to_owned())?;
        let minute = |index: usize| -> Result<i32, String> {
            pair.get(index)
                .and_then(Value::as_i64)
                .and_then(|value| i32::try_from(value).ok())
                .ok_or_else(|| "weekly pairs need integer start and end minutes".to_owned())
        };
        out.push((minute(0)?, minute(1)?));
    }
    Ok(out)
}

/// Returns an array of 32-bit integers.
fn vec_i32(args: &Value, key: &str) -> Result<Vec<i32>, String> {
    let values = args
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("missing array {key}"))?;
    values
        .iter()
        .map(|value| {
            value
                .as_i64()
                .and_then(|value| i32::try_from(value).ok())
                .ok_or_else(|| format!("{key} must be an array of integers"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use rtd_tg::{Bool, Method, Object};

    use crate::ops::Invoker;

    /// Records the last method and returns a placeholder object.
    struct Fake {
        seen: Option<Method>,
    }

    impl Invoker for Fake {
        fn invoke(&mut self, method: Method) -> rtd_client::Result<Object> {
            self.seen = Some(method);
            Ok(Object::Bool(Box::new(Bool::BoolTrue)))
        }
    }

    #[test]
    fn tl_call_builds_and_invokes_a_named_method() {
        let mut fake = Fake { seen: None };
        super::call(
            "tl.call",
            &json!({
                "method": "messages.sendMessage",
                "params": {
                    "peer": {"@type": "inputPeerSelf"},
                    "message": "hi",
                    "random_id": 7,
                    "silent": true,
                }
            }),
            &mut fake,
        )
        .expect("dispatch");
        match fake.seen {
            Some(Method::MessagesSendMessage(request)) => {
                assert!(request.silent);
                assert_eq!(request.message, "hi");
                assert_eq!(request.random_id, 7);
            }
            other => panic!("expected messages.sendMessage, got {other:?}"),
        }
    }

    #[test]
    fn send_rich_message_builds_a_rich_send() {
        let mut fake = Fake { seen: None };
        super::call(
            "messages.sendRichMessage",
            &json!({
                "peer": "me",
                "markdown": "hi $x^2$",
            }),
            &mut fake,
        )
        .expect("dispatch");
        match fake.seen {
            Some(Method::MessagesSendMessage(request)) => assert!(request.rich_message.is_some()),
            other => panic!("expected messages.sendMessage, got {other:?}"),
        }
    }

    #[test]
    fn send_rich_message_rejects_no_or_two_sources() {
        let mut fake = Fake { seen: None };
        assert!(
            super::call(
                "messages.sendRichMessage",
                &json!({"peer": "me"}),
                &mut fake,
            )
            .is_err()
        );
        assert!(
            super::call(
                "messages.sendRichMessage",
                &json!({
                    "peer": "me",
                    "markdown": "a",
                    "html": "<b>b</b>",
                }),
                &mut fake,
            )
            .is_err()
        );
    }

    #[test]
    fn edit_rich_message_builds_a_rich_edit() {
        let mut fake = Fake { seen: None };
        super::call(
            "messages.editRichMessage",
            &json!({
                "peer": "me",
                "id": 9,
                "markdown": "x",
            }),
            &mut fake,
        )
        .expect("dispatch");
        match fake.seen {
            Some(Method::MessagesEditMessage(request)) => {
                assert!(request.rich_message.is_some());
                assert_eq!(request.id, 9);
            }
            other => panic!("expected messages.editMessage, got {other:?}"),
        }
    }

    #[test]
    fn rich_arg_decodes_page_blocks() {
        let message = super::rich_arg(&json!({
            "blocks": [{"@type": "pageBlockMath", "source": "E=mc^2"}],
        }))
        .expect("blocks");
        match message {
            rtd_client::rich::RichMessage::Blocks(blocks) => {
                assert!(matches!(blocks[0], rtd_tg::PageBlock::PageBlockMath { .. }));
            }
            other => panic!("expected blocks, got {other:?}"),
        }
    }

    #[test]
    fn tl_call_rejects_non_object_params() {
        let mut fake = Fake { seen: None };
        let result = super::call(
            "tl.call",
            &json!({"method": "help.getConfig", "params": 5}),
            &mut fake,
        );
        assert!(result.is_err());
    }

    #[test]
    fn media_send_file_rejects_missing_arguments() {
        let mut fake = Fake { seen: None };
        let result = super::call("media.sendFile", &json!({}), &mut fake);
        assert!(result.is_err());
    }

    #[test]
    fn media_download_rejects_a_missing_path() {
        let mut fake = Fake { seen: None };
        let result = super::call("media.download", &json!({"id": 1}), &mut fake);
        assert!(result.is_err());
    }

    /// An invoker that reports a bare-vector result.
    struct VectorFake;

    impl Invoker for VectorFake {
        fn invoke(&mut self, _method: Method) -> rtd_client::Result<Object> {
            Ok(Object::Bool(Box::new(Bool::BoolTrue)))
        }

        fn invoke_result(
            &mut self,
            _method: Method,
        ) -> rtd_client::Result<rtd_client::InvokeResult> {
            Ok(rtd_client::InvokeResult::Vector(vec![Object::Bool(
                Box::new(Bool::BoolTrue),
            )]))
        }
    }

    #[test]
    fn tl_call_renders_a_vector_result() {
        let mut fake = VectorFake;
        let text = super::call(
            "tl.call",
            &json!({"method": "users.getUsers", "params": {"id": []}}),
            &mut fake,
        )
        .expect("dispatch");
        assert!(text.trim_start().starts_with('['), "expected array: {text}");
        assert!(text.contains("boolTrue"), "unexpected: {text}");
    }

    #[test]
    fn tl_describe_reports_fields_offline() {
        let mut fake = Fake { seen: None };
        let text = super::call(
            "tl.describe",
            &json!({"name": "messages.sendMessage"}),
            &mut fake,
        )
        .expect("dispatch");
        assert!(text.contains("peer"), "unexpected describe: {text}");
        assert!(fake.seen.is_none(), "discovery must not connect");
    }

    #[test]
    fn tl_methods_search_is_offline() {
        let mut fake = Fake { seen: None };
        let text = super::call(
            "tl.methods",
            &json!({"query": "sendMessage", "limit": 5}),
            &mut fake,
        )
        .expect("dispatch");
        assert!(text.contains("messages.sendMessage"), "unexpected: {text}");
    }

    #[test]
    fn discovery_is_enough_to_build_a_call() {
        // An agent with no Telegram-API prior knowledge can find a method and
        // its required fields, then build a valid call.
        let found = rtd_json::search_methods("sendMessage", 10);
        assert!(
            found
                .iter()
                .any(|method| method["name"] == "messages.sendMessage")
        );
        let described = rtd_json::describe("messages.sendMessage").expect("describe");
        let signature = described["signature"].as_str().expect("signature");
        assert!(signature.contains("peer"), "{signature}");
        assert!(signature.contains("message"), "{signature}");
        assert!(signature.contains("random_id"), "{signature}");
        let value = json!({
            "@type": "messages.sendMessage",
            "peer": {"@type": "inputPeerSelf"},
            "message": "hi",
            "random_id": 1,
        });
        assert!(rtd_json::decode_method(&value).is_ok());
    }

    #[test]
    fn flood_wait_errors_are_structured() {
        assert_eq!(
            super::flood_wait_seconds("rpc error 420: FLOOD_WAIT_12"),
            Some(12)
        );
        assert_eq!(super::flood_wait_seconds("nope"), None);
        let text = super::structured_error("rpc error 420: FLOOD_WAIT_12".to_owned());
        assert!(text.contains("\"retry_after\":12"), "{text}");
    }

    #[test]
    fn records_render_curated_json() {
        let mut fake = Fake { seen: None };
        let text = super::call(
            "messages.records",
            &json!({"peer": "me", "limit": 3}),
            &mut fake,
        )
        .expect("dispatch");
        assert_eq!(text.trim(), "[]");
    }

    /// An invoker that answers dialogs, then records the follow-up call.
    struct LinkFake {
        seen: Option<Method>,
    }

    impl Invoker for LinkFake {
        fn invoke(&mut self, method: Method) -> rtd_client::Result<Object> {
            if matches!(method, Method::MessagesGetDialogs(_)) {
                return Ok(crate::testkit::dialogs_with_channel(2_941_121_338, 7));
            }
            self.seen = Some(method);
            Ok(Object::Bool(Box::new(Bool::BoolTrue)))
        }
    }

    #[test]
    fn peer_resolves_a_private_post_link() {
        use rtd_tg::InputPeer;

        let mut fake = LinkFake { seen: None };
        super::call(
            "messages.getHistory",
            &json!({"peer": "https://t.me/c/2941121338/179705"}),
            &mut fake,
        )
        .expect("dispatch");
        match fake.seen {
            Some(Method::MessagesGetHistory(request)) => assert_eq!(
                *request.peer,
                InputPeer::InputPeerChannel {
                    channel_id: 2_941_121_338,
                    access_hash: 7,
                }
            ),
            other => panic!("expected messages.getHistory, got {other:?}"),
        }
    }

    #[test]
    fn from_link_fetches_and_renders_records() {
        let mut fake = LinkFake { seen: None };
        let text = super::call(
            "messages.fromLink",
            &json!({"link": "t.me/c/2941121338/179705"}),
            &mut fake,
        )
        .expect("dispatch");
        assert_eq!(text.trim(), "[]");
        assert!(matches!(fake.seen, Some(Method::ChannelsGetMessages(_))));
    }

    #[test]
    fn from_link_rejects_a_postless_link() {
        let mut fake = LinkFake { seen: None };
        let result = super::call(
            "messages.fromLink",
            &json!({"link": "t.me/c/2941121338"}),
            &mut fake,
        );
        assert!(result.is_err());
    }

    #[test]
    fn send_media_builds_a_dice() {
        let mut fake = Fake { seen: None };
        super::call(
            "messages.sendMedia",
            &json!({"peer": "me", "emoticon": "🎲"}),
            &mut fake,
        )
        .expect("dispatch");
        assert!(matches!(fake.seen, Some(Method::MessagesSendMedia(_))));
    }

    #[test]
    fn send_vote_decodes_base64_options() {
        let mut fake = Fake { seen: None };
        super::call(
            "messages.sendVote",
            &json!({"peer": "me", "msg_id": 5, "options": ["Zm9v"]}),
            &mut fake,
        )
        .expect("dispatch");
        match fake.seen {
            Some(Method::MessagesSendVote(request)) => {
                assert_eq!(request.options, vec![b"foo".to_vec()]);
            }
            other => panic!("expected messages.sendVote, got {other:?}"),
        }
    }

    #[test]
    fn set_bot_commands_builds_the_method() {
        let mut fake = Fake { seen: None };
        super::call(
            "bots.setBotCommands",
            &json!({"commands": [{"command": "start", "description": "Start"}]}),
            &mut fake,
        )
        .expect("dispatch");
        match fake.seen {
            Some(Method::BotsSetBotCommands(request)) => {
                assert_eq!(request.commands.len(), 1);
                assert_eq!(request.commands[0].command, "start");
            }
            other => panic!("expected bots.setBotCommands, got {other:?}"),
        }
    }
}
