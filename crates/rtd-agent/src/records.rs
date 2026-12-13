//! Curated, stable record formatting for agents.
//!
//! Raw TL objects exposed through the generic bridge are faithful but verbose.
//! This module renders the common read results (message pages) as small, stable
//! JSON records — identified by `id`, ISO-8601 `date`, resolved peer/sender
//! names, media kind, reply and forward — so a caller does not have to parse
//! nested constructors.

use std::collections::HashMap;

use serde_json::{Map, Value, json};

use rtd_tg::{
    Chat, Document, DocumentAttribute, ForumTopic, InlineButtonType, Message, MessageFwdHeader,
    MessageMedia, MessageReplyHeader, MessagesMessages, Object, Peer, Photo, ReplyMarkup, User,
};

/// One inline-keyboard button, flattened out of a message page.
pub struct InlineButton {
    /// Button label.
    pub text: String,
    /// Callback payload, when the button is a callback button.
    pub data: Option<Vec<u8>>,
    /// Target URL, when the button is a URL/web-view button.
    pub url: Option<String>,
}

/// Flattens the inline buttons of the first message in a page (for `callback`).
#[must_use]
pub fn inline_buttons(object: &Object) -> Vec<InlineButton> {
    let Object::MessagesMessages(page) = object else {
        return Vec::new();
    };
    let messages = match page.as_ref() {
        MessagesMessages::Messages { messages, .. }
        | MessagesMessages::MessagesSlice { messages, .. }
        | MessagesMessages::ChannelMessages { messages, .. } => messages,
        MessagesMessages::MessagesNotModified { .. } => return Vec::new(),
    };
    let mut buttons = Vec::new();
    for message in messages {
        let Message::Message {
            reply_markup: Some(markup),
            ..
        } = message
        else {
            continue;
        };
        let ReplyMarkup::ReplyInlineMarkup { rows, .. } = markup.as_ref() else {
            continue;
        };
        for row in rows {
            for button in &row.buttons {
                let mut entry = InlineButton {
                    text: button.text.clone(),
                    data: None,
                    url: None,
                };
                match button.type_.as_ref() {
                    InlineButtonType::InlineButtonTypeCallback { data, .. } => {
                        entry.data = Some(data.clone());
                    }
                    InlineButtonType::InlineButtonTypeUrl { url }
                    | InlineButtonType::InlineButtonTypeWebView { url } => {
                        entry.url = Some(url.clone());
                    }
                    _ => {}
                }
                buttons.push(entry);
            }
        }
    }
    buttons
}

/// Renders a `messages.getHistory`/`search`/etc. result as curated records.
#[must_use]
pub fn message_records(object: &Object) -> Value {
    let Object::MessagesMessages(page) = object else {
        return Value::Array(Vec::new());
    };
    let (messages, chats, users) = match page.as_ref() {
        MessagesMessages::Messages {
            messages,
            chats,
            users,
            ..
        }
        | MessagesMessages::MessagesSlice {
            messages,
            chats,
            users,
            ..
        }
        | MessagesMessages::ChannelMessages {
            messages,
            chats,
            users,
            ..
        } => (messages, chats, users),
        MessagesMessages::MessagesNotModified { .. } => return Value::Array(Vec::new()),
    };
    let names = names(chats, users);
    Value::Array(
        messages
            .iter()
            .filter_map(|message| {
                let record = message_record(message, &names);
                // Skip service/empty entries rather than emitting `null`.
                (!record.is_null()).then_some(record)
            })
            .collect(),
    )
}

/// Renders a `messages.getForumTopics` result as curated topic records.
///
/// Each entry is `{id, title, top_message, date, closed, pinned, hidden}` — the
/// topic id doubles as the `--topic` argument for [`message_records`] callers.
#[must_use]
pub fn forum_topic_records(object: &Object) -> Value {
    let Object::MessagesForumTopics(page) = object else {
        return Value::Array(Vec::new());
    };
    Value::Array(
        page.topics
            .iter()
            .filter_map(|topic| match topic {
                ForumTopic::ForumTopic {
                    id,
                    title,
                    top_message,
                    date,
                    closed,
                    pinned,
                    hidden,
                    ..
                } => Some(json!({
                    "id": id,
                    "title": title,
                    "top_message": top_message,
                    "date": date,
                    "closed": closed,
                    "pinned": pinned,
                    "hidden": hidden,
                })),
                ForumTopic::ForumTopicDeleted { .. } => None,
            })
            .collect(),
    )
}

/// Builds one curated message record.
fn message_record(message: &Message, names: &HashMap<i64, String>) -> Value {
    let Message::Message {
        id,
        date,
        message: text,
        peer_id,
        from_id,
        media,
        reply_to,
        fwd_from,
        ..
    } = message
    else {
        return Value::Null;
    };
    let peer_id = peer_number(peer_id);
    let from_id = from_id.as_deref().map(peer_number);
    let mut record = Map::new();
    record.insert("id".to_owned(), json!(id));
    record.insert("date".to_owned(), json!(date));
    record.insert("date_iso".to_owned(), json!(unix_to_iso(i64::from(*date))));
    record.insert("peer_id".to_owned(), json!(peer_id));
    record.insert(
        "peer".to_owned(),
        json!(names.get(&peer_id).cloned().unwrap_or_default()),
    );
    record.insert("from_id".to_owned(), json!(from_id));
    record.insert(
        "from".to_owned(),
        json!(
            from_id
                .and_then(|id| names.get(&id).cloned())
                .unwrap_or_default()
        ),
    );
    record.insert("text".to_owned(), json!(text));
    record.insert(
        "media".to_owned(),
        json!(media.as_deref().map(media_kind).unwrap_or_default()),
    );
    record.insert("files".to_owned(), files_record(media.as_deref()));
    record.insert(
        "reply".to_owned(),
        reply_to.as_deref().map(reply_record).unwrap_or(Value::Null),
    );
    record.insert(
        "forward".to_owned(),
        fwd_from
            .as_deref()
            .map(|header| forward_record(header, names))
            .unwrap_or(Value::Null),
    );
    Value::Object(record)
}

/// Renders a reply header.
fn reply_record(header: &MessageReplyHeader) -> Value {
    match header {
        MessageReplyHeader::MessageReplyHeader {
            reply_to_msg_id,
            reply_to_top_id,
            ..
        } => json!({ "msg_id": reply_to_msg_id, "top_msg_id": reply_to_top_id }),
        MessageReplyHeader::MessageReplyStoryHeader { story_id, .. } => {
            json!({ "story_id": story_id })
        }
    }
}

/// Renders a forward header.
fn forward_record(header: &MessageFwdHeader, names: &HashMap<i64, String>) -> Value {
    let from_id = header.from_id.as_deref().map(peer_number);
    let from = from_id
        .and_then(|id| names.get(&id).cloned())
        .or_else(|| header.from_name.clone())
        .unwrap_or_default();
    json!({
        "from_id": from_id,
        "from": from,
        "date": header.date,
        "post_author": header.post_author,
    })
}

/// Returns the numeric id of a peer.
fn peer_number(peer: &Peer) -> i64 {
    match peer {
        Peer::PeerUser { user_id } => *user_id,
        Peer::PeerChat { chat_id } => *chat_id,
        Peer::PeerChannel { channel_id } => *channel_id,
    }
}

/// Renders the attachments of a message as a list of file records.
///
/// Documents carry the file name (`documentAttributeFilename`), MIME type, size
/// and file id; photos carry just their id. This is what lets a downstream
/// index search for `Формулы_2026.docx` rather than only `document`.
fn files_record(media: Option<&MessageMedia>) -> Value {
    let Some(media) = media else {
        return Value::Array(Vec::new());
    };
    let mut files = Vec::new();
    match media {
        MessageMedia::MessageMediaDocument {
            document,
            alt_documents,
            ..
        } => {
            if let Some(entry) = document.as_deref().and_then(document_entry) {
                files.push(entry);
            }
            if let Some(alts) = alt_documents {
                files.extend(alts.iter().filter_map(document_entry));
            }
        }
        MessageMedia::MessageMediaPhoto { photo, .. } => {
            if let Some(photo) = photo.as_deref() {
                files.push(match photo {
                    Photo::Photo { id, .. } => {
                        json!({ "kind": "photo", "id": id.to_string() })
                    }
                    Photo::PhotoEmpty { id } => json!({ "kind": "photo", "id": id.to_string() }),
                });
            }
        }
        _ => {}
    }
    Value::Array(files)
}

/// Renders one document as a file record, or `None` for an empty document.
fn document_entry(document: &Document) -> Option<Value> {
    let Document::Document {
        id,
        mime_type,
        size,
        dc_id,
        attributes,
        ..
    } = document
    else {
        return None;
    };
    let name = attributes.iter().find_map(|attribute| match attribute {
        DocumentAttribute::DocumentAttributeFilename { file_name } => Some(file_name.clone()),
        _ => None,
    });
    Some(json!({
        "kind": "document",
        "name": name,
        "mime": mime_type,
        "size": size,
        "dc_id": dc_id,
        "id": id.to_string(),
    }))
}

/// Maps a media object to a short kind string.
fn media_kind(media: &MessageMedia) -> &'static str {
    match media {
        MessageMedia::MessageMediaEmpty => "",
        MessageMedia::MessageMediaPhoto { .. } => "photo",
        MessageMedia::MessageMediaDocument { .. } => "document",
        MessageMedia::MessageMediaWebPage { .. } => "webpage",
        MessageMedia::MessageMediaPoll { .. } => "poll",
        MessageMedia::MessageMediaGeo { .. } | MessageMedia::MessageMediaGeoLive { .. } => "geo",
        MessageMedia::MessageMediaVenue { .. } => "venue",
        MessageMedia::MessageMediaContact { .. } => "contact",
        MessageMedia::MessageMediaDice { .. } => "dice",
        MessageMedia::MessageMediaGame { .. } => "game",
        MessageMedia::MessageMediaInvoice { .. } => "invoice",
        MessageMedia::MessageMediaStory { .. } => "story",
        MessageMedia::MessageMediaPaidMedia { .. } => "paid_media",
        _ => "other",
    }
}

/// Builds a peer-id to display-name map from chats and users.
fn names(chats: &[Chat], users: &[User]) -> HashMap<i64, String> {
    let mut names = HashMap::new();
    for user in users {
        if let User::User {
            id,
            first_name,
            last_name,
            ..
        } = user
        {
            let name = format!(
                "{} {}",
                first_name.as_deref().unwrap_or(""),
                last_name.as_deref().unwrap_or("")
            );
            names.insert(*id, name.trim().to_owned());
        }
    }
    for chat in chats {
        let (id, title) = match chat {
            Chat::Chat { id, title, .. }
            | Chat::Channel { id, title, .. }
            | Chat::ChatForbidden { id, title }
            | Chat::ChannelForbidden { id, title, .. } => (*id, title.clone()),
            _ => continue,
        };
        names.insert(id, title);
    }
    names
}

/// Formats a Unix timestamp as `YYYY-MM-DDThh:mm:ssZ`.
#[must_use]
pub fn unix_to_iso(seconds: i64) -> String {
    let days = seconds.div_euclid(86_400);
    let secs = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        secs / 3600,
        (secs % 3600) / 60,
        secs % 60
    )
}

/// Converts days since the Unix epoch to a civil `(year, month, day)`.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let doe = days.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if month <= 2 { year + 1 } else { year }, month, day)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{message_records, unix_to_iso};

    #[test]
    fn unix_timestamps_format_as_iso() {
        assert_eq!(unix_to_iso(0), "1970-01-01T00:00:00Z");
        assert_eq!(unix_to_iso(1_000_000_000), "2001-09-09T01:46:40Z");
        assert_eq!(unix_to_iso(1_700_000_000), "2023-11-14T22:13:20Z");
    }

    #[test]
    fn non_message_pages_render_as_an_empty_list() {
        let object = rtd_tg::Object::Bool(Box::new(rtd_tg::Bool::BoolTrue));
        assert_eq!(message_records(&object), json!([]));
    }

    #[test]
    fn empty_messages_are_skipped() {
        use rtd_tg::{Message, MessagesMessages, Object};

        let object = Object::MessagesMessages(Box::new(MessagesMessages::Messages {
            messages: vec![Message::MessageEmpty {
                flags: 0,
                id: 7,
                peer_id: None,
            }],
            topics: Vec::new(),
            chats: Vec::new(),
            users: Vec::new(),
        }));
        assert_eq!(message_records(&object), json!([]));
    }
}
