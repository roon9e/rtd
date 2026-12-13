//! Account operations, defined once and reused by the CLI and the MCP server.
//!
//! An operation is transport-agnostic: it talks to an [`Invoker`], which the live
//! runtime implements over the connected client and tests implement over a fake.
//! Each operation is described once in the [`registry`], and both front-ends
//! render that description (a subcommand or an MCP tool), so they cannot drift.

use rtd_client::Result;
use rtd_client::message::{
    MediaOptions, RequestBuilder, build_send_media, build_send_media_with, dice_media,
    document_media,
};
use rtd_client::rich::RichMessage;
use rtd_tg::UpdatesGetDifference;
use rtd_tg::{
    AccountGetAuthorizations, AccountGetPrivacy, AccountResetAuthorization, AccountSetPrivacy,
    AuthLogOut, Chat, ContactsResolveUsername, Dialog, HelpGetConfig, InputMedia, InputMessage,
    InputPeer, InputPrivacyKey, InputPrivacyRule, InputReplyTo, MessagesDeleteMessages,
    MessagesDialogs, MessagesEditMessage, MessagesFilter, MessagesForwardMessages,
    MessagesGetDialogs, MessagesGetForumTopics, MessagesGetHistory, MessagesGetMessages,
    MessagesGetMessagesViews, MessagesGetReplies, MessagesGetUnreadMentions, MessagesReadHistory,
    MessagesSaveDraft, MessagesSearch, MessagesSearchGlobal, MessagesSendReaction,
    MessagesSetTyping, MessagesUpdatePinnedMessage, Method, Object, Peer, Reaction,
    SendMessageAction, User,
};
use rtd_tg::{
    AccountGetBusinessChatLinks, AccountGetConnectedBots, AccountResolveBusinessChatLink,
    MessagesGetQuickReplies,
};
use rtd_tg::{
    AccountGetNotifySettings, AccountUpdateNotifySettings, InputNotifyPeer,
    InputPeerNotifySettings, StatsGetBroadcastStats, StatsGetMegagroupStats, UsersGetFullUser,
};
use rtd_tg::{
    AccountGetPassword, HelpGetAppConfig, HelpGetCdnConfig, HelpGetNearestDc,
    MessagesEditChatAbout, MessagesGetPinnedDialogs,
};
use rtd_tg::{
    AccountGetPasswordSettings, AccountPassword, AccountPasswordInputSettings,
    AccountUpdatePasswordSettings, PasswordKdfAlgo,
};
use rtd_tg::{
    AccountUpdateBusinessAwayMessage, AccountUpdateBusinessGreetingMessage,
    AccountUpdateBusinessIntro, AccountUpdateBusinessLocation, AccountUpdateBusinessWorkHours,
    BusinessAwayMessageSchedule, BusinessWeeklyOpen, BusinessWorkHours, InputBusinessAwayMessage,
    InputBusinessGreetingMessage, InputBusinessIntro, InputBusinessRecipients,
};
use rtd_tg::{
    AccountUpdateProfile, AccountUpdateUsername, ContactsAddContact, ContactsBlock,
    ContactsDeleteContacts, ContactsGetContacts, ContactsSearch, ContactsUnblock,
    MessagesCreateForumTopic, MessagesEditForumTopic, MessagesGetCommonChats,
    MessagesUpdatePinnedForumTopic,
};
use rtd_tg::{
    BotCommand, BotCommandScope, BotMenuButton, BotsGetBotCommands, BotsGetBotMenuButton,
    BotsResetBotCommands, BotsSetBotCommands, BotsSetBotMenuButton, InputCheckPasswordSRP,
    MessagesGetGameHighScores, MessagesGetMessageReactionsList, MessagesGetPollResults,
    MessagesGetUnreadReactions, MessagesReadReactions, MessagesSendPaidReaction, MessagesSendVote,
    MessagesSetGameScore, MessagesTranscribeAudio, PaymentsGetStarsRevenueStats,
    PaymentsGetStarsRevenueWithdrawalUrl, PaymentsGetStarsStatus, PaymentsGetStarsTransactions,
    StoriesGetStoriesViews, StoriesIncrementStoryViews,
};
use rtd_tg::{
    ChannelParticipantsFilter, ChannelsCreateChannel, ChannelsDeleteChannel, ChannelsEditAdmin,
    ChannelsEditBanned, ChannelsEditTitle, ChannelsGetAdminLog, ChannelsGetMessages,
    ChannelsGetParticipants, ChannelsJoinChannel, ChannelsLeaveChannel, ChannelsToggleForum,
    ChannelsToggleSlowMode, ChatAdminRights, ChatBannedRights, FoldersEditPeerFolders,
    InputChannel, InputDialogPeer, InputFolderPeer, InputUser, MessagesCreateChat,
    MessagesDeleteHistory, MessagesMarkDialogUnread,
};
use rtd_tg::{
    ChannelsEditPhoto, DocumentAttribute, InputChatPhoto, InputFile, InputFileLocation,
    MessagesEditChatPhoto, PhotosUploadProfilePhoto,
};
use rtd_tg::{
    ChannelsGetFullChannel, MessagesGetFullChat, MessagesGetMessageEditData, PhotosGetUserPhotos,
};
use rtd_tg::{
    DataJSON, InputGroupCall, InputPhoneCall, PhoneCallDiscardReason, PhoneDiscardCall,
    PhoneJoinGroupCall, PhoneLeaveGroupCall,
};
use rtd_tg::{InputBotApp, MessagesRequestAppWebView};
use rtd_tg::{
    InputEncryptedChat, InputEncryptedFile, MessagesAcceptEncryption, MessagesRequestEncryption,
    MessagesSendEncrypted, MessagesSendEncryptedFile, MessagesSendEncryptedService,
};
use rtd_tg::{InputGeoPoint, Poll, PollAnswer, TextWithEntities};
use rtd_tg::{
    InputInvoice, PaymentsCheckCanSendGift, PaymentsGetPaymentForm, PaymentsPaymentForm,
    PaymentsSendStarsForm, WalletGetState, WalletGetTransactions, WalletSendTransfer,
};
use rtd_tg::{
    InputSavedStarGift, PaymentsConvertStarGift, PaymentsDeleteStarGift, PaymentsDisplayStarGift,
    PaymentsSaveStarGift, PaymentsTransferStarGift, PaymentsUpgradeStarGift,
};
use rtd_tg::{
    InputStickerSet, MessagesGetAllStickers, MessagesGetPeerDialogs, MessagesGetStickerSet,
    MessagesSearchStickerSets,
};
use rtd_tg::{
    MessagesCheckChatInvite, MessagesDeleteExportedChatInvite, MessagesEditExportedChatInvite,
    MessagesExportChatInvite, MessagesGetChatInviteImporters, MessagesGetExportedChatInvite,
    MessagesGetExportedChatInvites, MessagesHideAllChatJoinRequests, MessagesHideChatJoinRequest,
    MessagesImportChatInvite,
};
use rtd_tg::{
    MessagesDeleteScheduledMessages, MessagesGetScheduledHistory, MessagesGetScheduledMessages,
    MessagesSendScheduledMessages,
};
use rtd_tg::{
    MessagesGetBotCallbackAnswer, MessagesGetInlineBotResults, MessagesSendInlineBotResult,
};
use rtd_tg::{MessagesProlongWebView, MessagesRequestSimpleWebView, MessagesRequestWebView};
use rtd_tg::{
    PaymentsGetSavedStarGifts, PaymentsGetStarGiftCollections, PaymentsGetStarGifts,
    PaymentsGetStarsGiftOptions, PaymentsGetUniqueStarGift,
};
use rtd_tg::{
    PremiumApplyBoost, PremiumGetBoostsList, PremiumGetBoostsStatus, PremiumGetMyBoosts,
    PremiumGetUserBoosts,
};
use rtd_tg::{
    StoriesGetPeerStories, StoriesGetStoriesArchive, StoriesReadStories, StoriesSendReaction,
    StoriesSendStory,
};

/// Options for a text send.
#[derive(Debug, Clone, Default)]
pub struct SendOptions {
    /// Sends without a notification sound.
    pub silent: bool,
    /// Disables the link preview.
    pub no_webpage: bool,
    /// Schedules the send for a Unix timestamp.
    pub schedule_date: Option<i32>,
    /// Replies to a message or posts into a forum topic.
    pub reply_to: Option<InputReplyTo>,
}

/// Builds a `messages.sendMessage` request with `options`.
///
/// # Errors
///
/// Returns the invoker's error.
pub fn send_text(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    text: &str,
    options: SendOptions,
) -> Result<Object> {
    let mut builder = RequestBuilder::new(peer, text);
    if options.silent {
        builder = builder.silent();
    }
    if options.no_webpage {
        builder = builder.no_webpage();
    }
    if let Some(date) = options.schedule_date {
        builder = builder.schedule_date(date);
    }
    if let Some(reply_to) = options.reply_to {
        builder = builder.reply_to(reply_to);
    }
    invoker.invoke(builder.build())
}

/// Sends a rich message (`rich`) to `peer` (`messages.sendMessage`).
///
/// The plain-text field is left empty; the content travels in the rich
/// message, which the server parses (for `Markdown`/`Html`) or renders as-is
/// (for `Blocks`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn send_rich(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    rich: RichMessage,
    options: SendOptions,
) -> Result<Object> {
    let mut builder = RequestBuilder::new(peer, "").rich_message(rich);
    if options.silent {
        builder = builder.silent();
    }
    if options.no_webpage {
        builder = builder.no_webpage();
    }
    if let Some(date) = options.schedule_date {
        builder = builder.schedule_date(date);
    }
    if let Some(reply_to) = options.reply_to {
        builder = builder.reply_to(reply_to);
    }
    invoker.invoke(builder.build())
}

/// Edits message `id` in `peer` to the rich message `rich`
/// (`messages.editMessage`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn edit_rich(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    id: i32,
    rich: RichMessage,
) -> Result<Object> {
    invoker.invoke(Method::MessagesEditMessage(Box::new(MessagesEditMessage {
        flags: 0,
        no_webpage: false,
        invert_media: false,
        peer: Box::new(peer),
        id,
        message: None,
        media: None,
        reply_markup: None,
        entities: None,
        schedule_date: None,
        schedule_repeat_period: None,
        quick_reply_shortcut_id: None,
        rich_message: Some(Box::new(rich.into_input())),
    })))
}

/// The outcome of a Markdown-file send: how many messages were sent and their
/// ids in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RichSend {
    /// The number of rich messages sent.
    pub parts: usize,
    /// The id of each sent message, in order.
    pub message_ids: Vec<i32>,
}

/// Reads a local Markdown file and sends it to `peer` as one or more rich
/// messages (`messages.sendMessage` with `inputRichMessageMarkdown`).
///
/// When `split` is set the document is broken on block boundaries so no part
/// exceeds `limit` characters; a formula is never cut.
///
/// # Errors
///
/// Returns an I/O error when `path` cannot be read or the invoker's error.
pub fn send_markdown_file(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    path: &str,
    options: SendOptions,
    split: bool,
    limit: usize,
) -> Result<RichSend> {
    let source = std::fs::read_to_string(path)?;
    let parts = if split {
        split_markdown(&source, limit)
    } else {
        vec![source]
    };
    let mut message_ids = Vec::with_capacity(parts.len());
    for part in &parts {
        let object = send_rich(
            invoker,
            peer.clone(),
            RichMessage::markdown(part.clone()),
            options.clone(),
        )?;
        message_ids.push(update_message_id(&object).unwrap_or(0));
    }
    Ok(RichSend {
        parts: parts.len(),
        message_ids,
    })
}

/// Returns the message id carried by an updates result, if any.
fn update_message_id(object: &Object) -> Option<i32> {
    let Object::Updates(updates) = object else {
        return None;
    };
    let updates = match updates.as_ref() {
        rtd_tg::Updates::Updates { updates, .. }
        | rtd_tg::Updates::UpdatesCombined { updates, .. } => updates,
        _ => return None,
    };
    updates.iter().find_map(|update| match update {
        rtd_tg::Update::UpdateMessageID { id, .. } => Some(*id),
        _ => None,
    })
}

/// Splits `source` into Markdown chunks no longer than `limit` characters.
///
/// The document is broken on blank-line block boundaries - so an inline
/// formula, which cannot span a blank line, is never cut - and a Markdown
/// table is kept whole unless it alone exceeds `limit`, in which case it is
/// split by rows with its header repeated on each continuation.
#[must_use]
pub fn split_markdown(source: &str, limit: usize) -> Vec<String> {
    let limit = limit.max(1);
    let mut pieces = Vec::new();
    for block in markdown_blocks(source) {
        if block.chars().count() <= limit || !is_table(&block) {
            pieces.push(block);
        } else {
            pieces.extend(split_table(&block, limit));
        }
    }
    let mut chunks = Vec::new();
    let mut chunk = String::new();
    for piece in pieces {
        if chunk.is_empty() {
            chunk = piece;
        } else if chunk.chars().count() + 2 + piece.chars().count() <= limit {
            chunk.push_str("\n\n");
            chunk.push_str(&piece);
        } else {
            chunks.push(std::mem::take(&mut chunk));
            chunk = piece;
        }
    }
    if !chunk.is_empty() {
        chunks.push(chunk);
    }
    if chunks.is_empty() {
        chunks.push(String::new());
    }
    chunks
}

/// Splits `source` into blocks separated by blank lines.
fn markdown_blocks(source: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    for line in source.lines() {
        if line.trim().is_empty() {
            if !current.is_empty() {
                blocks.push(current.join("\n"));
                current.clear();
            }
        } else {
            current.push(line);
        }
    }
    if !current.is_empty() {
        blocks.push(current.join("\n"));
    }
    blocks
}

/// Reports whether a block is a Markdown table (its first line is a row).
fn is_table(block: &str) -> bool {
    block
        .lines()
        .next()
        .is_some_and(|line| line.trim_start().starts_with('|'))
}

/// Reports whether a Markdown table line is its separator (`|---|:--:|`).
fn is_table_separator(line: &str) -> bool {
    let line = line.trim();
    !line.is_empty()
        && line.starts_with('|')
        && line.chars().all(|ch| matches!(ch, '|' | '-' | ':' | ' '))
        && line.contains('-')
}

/// Splits one oversized Markdown table into chunks with a repeated header.
fn split_table(block: &str, limit: usize) -> Vec<String> {
    let lines: Vec<&str> = block.lines().collect();
    let (prefix, rows) = match lines.as_slice() {
        [header, separator, rest @ ..] if is_table_separator(separator) => {
            (format!("{header}\n{separator}"), rest.to_vec())
        }
        _ => return vec![block.to_owned()],
    };
    let mut chunks = Vec::new();
    let mut chunk = prefix.clone();
    let mut body = 0usize;
    for row in rows {
        let projected = chunk.chars().count() + 1 + row.chars().count();
        if body > 0 && projected > limit {
            chunks.push(std::mem::take(&mut chunk));
            chunk = prefix.clone();
            body = 0;
        }
        chunk.push('\n');
        chunk.push_str(row);
        body += 1;
    }
    if body > 0 || chunks.is_empty() {
        chunks.push(chunk);
    }
    chunks
}

/// Sends a dice with `emoticon` (`messages.sendMedia`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn send_dice(invoker: &mut impl Invoker, peer: InputPeer, emoticon: &str) -> Result<Object> {
    invoker.invoke(build_send_media(peer, dice_media(emoticon), ""))
}

/// Sends already-uploaded `media` with `caption` (`messages.sendMedia`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn send_media(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    caption: &str,
    media: InputMedia,
) -> Result<Object> {
    invoker.invoke(build_send_media(peer, media, caption))
}

/// Sends a poll (`messages.sendMedia` with a poll).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn send_poll(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    question: &str,
    answers: Vec<&str>,
    multiple_choice: bool,
    quiz: bool,
    public_voters: bool,
) -> Result<Object> {
    let answers = answers
        .into_iter()
        .map(|answer| PollAnswer::InputPollAnswer {
            flags: 0,
            text: Box::new(TextWithEntities {
                text: answer.to_owned(),
                entities: Vec::new(),
            }),
            media: None,
        })
        .collect();
    let poll = Poll {
        id: 0,
        flags: 0,
        closed: false,
        public_voters,
        multiple_choice,
        quiz,
        open_answers: false,
        revoting_disabled: false,
        shuffle_answers: false,
        hide_results_until_close: false,
        creator: false,
        subscribers_only: false,
        question: Box::new(TextWithEntities {
            text: question.to_owned(),
            entities: Vec::new(),
        }),
        answers,
        close_period: None,
        close_date: None,
        countries_iso2: None,
        hash: 0,
    };
    let media = InputMedia::InputMediaPoll {
        flags: 0,
        poll: Box::new(poll),
        correct_answers: None,
        attached_media: None,
        solution: None,
        solution_entities: None,
        solution_media: None,
    };
    invoker.invoke(build_send_media(peer, media, ""))
}

/// Sends a geolocation (`messages.sendMedia` with a geo point).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn send_geo(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    lat: f64,
    long: f64,
) -> Result<Object> {
    let media = InputMedia::InputMediaGeoPoint {
        geo_point: Box::new(geo_point(lat, long)),
    };
    invoker.invoke(build_send_media(peer, media, ""))
}

/// Sends a venue (`messages.sendMedia` with a venue).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn send_venue(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    lat: f64,
    long: f64,
    title: &str,
    address: &str,
) -> Result<Object> {
    let media = InputMedia::InputMediaVenue {
        geo_point: Box::new(geo_point(lat, long)),
        title: title.to_owned(),
        address: address.to_owned(),
        provider: String::new(),
        venue_id: String::new(),
        venue_type: String::new(),
    };
    invoker.invoke(build_send_media(peer, media, ""))
}

/// Sends media Telegram fetches from a URL (`messages.sendMedia` with an
/// external photo or document).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn send_url(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    url: &str,
    as_document: bool,
    caption: &str,
) -> Result<Object> {
    let media = if as_document {
        InputMedia::InputMediaDocumentExternal {
            flags: 0,
            spoiler: false,
            url: url.to_owned(),
            ttl_seconds: None,
            video_cover: None,
            video_timestamp: None,
        }
    } else {
        InputMedia::InputMediaPhotoExternal {
            flags: 0,
            spoiler: false,
            url: url.to_owned(),
            ttl_seconds: None,
        }
    };
    invoker.invoke(build_send_media(peer, media, caption))
}

/// Uploads a local file and sends it to `peer` as a document
/// (`messages.sendMedia`).
///
/// # Errors
///
/// Returns an I/O error when `path` cannot be read, an upload error, or the
/// invoker's error.
pub fn send_file(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    path: &str,
    caption: &str,
    silent: bool,
) -> Result<Object> {
    let data = std::fs::read(path)?;
    let name = std::path::Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("file");
    let file = invoker.upload_file(name, &data)?;
    let attributes = vec![DocumentAttribute::DocumentAttributeFilename {
        file_name: name.to_owned(),
    }];
    let media = document_media(file, mime_of(name), attributes);
    let options = MediaOptions {
        silent,
        ..MediaOptions::default()
    };
    invoker.invoke(build_send_media_with(peer, media, caption, options))
}

/// Downloads the media of message `msg_id` and writes it to `path`, returning
/// the number of bytes written.
///
/// # Errors
///
/// Returns an error when the message is missing or carries no downloadable
/// media, an I/O error when `path` cannot be written, or the invoker's error.
pub fn download_media(invoker: &mut impl Invoker, msg_id: i32, path: &str) -> Result<usize> {
    let object = get_messages(invoker, vec![msg_id])?;
    let message = first_message(&object)
        .ok_or_else(|| rtd_client::Error::Unexpected(format!("message {msg_id} not found")))?;
    let location = crate::media::media_location(message).ok_or_else(|| {
        rtd_client::Error::Unexpected(format!("message {msg_id} has no downloadable media"))
    })?;
    let bytes = invoker.download(location.location, location.size, location.dc)?;
    std::fs::write(path, &bytes)?;
    Ok(bytes.len())
}

/// Returns the first message in a `messages.getMessages` result.
fn first_message(object: &Object) -> Option<&rtd_tg::Message> {
    let Object::MessagesMessages(page) = object else {
        return None;
    };
    match page.as_ref() {
        rtd_tg::MessagesMessages::Messages { messages, .. }
        | rtd_tg::MessagesMessages::MessagesSlice { messages, .. }
        | rtd_tg::MessagesMessages::ChannelMessages { messages, .. } => messages.first(),
        rtd_tg::MessagesMessages::MessagesNotModified { .. } => None,
    }
}

/// Guesses a MIME type from a file name's extension.
fn mime_of(name: &str) -> &'static str {
    match name.rsplit('.').next().unwrap_or("") {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "mp4" => "video/mp4",
        "mp3" => "audio/mpeg",
        "pdf" => "application/pdf",
        _ => "application/octet-stream",
    }
}
///
/// # Errors
///
/// Returns the invoker's error.
pub fn send_contact(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    phone_number: &str,
    first_name: &str,
    last_name: &str,
) -> Result<Object> {
    let media = InputMedia::InputMediaContact {
        phone_number: phone_number.to_owned(),
        first_name: first_name.to_owned(),
        last_name: last_name.to_owned(),
        vcard: String::new(),
    };
    invoker.invoke(build_send_media(peer, media, ""))
}

/// Builds a non-empty input geo point.
fn geo_point(lat: f64, long: f64) -> InputGeoPoint {
    InputGeoPoint::InputGeoPoint {
        flags: 0,
        lat,
        long,
        accuracy_radius: None,
    }
}

/// Updates a group's description (`messages.editChatAbout`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn edit_chat_about(invoker: &mut impl Invoker, peer: InputPeer, about: &str) -> Result<Object> {
    invoker.invoke(Method::MessagesEditChatAbout(Box::new(
        MessagesEditChatAbout {
            peer: Box::new(peer),
            about: about.to_owned(),
        },
    )))
}

/// Reads the account's 2FA password state (`account.getPassword`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_password(invoker: &mut impl Invoker) -> Result<Object> {
    invoker.invoke(Method::AccountGetPassword(Box::new(AccountGetPassword)))
}

/// Reads the 2FA password settings (`account.getPasswordSettings`).
///
/// `password` is the current 2FA password; pass an empty string when none is
/// set.
///
/// # Errors
///
/// Returns the invoker's error, or a crypto error computing the SRP proof.
pub fn get_password_settings(invoker: &mut impl Invoker, password: &str) -> Result<Object> {
    let state = fetch_password_state(invoker)?;
    let proof = password_proof(&state, password.as_bytes())?;
    invoker.invoke(Method::AccountGetPasswordSettings(Box::new(
        AccountGetPasswordSettings {
            password: Box::new(proof),
        },
    )))
}

/// Enables or changes the 2FA password (`account.updatePasswordSettings`).
///
/// `current` is the existing password (empty when none is set); `new_password`
/// becomes the new one.
///
/// # Errors
///
/// Returns the invoker's error, or a crypto error computing the SRP proof or
/// the new verifier.
pub fn set_password(
    invoker: &mut impl Invoker,
    current: &str,
    new_password: &str,
    hint: Option<&str>,
) -> Result<Object> {
    let state = fetch_password_state(invoker)?;
    let proof = password_proof(&state, current.as_bytes())?;
    let input = input_from_algo(&state.new_algo)?;
    let (password_hash, salt) = rtd_crypto::srp::new_hash(new_password.as_bytes(), &input)?;
    let new_algo = with_salt1(&state.new_algo, salt);
    let settings = AccountPasswordInputSettings {
        flags: 0,
        new_algo: Some(Box::new(new_algo)),
        new_password_hash: Some(password_hash),
        hint: hint.map(str::to_owned),
        email: None,
        new_secure_settings: None,
    };
    invoker.invoke(Method::AccountUpdatePasswordSettings(Box::new(
        AccountUpdatePasswordSettings {
            password: Box::new(proof),
            new_settings: Box::new(settings),
        },
    )))
}

/// Removes the 2FA password (`account.updatePasswordSettings`).
///
/// # Errors
///
/// Returns the invoker's error, or a crypto error computing the SRP proof.
pub fn remove_password(invoker: &mut impl Invoker, current: &str) -> Result<Object> {
    let state = fetch_password_state(invoker)?;
    let proof = password_proof(&state, current.as_bytes())?;
    let settings = AccountPasswordInputSettings {
        flags: 0,
        new_algo: None,
        new_password_hash: None,
        hint: None,
        email: None,
        new_secure_settings: None,
    };
    invoker.invoke(Method::AccountUpdatePasswordSettings(Box::new(
        AccountUpdatePasswordSettings {
            password: Box::new(proof),
            new_settings: Box::new(settings),
        },
    )))
}

/// Fetches the account password state (`account.getPassword`).
fn fetch_password_state(invoker: &mut impl Invoker) -> Result<AccountPassword> {
    match invoker.invoke(Method::AccountGetPassword(Box::new(AccountGetPassword)))? {
        Object::AccountPassword(state) => Ok(*state),
        other => Err(rtd_client::Error::Unexpected(format!(
            "account.getPassword returned unexpected constructor {:#010x}",
            other.type_id()
        ))),
    }
}

/// Builds the SRP proof for `password` against `state`.
fn password_proof(state: &AccountPassword, password: &[u8]) -> Result<InputCheckPasswordSRP> {
    let (Some(algo), Some(srp_b), Some(srp_id)) = (&state.current_algo, &state.srp_b, state.srp_id)
    else {
        if password.is_empty() {
            return Ok(InputCheckPasswordSRP::InputCheckPasswordEmpty);
        }
        return Err(rtd_client::Error::Unexpected(
            "no 2FA password is set, but one was provided".to_owned(),
        ));
    };
    let input = input_from_algo(algo)?;
    let scalar = rtd_crypto::random_bytes(256);
    let answer = rtd_crypto::srp::hash(password, srp_b, &scalar, &input)?;
    Ok(InputCheckPasswordSRP::InputCheckPasswordSRP {
        srp_id,
        a: answer.a,
        m1: answer.m1,
    })
}

/// Converts a `PasswordKdfAlgo` into SRP input parameters.
fn input_from_algo(algo: &PasswordKdfAlgo) -> Result<rtd_crypto::srp::Input> {
    match algo {
        PasswordKdfAlgo::PasswordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPow {
            salt1,
            salt2,
            g,
            p,
        } => Ok(rtd_crypto::srp::Input {
            salt1: salt1.clone(),
            salt2: salt2.clone(),
            g: *g,
            p: p.clone(),
        }),
        PasswordKdfAlgo::PasswordKdfAlgoUnknown => Err(rtd_client::Error::Unexpected(
            "unsupported password KDF algorithm".to_owned(),
        )),
    }
}

/// Returns `algo` with its `salt1` replaced by `salt1` (for a new verifier).
fn with_salt1(algo: &PasswordKdfAlgo, salt1: Vec<u8>) -> PasswordKdfAlgo {
    match algo {
        PasswordKdfAlgo::PasswordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPow {
            salt2,
            g,
            p,
            ..
        } => PasswordKdfAlgo::PasswordKdfAlgoSHA256SHA256PBKDF2HMACSHA512iter100000SHA256ModPow {
            salt1,
            salt2: salt2.clone(),
            g: *g,
            p: p.clone(),
        },
        other => other.clone(),
    }
}

/// Sets the account profile photo from an uploaded file
/// (`photos.uploadProfilePhoto`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn upload_profile_photo(invoker: &mut impl Invoker, file: InputFile) -> Result<Object> {
    invoker.invoke(Method::PhotosUploadProfilePhoto(Box::new(
        PhotosUploadProfilePhoto {
            flags: 0,
            fallback: false,
            bot: None,
            file: Some(Box::new(file)),
            video: None,
            video_start_ts: None,
            video_emoji_markup: None,
        },
    )))
}

/// Sets a channel's photo from an uploaded file (`channels.editPhoto`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn edit_channel_photo(
    invoker: &mut impl Invoker,
    channel: InputChannel,
    file: InputFile,
) -> Result<Object> {
    invoker.invoke(Method::ChannelsEditPhoto(Box::new(ChannelsEditPhoto {
        channel: Box::new(channel),
        photo: Box::new(uploaded_chat_photo(file)),
    })))
}

/// Sets a basic group's photo from an uploaded file (`messages.editChatPhoto`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn edit_chat_photo(
    invoker: &mut impl Invoker,
    chat_id: i64,
    file: InputFile,
) -> Result<Object> {
    invoker.invoke(Method::MessagesEditChatPhoto(Box::new(
        MessagesEditChatPhoto {
            chat_id,
            photo: Box::new(uploaded_chat_photo(file)),
        },
    )))
}

/// Wraps an uploaded file as an `InputChatUploadedPhoto`.
fn uploaded_chat_photo(file: InputFile) -> InputChatPhoto {
    InputChatPhoto::InputChatUploadedPhoto {
        flags: 0,
        file: Some(Box::new(file)),
        video: None,
        video_start_ts: None,
        video_emoji_markup: None,
    }
}

/// Opens a bot web app (`messages.requestWebView`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn open_web_view(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    bot: InputUser,
    url: Option<String>,
    start_param: Option<String>,
) -> Result<Object> {
    invoker.invoke(Method::MessagesRequestWebView(Box::new(
        MessagesRequestWebView {
            flags: 0,
            from_bot_menu: false,
            silent: false,
            compact: false,
            fullscreen: false,
            peer: Box::new(peer),
            bot: Box::new(bot),
            url,
            start_param,
            theme_params: None,
            platform: "web".to_owned(),
            reply_to: None,
            send_as: None,
        },
    )))
}

/// Opens a simple or bot-menu web app (`messages.requestSimpleWebView`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn request_simple_web_view(
    invoker: &mut impl Invoker,
    bot: InputUser,
    url: Option<String>,
    start_param: Option<String>,
) -> Result<Object> {
    invoker.invoke(Method::MessagesRequestSimpleWebView(Box::new(
        MessagesRequestSimpleWebView {
            flags: 0,
            from_switch_webview: false,
            from_side_menu: false,
            compact: false,
            fullscreen: false,
            bot: Box::new(bot),
            url,
            start_param,
            theme_params: None,
            platform: "web".to_owned(),
        },
    )))
}

/// Extends an open web app (`messages.prolongWebView`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn prolong_web_view(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    bot: InputUser,
    query_id: i64,
) -> Result<Object> {
    invoker.invoke(Method::MessagesProlongWebView(Box::new(
        MessagesProlongWebView {
            flags: 0,
            silent: false,
            peer: Box::new(peer),
            bot: Box::new(bot),
            query_id,
            reply_to: None,
            send_as: None,
        },
    )))
}

/// Sets or clears the business intro (`account.updateBusinessIntro`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn update_business_intro(
    invoker: &mut impl Invoker,
    title: Option<&str>,
    description: Option<&str>,
) -> Result<Object> {
    let intro = match (title, description) {
        (Some(title), Some(description)) => Some(Box::new(InputBusinessIntro {
            flags: 0,
            title: title.to_owned(),
            description: description.to_owned(),
            sticker: None,
        })),
        (None, None) => None,
        _ => {
            return Err(rtd_client::Error::Unexpected(
                "provide both title and description, or neither to clear".to_owned(),
            ));
        }
    };
    invoker.invoke(Method::AccountUpdateBusinessIntro(Box::new(
        AccountUpdateBusinessIntro { flags: 0, intro },
    )))
}

/// Sets the business location (`account.updateBusinessLocation`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn update_business_location(
    invoker: &mut impl Invoker,
    lat: f64,
    long: f64,
    address: Option<&str>,
) -> Result<Object> {
    invoker.invoke(Method::AccountUpdateBusinessLocation(Box::new(
        AccountUpdateBusinessLocation {
            flags: 0,
            geo_point: Some(Box::new(geo_point(lat, long))),
            address: address.map(str::to_owned),
        },
    )))
}

/// Sets or clears the business work hours (`account.updateBusinessWorkHours`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn update_business_work_hours(
    invoker: &mut impl Invoker,
    clear: bool,
    timezone: &str,
    weekly: Vec<(i32, i32)>,
) -> Result<Object> {
    let business_work_hours = if clear {
        None
    } else {
        Some(Box::new(BusinessWorkHours {
            flags: 0,
            open_now: false,
            timezone_id: timezone.to_owned(),
            weekly_open: weekly
                .into_iter()
                .map(|(start_minute, end_minute)| BusinessWeeklyOpen {
                    start_minute,
                    end_minute,
                })
                .collect(),
        }))
    };
    invoker.invoke(Method::AccountUpdateBusinessWorkHours(Box::new(
        AccountUpdateBusinessWorkHours {
            flags: 0,
            business_work_hours,
        },
    )))
}

/// Sets or clears the business greeting (`account.updateBusinessGreetingMessage`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn update_business_greeting(
    invoker: &mut impl Invoker,
    clear: bool,
    shortcut_id: i32,
    no_activity_days: i32,
) -> Result<Object> {
    let message = if clear {
        None
    } else {
        Some(Box::new(InputBusinessGreetingMessage {
            shortcut_id,
            recipients: Box::new(default_business_recipients()),
            no_activity_days,
        }))
    };
    invoker.invoke(Method::AccountUpdateBusinessGreetingMessage(Box::new(
        AccountUpdateBusinessGreetingMessage { flags: 0, message },
    )))
}

/// Sets or clears the business away message (`account.updateBusinessAwayMessage`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn update_business_away(
    invoker: &mut impl Invoker,
    clear: bool,
    shortcut_id: i32,
    offline_only: bool,
) -> Result<Object> {
    let message = if clear {
        None
    } else {
        Some(Box::new(InputBusinessAwayMessage {
            flags: 0,
            offline_only,
            shortcut_id,
            schedule: Box::new(BusinessAwayMessageSchedule::BusinessAwayMessageScheduleAlways),
            recipients: Box::new(default_business_recipients()),
        }))
    };
    invoker.invoke(Method::AccountUpdateBusinessAwayMessage(Box::new(
        AccountUpdateBusinessAwayMessage { flags: 0, message },
    )))
}

/// Recipients for a business greeting/away message: all existing and new chats.
fn default_business_recipients() -> InputBusinessRecipients {
    InputBusinessRecipients {
        flags: 0,
        existing_chats: true,
        new_chats: true,
        contacts: true,
        non_contacts: false,
        exclude_selected: false,
        users: None,
    }
}

/// Sends a bot game (`messages.sendMedia` with a game).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn send_game(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    bot: InputUser,
    short_name: &str,
) -> Result<Object> {
    let media = rtd_client::message::game_media(bot, short_name);
    invoker.invoke(build_send_media(peer, media, ""))
}

/// Opens a bot mini-app (`messages.requestAppWebView`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn open_app_web_view(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    bot: InputUser,
    short_name: &str,
    start_param: Option<String>,
) -> Result<Object> {
    invoker.invoke(Method::MessagesRequestAppWebView(Box::new(
        MessagesRequestAppWebView {
            flags: 0,
            write_allowed: false,
            compact: false,
            fullscreen: false,
            peer: Box::new(peer),
            app: Box::new(InputBotApp::InputBotAppShortName {
                bot_id: Box::new(bot),
                short_name: short_name.to_owned(),
            }),
            start_param,
            theme_params: None,
            platform: "web".to_owned(),
        },
    )))
}

/// Reads the server app configuration (`help.getAppConfig`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_app_config(invoker: &mut impl Invoker, hash: i32) -> Result<Object> {
    invoker.invoke(Method::HelpGetAppConfig(Box::new(HelpGetAppConfig {
        hash,
    })))
}

/// Reads the nearest datacenter (`help.getNearestDc`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_nearest_dc(invoker: &mut impl Invoker) -> Result<Object> {
    invoker.invoke(Method::HelpGetNearestDc(Box::new(HelpGetNearestDc)))
}

/// Reads the CDN configuration (`help.getCdnConfig`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_cdn_config(invoker: &mut impl Invoker) -> Result<Object> {
    invoker.invoke(Method::HelpGetCdnConfig(Box::new(HelpGetCdnConfig)))
}

/// Lists a folder's pinned dialogs (`messages.getPinnedDialogs`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_pinned_dialogs(invoker: &mut impl Invoker, folder_id: i32) -> Result<Object> {
    invoker.invoke(Method::MessagesGetPinnedDialogs(Box::new(
        MessagesGetPinnedDialogs { folder_id },
    )))
}

/// Reads a channel's full info (`channels.getFullChannel`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_full_channel(invoker: &mut impl Invoker, channel: InputChannel) -> Result<Object> {
    invoker.invoke(Method::ChannelsGetFullChannel(Box::new(
        ChannelsGetFullChannel {
            channel: Box::new(channel),
        },
    )))
}

/// Reads a basic group's full info (`messages.getFullChat`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_full_chat(invoker: &mut impl Invoker, chat_id: i64) -> Result<Object> {
    invoker.invoke(Method::MessagesGetFullChat(Box::new(MessagesGetFullChat {
        chat_id,
    })))
}

/// Reads a message's edit state (`messages.getMessageEditData`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_message_edit_data(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    id: i32,
) -> Result<Object> {
    invoker.invoke(Method::MessagesGetMessageEditData(Box::new(
        MessagesGetMessageEditData {
            peer: Box::new(peer),
            id,
        },
    )))
}

/// Reads a user's profile photos (`photos.getUserPhotos`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_user_photos(
    invoker: &mut impl Invoker,
    user: InputUser,
    offset: i32,
    max_id: i64,
    limit: i32,
) -> Result<Object> {
    invoker.invoke(Method::PhotosGetUserPhotos(Box::new(PhotosGetUserPhotos {
        user_id: Box::new(user),
        offset,
        max_id,
        limit,
    })))
}

/// Reads several dialogs at once (`messages.getPeerDialogs`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_peer_dialogs(invoker: &mut impl Invoker, peers: Vec<InputPeer>) -> Result<Object> {
    let peers = peers
        .into_iter()
        .map(|peer| InputDialogPeer::InputDialogPeer {
            peer: Box::new(peer),
        })
        .collect();
    invoker.invoke(Method::MessagesGetPeerDialogs(Box::new(
        MessagesGetPeerDialogs { peers },
    )))
}

/// Reads a sticker set (`messages.getStickerSet`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_sticker_set(
    invoker: &mut impl Invoker,
    stickerset: InputStickerSet,
    hash: i32,
) -> Result<Object> {
    invoker.invoke(Method::MessagesGetStickerSet(Box::new(
        MessagesGetStickerSet {
            stickerset: Box::new(stickerset),
            hash,
        },
    )))
}

/// Lists all installed sticker sets (`messages.getAllStickers`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_all_stickers(invoker: &mut impl Invoker, hash: i64) -> Result<Object> {
    invoker.invoke(Method::MessagesGetAllStickers(Box::new(
        MessagesGetAllStickers { hash },
    )))
}

/// Searches sticker sets (`messages.searchStickerSets`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn search_sticker_sets(invoker: &mut impl Invoker, query: &str, hash: i64) -> Result<Object> {
    invoker.invoke(Method::MessagesSearchStickerSets(Box::new(
        MessagesSearchStickerSets {
            flags: 0,
            exclude_featured: false,
            q: query.to_owned(),
            hash,
        },
    )))
}

/// Fetches messages by id (`messages.getMessages`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_messages(invoker: &mut impl Invoker, ids: Vec<i32>) -> Result<Object> {
    let id = ids
        .into_iter()
        .map(|id| InputMessage::InputMessageID { id })
        .collect();
    invoker.invoke(Method::MessagesGetMessages(Box::new(MessagesGetMessages {
        id,
    })))
}

/// Edits message `id` to `text` (`messages.editMessage`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn edit_message(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    id: i32,
    text: &str,
) -> Result<Object> {
    invoker.invoke(Method::MessagesEditMessage(Box::new(MessagesEditMessage {
        flags: 0,
        no_webpage: false,
        invert_media: false,
        peer: Box::new(peer),
        id,
        message: Some(text.to_owned()),
        media: None,
        reply_markup: None,
        entities: None,
        schedule_date: None,
        schedule_repeat_period: None,
        quick_reply_shortcut_id: None,
        rich_message: None,
    })))
}

/// Deletes messages `ids`, optionally for everyone (`messages.deleteMessages`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn delete_messages(invoker: &mut impl Invoker, ids: Vec<i32>, revoke: bool) -> Result<Object> {
    invoker.invoke(Method::MessagesDeleteMessages(Box::new(
        MessagesDeleteMessages {
            flags: if revoke { 1 } else { 0 },
            revoke,
            id: ids,
        },
    )))
}

/// Forwards messages `ids` from `from` to `to` (`messages.forwardMessages`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn forward_messages(
    invoker: &mut impl Invoker,
    from: InputPeer,
    to: InputPeer,
    ids: Vec<i32>,
) -> Result<Object> {
    let random_id = ids.iter().map(|_| random_id()).collect();
    invoker.invoke(Method::MessagesForwardMessages(Box::new(
        MessagesForwardMessages {
            flags: 0,
            silent: false,
            background: false,
            with_my_score: false,
            drop_author: false,
            drop_media_captions: false,
            noforwards: false,
            allow_paid_floodskip: false,
            from_ephemeral: false,
            from_peer: Box::new(from),
            id: ids,
            random_id,
            to_peer: Box::new(to),
            top_msg_id: None,
            reply_to: None,
            schedule_date: None,
            schedule_repeat_period: None,
            send_as: None,
            quick_reply_shortcut: None,
            effect: None,
            video_timestamp: None,
            allow_paid_stars: None,
            suggested_post: None,
        },
    )))
}

/// Marks a peer's history read up to `max_id` (`messages.readHistory`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn read_history(invoker: &mut impl Invoker, peer: InputPeer, max_id: i32) -> Result<Object> {
    invoker.invoke(Method::MessagesReadHistory(Box::new(MessagesReadHistory {
        peer: Box::new(peer),
        max_id,
    })))
}

/// Pins or unpins message `id` (`messages.updatePinnedMessage`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn update_pinned_message(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    id: i32,
    unpin: bool,
) -> Result<Object> {
    invoker.invoke(Method::MessagesUpdatePinnedMessage(Box::new(
        MessagesUpdatePinnedMessage {
            flags: 0,
            silent: false,
            unpin,
            pm_oneside: false,
            peer: Box::new(peer),
            id,
        },
    )))
}

/// Sets the typing action for `peer` (`messages.setTyping`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn set_typing(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    action: SendMessageAction,
) -> Result<Object> {
    invoker.invoke(Method::MessagesSetTyping(Box::new(MessagesSetTyping {
        flags: 0,
        peer: Box::new(peer),
        top_msg_id: None,
        action: Box::new(action),
    })))
}

/// Saves a text draft for `peer` (`messages.saveDraft`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn save_draft(invoker: &mut impl Invoker, peer: InputPeer, text: &str) -> Result<Object> {
    invoker.invoke(Method::MessagesSaveDraft(Box::new(MessagesSaveDraft {
        flags: 0,
        no_webpage: false,
        invert_media: false,
        reply_to: None,
        peer: Box::new(peer),
        message: text.to_owned(),
        entities: None,
        media: None,
        effect: None,
        suggested_post: None,
        rich_message: None,
    })))
}

/// Sends an emoji reaction to message `msg_id` (`messages.sendReaction`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn send_reaction(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    msg_id: i32,
    emoticon: &str,
) -> Result<Object> {
    invoker.invoke(Method::MessagesSendReaction(Box::new(
        MessagesSendReaction {
            flags: 0,
            big: false,
            add_to_recent: false,
            peer: Box::new(peer),
            msg_id,
            reaction: Some(vec![Reaction::ReactionEmoji {
                emoticon: emoticon.to_owned(),
            }]),
        },
    )))
}

/// Creates a basic group (`messages.createChat`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn create_group(
    invoker: &mut impl Invoker,
    title: &str,
    users: Vec<InputUser>,
) -> Result<Object> {
    invoker.invoke(Method::MessagesCreateChat(Box::new(MessagesCreateChat {
        flags: 0,
        users,
        title: title.to_owned(),
        ttl_period: None,
    })))
}

/// Creates a broadcast channel or megagroup (`channels.createChannel`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn create_channel(
    invoker: &mut impl Invoker,
    title: &str,
    about: &str,
    broadcast: bool,
    megagroup: bool,
    forum: bool,
) -> Result<Object> {
    invoker.invoke(Method::ChannelsCreateChannel(Box::new(
        ChannelsCreateChannel {
            flags: 0,
            broadcast,
            megagroup,
            for_import: false,
            forum,
            title: title.to_owned(),
            about: about.to_owned(),
            geo_point: None,
            address: None,
            ttl_period: None,
        },
    )))
}

/// Joins a channel or supergroup (`channels.joinChannel`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn join_channel(invoker: &mut impl Invoker, channel: InputChannel) -> Result<Object> {
    invoker.invoke(Method::ChannelsJoinChannel(Box::new(ChannelsJoinChannel {
        flags: 0,
        for_news: false,
        channel: Box::new(channel),
    })))
}

/// Leaves a channel or supergroup (`channels.leaveChannel`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn leave_channel(invoker: &mut impl Invoker, channel: InputChannel) -> Result<Object> {
    invoker.invoke(Method::ChannelsLeaveChannel(Box::new(
        ChannelsLeaveChannel {
            channel: Box::new(channel),
        },
    )))
}

/// Deletes a channel or supergroup (`channels.deleteChannel`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn delete_channel(invoker: &mut impl Invoker, channel: InputChannel) -> Result<Object> {
    invoker.invoke(Method::ChannelsDeleteChannel(Box::new(
        ChannelsDeleteChannel {
            channel: Box::new(channel),
        },
    )))
}

/// Sets a channel's title (`channels.editTitle`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn edit_channel_title(
    invoker: &mut impl Invoker,
    channel: InputChannel,
    title: &str,
) -> Result<Object> {
    invoker.invoke(Method::ChannelsEditTitle(Box::new(ChannelsEditTitle {
        channel: Box::new(channel),
        title: title.to_owned(),
    })))
}

/// Promotes or demotes an admin (`channels.editAdmin`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn edit_admin(
    invoker: &mut impl Invoker,
    channel: InputChannel,
    user_id: InputUser,
    full: bool,
    rank: Option<String>,
) -> Result<Object> {
    invoker.invoke(Method::ChannelsEditAdmin(Box::new(ChannelsEditAdmin {
        flags: 0,
        channel: Box::new(channel),
        user_id: Box::new(user_id),
        admin_rights: Box::new(admin_rights(full)),
        rank,
    })))
}

/// Bans or unbans a participant (`channels.editBanned`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn edit_banned(
    invoker: &mut impl Invoker,
    channel: InputChannel,
    participant: InputPeer,
    banned: bool,
    until_date: i32,
) -> Result<Object> {
    invoker.invoke(Method::ChannelsEditBanned(Box::new(ChannelsEditBanned {
        channel: Box::new(channel),
        participant: Box::new(participant),
        banned_rights: Box::new(banned_rights(banned, until_date)),
    })))
}

/// Lists a channel's recent participants (`channels.getParticipants`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_participants(
    invoker: &mut impl Invoker,
    channel: InputChannel,
    offset: i32,
    limit: i32,
) -> Result<Object> {
    invoker.invoke(Method::ChannelsGetParticipants(Box::new(
        ChannelsGetParticipants {
            channel: Box::new(channel),
            filter: Box::new(ChannelParticipantsFilter::ChannelParticipantsRecent),
            offset,
            limit,
            hash: 0,
        },
    )))
}

/// Reads a channel's admin log (`channels.getAdminLog`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_admin_log(
    invoker: &mut impl Invoker,
    channel: InputChannel,
    max_id: i64,
    min_id: i64,
    limit: i32,
) -> Result<Object> {
    invoker.invoke(Method::ChannelsGetAdminLog(Box::new(ChannelsGetAdminLog {
        flags: 0,
        channel: Box::new(channel),
        q: String::new(),
        events_filter: None,
        admins: None,
        max_id,
        min_id,
        limit,
    })))
}

/// Sets a channel's slow mode (`channels.toggleSlowMode`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn toggle_slow_mode(
    invoker: &mut impl Invoker,
    channel: InputChannel,
    seconds: i32,
) -> Result<Object> {
    invoker.invoke(Method::ChannelsToggleSlowMode(Box::new(
        ChannelsToggleSlowMode {
            channel: Box::new(channel),
            seconds,
        },
    )))
}

/// Enables or disables a group's forum mode (`channels.toggleForum`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn toggle_forum(
    invoker: &mut impl Invoker,
    channel: InputChannel,
    enabled: bool,
) -> Result<Object> {
    invoker.invoke(Method::ChannelsToggleForum(Box::new(ChannelsToggleForum {
        channel: Box::new(channel),
        enabled,
        tabs: false,
        sidebar: false,
    })))
}

/// Deletes a peer's history (`messages.deleteHistory`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn delete_history(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    max_id: i32,
    revoke: bool,
) -> Result<Object> {
    invoker.invoke(Method::MessagesDeleteHistory(Box::new(
        MessagesDeleteHistory {
            flags: 0,
            just_clear: false,
            revoke,
            peer: Box::new(peer),
            max_id,
            min_date: None,
            max_date: None,
        },
    )))
}

/// Marks a dialog read or unread (`messages.markDialogUnread`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn mark_dialog_unread(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    unread: bool,
) -> Result<Object> {
    invoker.invoke(Method::MessagesMarkDialogUnread(Box::new(
        MessagesMarkDialogUnread {
            flags: 0,
            unread,
            parent_peer: None,
            peer: Box::new(InputDialogPeer::InputDialogPeer {
                peer: Box::new(peer),
            }),
        },
    )))
}

/// Moves a peer into a folder (`folders.editPeerFolders`), e.g. the archive.
///
/// # Errors
///
/// Returns the invoker's error.
pub fn edit_peer_folders(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    folder_id: i32,
) -> Result<Object> {
    invoker.invoke(Method::FoldersEditPeerFolders(Box::new(
        FoldersEditPeerFolders {
            folder_peers: vec![InputFolderPeer {
                peer: Box::new(peer),
                folder_id,
            }],
        },
    )))
}

/// Returns full or empty admin rights.
fn admin_rights(full: bool) -> ChatAdminRights {
    ChatAdminRights {
        flags: 0,
        change_info: full,
        post_messages: full,
        edit_messages: full,
        delete_messages: full,
        ban_users: full,
        invite_users: full,
        pin_messages: full,
        add_admins: false,
        anonymous: false,
        manage_call: full,
        other: false,
        manage_topics: full,
        post_stories: full,
        edit_stories: full,
        delete_stories: full,
        manage_direct_messages: full,
        manage_ranks: false,
        manage_linked_peers: false,
        manage_welcome_messages: false,
    }
}

/// Returns banned rights that kick/ban (`banned`) or lift the restriction.
fn banned_rights(banned: bool, until_date: i32) -> ChatBannedRights {
    ChatBannedRights {
        flags: 0,
        view_messages: banned,
        send_messages: false,
        send_media: false,
        send_stickers: false,
        send_gifs: false,
        send_games: false,
        send_inline: false,
        embed_links: false,
        send_polls: false,
        change_info: false,
        invite_users: false,
        pin_messages: false,
        manage_topics: false,
        send_photos: false,
        send_videos: false,
        send_roundvideos: false,
        send_audios: false,
        send_voices: false,
        send_docs: false,
        send_plain: false,
        edit_rank: false,
        send_reactions: false,
        manage_linked_peers: false,
        until_date,
    }
}

/// Lists the account's contacts (`contacts.getContacts`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_contacts(invoker: &mut impl Invoker, hash: i64) -> Result<Object> {
    invoker.invoke(Method::ContactsGetContacts(Box::new(ContactsGetContacts {
        hash,
    })))
}

/// Searches contacts by name (`contacts.search`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn search_contacts(invoker: &mut impl Invoker, query: &str, limit: i32) -> Result<Object> {
    invoker.invoke(Method::ContactsSearch(Box::new(ContactsSearch {
        flags: 0,
        broadcasts: false,
        bots: false,
        q: query.to_owned(),
        limit,
    })))
}

/// Adds a user as a contact (`contacts.addContact`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn add_contact(
    invoker: &mut impl Invoker,
    id: InputUser,
    first_name: &str,
    last_name: &str,
    phone: &str,
) -> Result<Object> {
    invoker.invoke(Method::ContactsAddContact(Box::new(ContactsAddContact {
        flags: 0,
        add_phone_privacy_exception: false,
        id: Box::new(id),
        first_name: first_name.to_owned(),
        last_name: last_name.to_owned(),
        phone: phone.to_owned(),
        note: None,
    })))
}

/// Deletes contacts (`contacts.deleteContacts`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn delete_contacts(invoker: &mut impl Invoker, ids: Vec<InputUser>) -> Result<Object> {
    invoker.invoke(Method::ContactsDeleteContacts(Box::new(
        ContactsDeleteContacts { id: ids },
    )))
}

/// Blocks a peer (`contacts.block`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn block(invoker: &mut impl Invoker, peer: InputPeer) -> Result<Object> {
    invoker.invoke(Method::ContactsBlock(Box::new(ContactsBlock {
        flags: 0,
        my_stories_from: false,
        id: Box::new(peer),
    })))
}

/// Unblocks a peer (`contacts.unblock`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn unblock(invoker: &mut impl Invoker, peer: InputPeer) -> Result<Object> {
    invoker.invoke(Method::ContactsUnblock(Box::new(ContactsUnblock {
        flags: 0,
        my_stories_from: false,
        id: Box::new(peer),
    })))
}

/// Lists common chats with a user (`messages.getCommonChats`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_common_chats(invoker: &mut impl Invoker, user: InputUser, limit: i32) -> Result<Object> {
    invoker.invoke(Method::MessagesGetCommonChats(Box::new(
        MessagesGetCommonChats {
            user_id: Box::new(user),
            max_id: 0,
            limit,
        },
    )))
}

/// Updates the account's profile (`account.updateProfile`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn update_profile(
    invoker: &mut impl Invoker,
    first_name: Option<String>,
    last_name: Option<String>,
    about: Option<String>,
) -> Result<Object> {
    invoker.invoke(Method::AccountUpdateProfile(Box::new(
        AccountUpdateProfile {
            flags: 0,
            first_name,
            last_name,
            about,
        },
    )))
}

/// Sets the account's username (`account.updateUsername`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn update_username(invoker: &mut impl Invoker, username: &str) -> Result<Object> {
    invoker.invoke(Method::AccountUpdateUsername(Box::new(
        AccountUpdateUsername {
            username: username.to_owned(),
        },
    )))
}

/// Creates a forum topic (`messages.createForumTopic`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn create_topic(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    title: &str,
    icon_emoji_id: Option<i64>,
) -> Result<Object> {
    invoker.invoke(Method::MessagesCreateForumTopic(Box::new(
        MessagesCreateForumTopic {
            flags: 0,
            title_missing: false,
            peer: Box::new(peer),
            title: title.to_owned(),
            icon_color: None,
            icon_emoji_id,
            random_id: random_id(),
            send_as: None,
        },
    )))
}

/// Edits a forum topic's title or closed state (`messages.editForumTopic`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn edit_topic(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    topic_id: i32,
    title: Option<String>,
    closed: Option<bool>,
) -> Result<Object> {
    invoker.invoke(Method::MessagesEditForumTopic(Box::new(
        MessagesEditForumTopic {
            flags: 0,
            peer: Box::new(peer),
            topic_id,
            title,
            icon_emoji_id: None,
            closed,
            hidden: None,
        },
    )))
}

/// Pins or unpins a forum topic (`messages.updatePinnedForumTopic`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn pin_topic(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    topic_id: i32,
    pinned: bool,
) -> Result<Object> {
    invoker.invoke(Method::MessagesUpdatePinnedForumTopic(Box::new(
        MessagesUpdatePinnedForumTopic {
            peer: Box::new(peer),
            topic_id,
            pinned,
        },
    )))
}

/// Posts a story (`stories.sendStory`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn send_story(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    media: InputMedia,
    caption: &str,
    period: Option<i32>,
    privacy_rules: Vec<InputPrivacyRule>,
) -> Result<Object> {
    invoker.invoke(Method::StoriesSendStory(Box::new(StoriesSendStory {
        flags: 0,
        pinned: false,
        noforwards: false,
        fwd_modified: false,
        peer: Box::new(peer),
        media: Box::new(media),
        media_areas: None,
        caption: Some(caption.to_owned()),
        entities: None,
        privacy_rules,
        random_id: random_id(),
        period,
        fwd_from_id: None,
        fwd_from_story: None,
        albums: None,
        music: None,
    })))
}

/// Lists a peer's stories (`stories.getPeerStories`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_peer_stories(invoker: &mut impl Invoker, peer: InputPeer) -> Result<Object> {
    invoker.invoke(Method::StoriesGetPeerStories(Box::new(
        StoriesGetPeerStories {
            peer: Box::new(peer),
        },
    )))
}

/// Lists a peer's archived stories (`stories.getStoriesArchive`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_stories_archive(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    limit: i32,
) -> Result<Object> {
    invoker.invoke(Method::StoriesGetStoriesArchive(Box::new(
        StoriesGetStoriesArchive {
            peer: Box::new(peer),
            offset_id: 0,
            limit,
        },
    )))
}

/// Marks stories read (`stories.readStories`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn read_stories(invoker: &mut impl Invoker, peer: InputPeer, max_id: i32) -> Result<Object> {
    invoker.invoke(Method::StoriesReadStories(Box::new(StoriesReadStories {
        peer: Box::new(peer),
        max_id,
    })))
}

/// Reacts to a story (`stories.sendReaction`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn react_story(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    story_id: i32,
    emoticon: &str,
) -> Result<Object> {
    invoker.invoke(Method::StoriesSendReaction(Box::new(StoriesSendReaction {
        flags: 0,
        add_to_recent: false,
        peer: Box::new(peer),
        story_id,
        reaction: Box::new(Reaction::ReactionEmoji {
            emoticon: emoticon.to_owned(),
        }),
    })))
}

/// Runs an inline query against a bot (`messages.getInlineBotResults`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn inline_query(
    invoker: &mut impl Invoker,
    bot: InputUser,
    peer: InputPeer,
    query: &str,
) -> Result<Object> {
    invoker.invoke(Method::MessagesGetInlineBotResults(Box::new(
        MessagesGetInlineBotResults {
            flags: 0,
            bot: Box::new(bot),
            peer: Box::new(peer),
            geo_point: None,
            query: query.to_owned(),
            offset: String::new(),
        },
    )))
}

/// Sends a chosen inline-bot result (`messages.sendInlineBotResult`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn send_inline_result(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    query_id: i64,
    id: &str,
) -> Result<Object> {
    invoker.invoke(Method::MessagesSendInlineBotResult(Box::new(
        MessagesSendInlineBotResult {
            flags: 0,
            silent: false,
            background: false,
            clear_draft: false,
            hide_via: false,
            peer: Box::new(peer),
            reply_to: None,
            random_id: random_id(),
            query_id,
            id: id.to_owned(),
            schedule_date: None,
            send_as: None,
            quick_reply_shortcut: None,
            allow_paid_stars: None,
        },
    )))
}

/// Requests a bot callback answer (`messages.getBotCallbackAnswer`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn request_callback_answer(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    msg_id: i32,
    data: Option<Vec<u8>>,
) -> Result<Object> {
    invoker.invoke(Method::MessagesGetBotCallbackAnswer(Box::new(
        MessagesGetBotCallbackAnswer {
            flags: 0,
            game: false,
            peer: Box::new(peer),
            msg_id,
            data,
            password: None,
        },
    )))
}

/// Lists connected business bots (`account.getConnectedBots`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_connected_bots(invoker: &mut impl Invoker) -> Result<Object> {
    invoker.invoke(Method::AccountGetConnectedBots(Box::new(
        AccountGetConnectedBots,
    )))
}

/// Lists the account's quick replies (`messages.getQuickReplies`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_quick_replies(invoker: &mut impl Invoker, hash: i64) -> Result<Object> {
    invoker.invoke(Method::MessagesGetQuickReplies(Box::new(
        MessagesGetQuickReplies { hash },
    )))
}

/// Lists the account's business chat links (`account.getBusinessChatLinks`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_business_chat_links(invoker: &mut impl Invoker) -> Result<Object> {
    invoker.invoke(Method::AccountGetBusinessChatLinks(Box::new(
        AccountGetBusinessChatLinks,
    )))
}

/// Resolves a business chat link (`account.resolveBusinessChatLink`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn resolve_business_chat_link(invoker: &mut impl Invoker, slug: &str) -> Result<Object> {
    invoker.invoke(Method::AccountResolveBusinessChatLink(Box::new(
        AccountResolveBusinessChatLink {
            slug: slug.to_owned(),
        },
    )))
}

/// Fetches updates since a cursor (`updates.getDifference`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_difference(invoker: &mut impl Invoker, pts: i32, qts: i32, date: i32) -> Result<Object> {
    invoker.invoke(Method::UpdatesGetDifference(Box::new(
        UpdatesGetDifference {
            flags: 0,
            pts,
            pts_limit: None,
            pts_total_limit: None,
            date,
            qts,
            qts_limit: None,
        },
    )))
}

/// Discards or ends a call (`phone.discardCall`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn discard_call(
    invoker: &mut impl Invoker,
    peer: InputPhoneCall,
    duration: i32,
    reason: PhoneCallDiscardReason,
    video: bool,
) -> Result<Object> {
    invoker.invoke(Method::PhoneDiscardCall(Box::new(PhoneDiscardCall {
        flags: 0,
        video,
        peer: Box::new(peer),
        duration,
        reason: Box::new(reason),
        connection_id: 0,
    })))
}

/// Leaves a group call (`phone.leaveGroupCall`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn leave_group_call(
    invoker: &mut impl Invoker,
    call: InputGroupCall,
    source: i32,
) -> Result<Object> {
    invoker.invoke(Method::PhoneLeaveGroupCall(Box::new(PhoneLeaveGroupCall {
        call: Box::new(call),
        source,
    })))
}

/// Joins a group call (`phone.joinGroupCall`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn join_group_call(
    invoker: &mut impl Invoker,
    call: InputGroupCall,
    join_as: InputPeer,
    params: &str,
    muted: bool,
) -> Result<Object> {
    invoker.invoke(Method::PhoneJoinGroupCall(Box::new(PhoneJoinGroupCall {
        flags: 0,
        muted,
        video_stopped: false,
        call: Box::new(call),
        join_as: Box::new(join_as),
        invite_hash: None,
        public_key: None,
        block: None,
        params: Box::new(DataJSON {
            data: params.to_owned(),
        }),
    })))
}

/// Lists the gift catalog (`payments.getStarGifts`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_star_gifts(invoker: &mut impl Invoker, hash: i32) -> Result<Object> {
    invoker.invoke(Method::PaymentsGetStarGifts(Box::new(
        PaymentsGetStarGifts { hash },
    )))
}

/// Lists the star-gift options (`payments.getStarsGiftOptions`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_stars_gift_options(invoker: &mut impl Invoker) -> Result<Object> {
    invoker.invoke(Method::PaymentsGetStarsGiftOptions(Box::new(
        PaymentsGetStarsGiftOptions {
            flags: 0,
            user_id: None,
        },
    )))
}

/// Lists a peer's saved gifts (`payments.getSavedStarGifts`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_saved_star_gifts(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    limit: i32,
) -> Result<Object> {
    invoker.invoke(Method::PaymentsGetSavedStarGifts(Box::new(
        PaymentsGetSavedStarGifts {
            flags: 0,
            exclude_unsaved: false,
            exclude_saved: false,
            exclude_unlimited: false,
            exclude_unique: false,
            sort_by_value: false,
            exclude_upgradable: false,
            exclude_unupgradable: false,
            peer_color_available: false,
            exclude_hosted: false,
            peer: Box::new(peer),
            collection_id: None,
            offset: String::new(),
            limit,
        },
    )))
}

/// Reads a unique (NFT) gift (`payments.getUniqueStarGift`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_unique_star_gift(invoker: &mut impl Invoker, slug: &str) -> Result<Object> {
    invoker.invoke(Method::PaymentsGetUniqueStarGift(Box::new(
        PaymentsGetUniqueStarGift {
            slug: slug.to_owned(),
        },
    )))
}

/// Lists a peer's gift collections (`payments.getStarGiftCollections`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_star_gift_collections(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    hash: i64,
) -> Result<Object> {
    invoker.invoke(Method::PaymentsGetStarGiftCollections(Box::new(
        PaymentsGetStarGiftCollections {
            peer: Box::new(peer),
            hash,
        },
    )))
}

/// Saves or unsaves a gift (`payments.saveStarGift`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn save_star_gift(
    invoker: &mut impl Invoker,
    stargift: InputSavedStarGift,
    unsave: bool,
) -> Result<Object> {
    invoker.invoke(Method::PaymentsSaveStarGift(Box::new(
        PaymentsSaveStarGift {
            flags: 0,
            unsave,
            stargift: Box::new(stargift),
        },
    )))
}

/// Converts a gift to stars (`payments.convertStarGift`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn convert_star_gift(
    invoker: &mut impl Invoker,
    stargift: InputSavedStarGift,
) -> Result<Object> {
    invoker.invoke(Method::PaymentsConvertStarGift(Box::new(
        PaymentsConvertStarGift {
            stargift: Box::new(stargift),
        },
    )))
}

/// Upgrades a gift to a unique (NFT) gift (`payments.upgradeStarGift`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn upgrade_star_gift(
    invoker: &mut impl Invoker,
    stargift: InputSavedStarGift,
    keep_original_details: bool,
) -> Result<Object> {
    invoker.invoke(Method::PaymentsUpgradeStarGift(Box::new(
        PaymentsUpgradeStarGift {
            flags: 0,
            keep_original_details,
            stargift: Box::new(stargift),
        },
    )))
}

/// Transfers a gift to a peer (`payments.transferStarGift`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn transfer_star_gift(
    invoker: &mut impl Invoker,
    stargift: InputSavedStarGift,
    to_id: InputPeer,
) -> Result<Object> {
    invoker.invoke(Method::PaymentsTransferStarGift(Box::new(
        PaymentsTransferStarGift {
            stargift: Box::new(stargift),
            to_id: Box::new(to_id),
        },
    )))
}

/// Displays or hides a unique gift on the profile (`payments.displayStarGift`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn display_star_gift(
    invoker: &mut impl Invoker,
    slug: &str,
    peer: Option<InputPeer>,
) -> Result<Object> {
    invoker.invoke(Method::PaymentsDisplayStarGift(Box::new(
        PaymentsDisplayStarGift {
            flags: 0,
            peer: peer.map(Box::new),
            slug: slug.to_owned(),
        },
    )))
}

/// Deletes a collected gift (`payments.deleteStarGift`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn delete_star_gift(
    invoker: &mut impl Invoker,
    stargift: InputSavedStarGift,
) -> Result<Object> {
    invoker.invoke(Method::PaymentsDeleteStarGift(Box::new(
        PaymentsDeleteStarGift {
            stargift: Box::new(stargift),
        },
    )))
}

/// Reads the internal Telegram wallet state (`wallet.getState`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn wallet_get_state(invoker: &mut impl Invoker) -> Result<Object> {
    invoker.invoke(Method::WalletGetState(Box::new(WalletGetState)))
}

/// Lists internal-wallet transactions (`wallet.getTransactions`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn wallet_get_transactions(
    invoker: &mut impl Invoker,
    inbound: bool,
    outbound: bool,
    offset: &str,
    limit: i32,
) -> Result<Object> {
    invoker.invoke(Method::WalletGetTransactions(Box::new(
        WalletGetTransactions {
            flags: 0,
            inbound,
            outbound,
            offset: offset.to_owned(),
            limit,
        },
    )))
}

/// Sends GRAM/TON from the internal wallet (`wallet.sendTransfer`).
///
/// `data` is the signed external-message body produced by the caller (the
/// wallet signs locally).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn wallet_send_transfer(
    invoker: &mut impl Invoker,
    user: InputUser,
    random_id: i64,
    data: Vec<u8>,
) -> Result<Object> {
    invoker.invoke(Method::WalletSendTransfer(Box::new(WalletSendTransfer {
        flags: 0,
        data_normal: data,
        data_gasless: None,
        user_id: Box::new(user),
        random_id,
    })))
}

/// Checks whether a gift can be sent (`payments.checkCanSendGift`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn check_can_send_gift(invoker: &mut impl Invoker, gift_id: i64) -> Result<Object> {
    invoker.invoke(Method::PaymentsCheckCanSendGift(Box::new(
        PaymentsCheckCanSendGift { gift_id },
    )))
}

/// Buys and sends a star gift (`payments.getPaymentForm` + `payments.sendStarsForm`).
///
/// # Errors
///
/// Returns the invoker's error, or when the payment form carries no `form_id`.
pub fn send_star_gift(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    gift_id: i64,
    message: Option<&str>,
    hide_name: bool,
    include_upgrade: bool,
) -> Result<Object> {
    let invoice = InputInvoice::InputInvoiceStarGift {
        flags: 0,
        hide_name,
        include_upgrade,
        peer: Box::new(peer),
        gift_id,
        message: message.map(text_with_entities),
    };
    send_stars_invoice(invoker, invoice)
}

/// Buys a resale unique (NFT) gift and sends it (`messages.getPaymentForm` +
/// `payments.sendStarsForm`).
///
/// # Errors
///
/// Returns the invoker's error, or when the payment form carries no `form_id`.
pub fn send_star_gift_resale(
    invoker: &mut impl Invoker,
    slug: &str,
    to: InputPeer,
    message: Option<&str>,
    ton: bool,
    show_name: bool,
) -> Result<Object> {
    let invoice = InputInvoice::InputInvoiceStarGiftResale {
        flags: 0,
        ton,
        show_name,
        slug: slug.to_owned(),
        to_id: Box::new(to),
        message: message.map(text_with_entities),
    };
    send_stars_invoice(invoker, invoice)
}

/// Fetches the payment form for `invoice`, then pays it with `sendStarsForm`.
fn send_stars_invoice(invoker: &mut impl Invoker, invoice: InputInvoice) -> Result<Object> {
    let form = invoker.invoke(Method::PaymentsGetPaymentForm(Box::new(
        PaymentsGetPaymentForm {
            flags: 0,
            invoice: Box::new(invoice.clone()),
            theme_params: None,
        },
    )))?;
    let form_id = payment_form_id(&form).ok_or_else(|| {
        rtd_client::Error::Unexpected("payments.getPaymentForm returned no form".to_owned())
    })?;
    invoker.invoke(Method::PaymentsSendStarsForm(Box::new(
        PaymentsSendStarsForm {
            form_id,
            invoice: Box::new(invoice),
        },
    )))
}

/// Extracts the `form_id` from a `payments.PaymentForm`.
fn payment_form_id(object: &Object) -> Option<i64> {
    match object {
        Object::PaymentsPaymentForm(form) => match form.as_ref() {
            PaymentsPaymentForm::PaymentForm { form_id, .. }
            | PaymentsPaymentForm::PaymentFormStarGift { form_id, .. }
            | PaymentsPaymentForm::PaymentFormStars { form_id, .. } => Some(*form_id),
        },
        _ => None,
    }
}

/// Wraps `text` as `TextWithEntities`.
fn text_with_entities(text: &str) -> Box<TextWithEntities> {
    Box::new(TextWithEntities {
        text: text.to_owned(),
        entities: Vec::new(),
    })
}

/// Requests a secret chat (`messages.requestEncryption`) with `g_a`.
///
/// # Errors
///
/// Returns the invoker's error.
pub fn request_encryption(
    invoker: &mut impl Invoker,
    user_id: InputUser,
    random_id: i32,
    g_a: Vec<u8>,
) -> Result<Object> {
    invoker.invoke(Method::MessagesRequestEncryption(Box::new(
        MessagesRequestEncryption {
            user_id: Box::new(user_id),
            random_id,
            g_a,
        },
    )))
}

/// Accepts a secret chat (`messages.acceptEncryption`) with `g_b`.
///
/// # Errors
///
/// Returns the invoker's error.
pub fn accept_encryption(
    invoker: &mut impl Invoker,
    peer: InputEncryptedChat,
    g_b: Vec<u8>,
    key_fingerprint: i64,
) -> Result<Object> {
    invoker.invoke(Method::MessagesAcceptEncryption(Box::new(
        MessagesAcceptEncryption {
            peer: Box::new(peer),
            g_b,
            key_fingerprint,
        },
    )))
}

/// Sends an encrypted text message (`messages.sendEncrypted`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn send_encrypted(
    invoker: &mut impl Invoker,
    peer: InputEncryptedChat,
    random_id: i64,
    data: Vec<u8>,
) -> Result<Object> {
    invoker.invoke(Method::MessagesSendEncrypted(Box::new(
        MessagesSendEncrypted {
            flags: 0,
            silent: false,
            peer: Box::new(peer),
            random_id,
            data,
        },
    )))
}

/// Sends an encrypted service message (`messages.sendEncryptedService`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn send_encrypted_service(
    invoker: &mut impl Invoker,
    peer: InputEncryptedChat,
    random_id: i64,
    data: Vec<u8>,
) -> Result<Object> {
    invoker.invoke(Method::MessagesSendEncryptedService(Box::new(
        MessagesSendEncryptedService {
            peer: Box::new(peer),
            random_id,
            data,
        },
    )))
}

/// Sends an encrypted file reference (`messages.sendEncryptedFile`).
///
/// `data` is the encrypted `DecryptedMessage` naming the file, and `file` the
/// uploaded encrypted blob (see `rtd_client::SecretFileKey` for encryption).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn send_encrypted_file(
    invoker: &mut impl Invoker,
    peer: InputEncryptedChat,
    random_id: i64,
    data: Vec<u8>,
    file: InputEncryptedFile,
) -> Result<Object> {
    invoker.invoke(Method::MessagesSendEncryptedFile(Box::new(
        MessagesSendEncryptedFile {
            flags: 0,
            silent: false,
            peer: Box::new(peer),
            random_id,
            data,
            file: Box::new(file),
        },
    )))
}

/// Votes in a poll (`messages.sendVote`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn send_vote(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    msg_id: i32,
    options: Vec<Vec<u8>>,
) -> Result<Object> {
    invoker.invoke(Method::MessagesSendVote(Box::new(MessagesSendVote {
        peer: Box::new(peer),
        msg_id,
        options,
    })))
}

/// Reads a poll's results (`messages.getPollResults`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_poll_results(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    msg_id: i32,
    poll_hash: i64,
) -> Result<Object> {
    invoker.invoke(Method::MessagesGetPollResults(Box::new(
        MessagesGetPollResults {
            peer: Box::new(peer),
            msg_id,
            poll_hash,
        },
    )))
}

/// Transcribes a voice message (`messages.transcribeAudio`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn transcribe_audio(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    msg_id: i32,
) -> Result<Object> {
    invoker.invoke(Method::MessagesTranscribeAudio(Box::new(
        MessagesTranscribeAudio {
            peer: Box::new(peer),
            msg_id,
        },
    )))
}

/// Lists unread reactions in a peer (`messages.getUnreadReactions`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_unread_reactions(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    limit: i32,
) -> Result<Object> {
    invoker.invoke(Method::MessagesGetUnreadReactions(Box::new(
        MessagesGetUnreadReactions {
            flags: 0,
            peer: Box::new(peer),
            top_msg_id: None,
            saved_peer_id: None,
            offset_id: 0,
            add_offset: 0,
            limit,
            max_id: 0,
            min_id: 0,
        },
    )))
}

/// Marks reactions read (`messages.readReactions`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn read_reactions(invoker: &mut impl Invoker, peer: InputPeer) -> Result<Object> {
    invoker.invoke(Method::MessagesReadReactions(Box::new(
        MessagesReadReactions {
            flags: 0,
            peer: Box::new(peer),
            top_msg_id: None,
            saved_peer_id: None,
        },
    )))
}

/// Lists a message's reactions (`messages.getMessageReactionsList`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_message_reactions_list(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    id: i32,
    limit: i32,
) -> Result<Object> {
    invoker.invoke(Method::MessagesGetMessageReactionsList(Box::new(
        MessagesGetMessageReactionsList {
            flags: 0,
            peer: Box::new(peer),
            id,
            reaction: None,
            offset: None,
            limit,
        },
    )))
}

/// Sends a paid (star) reaction (`messages.sendPaidReaction`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn send_paid_reaction(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    msg_id: i32,
    count: i32,
    random_id: i64,
) -> Result<Object> {
    invoker.invoke(Method::MessagesSendPaidReaction(Box::new(
        MessagesSendPaidReaction {
            flags: 0,
            peer: Box::new(peer),
            msg_id,
            count,
            random_id,
            private: None,
        },
    )))
}

/// Sets a game score (`messages.setGameScore`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn set_game_score(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    id: i32,
    user_id: InputUser,
    score: i32,
    edit_message: bool,
) -> Result<Object> {
    invoker.invoke(Method::MessagesSetGameScore(Box::new(
        MessagesSetGameScore {
            flags: 0,
            edit_message,
            force: false,
            peer: Box::new(peer),
            id,
            user_id: Box::new(user_id),
            score,
        },
    )))
}

/// Reads a game's high scores (`messages.getGameHighScores`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_game_high_scores(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    id: i32,
    user_id: InputUser,
) -> Result<Object> {
    invoker.invoke(Method::MessagesGetGameHighScores(Box::new(
        MessagesGetGameHighScores {
            peer: Box::new(peer),
            id,
            user_id: Box::new(user_id),
        },
    )))
}

/// Sets the bot's commands (`bots.setBotCommands`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn set_bot_commands(invoker: &mut impl Invoker, commands: Vec<BotCommand>) -> Result<Object> {
    invoker.invoke(Method::BotsSetBotCommands(Box::new(BotsSetBotCommands {
        scope: Box::new(default_command_scope()),
        lang_code: String::new(),
        commands,
    })))
}

/// Lists the bot's commands (`bots.getBotCommands`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_bot_commands(invoker: &mut impl Invoker) -> Result<Object> {
    invoker.invoke(Method::BotsGetBotCommands(Box::new(BotsGetBotCommands {
        scope: Box::new(default_command_scope()),
        lang_code: String::new(),
    })))
}

/// Resets the bot's commands (`bots.resetBotCommands`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn reset_bot_commands(invoker: &mut impl Invoker) -> Result<Object> {
    invoker.invoke(Method::BotsResetBotCommands(Box::new(
        BotsResetBotCommands {
            scope: Box::new(default_command_scope()),
            lang_code: String::new(),
        },
    )))
}

/// Sets a bot's menu button (`bots.setBotMenuButton`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn set_bot_menu_button(
    invoker: &mut impl Invoker,
    user_id: InputUser,
    button: BotMenuButton,
) -> Result<Object> {
    invoker.invoke(Method::BotsSetBotMenuButton(Box::new(
        BotsSetBotMenuButton {
            user_id: Box::new(user_id),
            button: Box::new(button),
        },
    )))
}

/// Reads a bot's menu button (`bots.getBotMenuButton`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_bot_menu_button(invoker: &mut impl Invoker, user_id: InputUser) -> Result<Object> {
    invoker.invoke(Method::BotsGetBotMenuButton(Box::new(
        BotsGetBotMenuButton {
            user_id: Box::new(user_id),
        },
    )))
}

/// Reads a peer's star balance (`payments.getStarsStatus`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_stars_status(invoker: &mut impl Invoker, peer: InputPeer) -> Result<Object> {
    invoker.invoke(Method::PaymentsGetStarsStatus(Box::new(
        PaymentsGetStarsStatus {
            flags: 0,
            ton: false,
            peer: Box::new(peer),
        },
    )))
}

/// Reads a peer's star transactions (`payments.getStarsTransactions`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_stars_transactions(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    limit: i32,
) -> Result<Object> {
    invoker.invoke(Method::PaymentsGetStarsTransactions(Box::new(
        PaymentsGetStarsTransactions {
            flags: 0,
            inbound: false,
            outbound: false,
            ascending: false,
            ton: false,
            subscription_id: None,
            peer: Box::new(peer),
            offset: String::new(),
            limit,
        },
    )))
}

/// Reads a peer's star revenue stats (`payments.getStarsRevenueStats`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_stars_revenue_stats(invoker: &mut impl Invoker, peer: InputPeer) -> Result<Object> {
    invoker.invoke(Method::PaymentsGetStarsRevenueStats(Box::new(
        PaymentsGetStarsRevenueStats {
            flags: 0,
            dark: false,
            ton: false,
            peer: Box::new(peer),
        },
    )))
}

/// Reads a star revenue withdrawal URL (`payments.getStarsRevenueWithdrawalUrl`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_stars_revenue_withdrawal_url(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    amount: Option<i64>,
    password: InputCheckPasswordSRP,
) -> Result<Object> {
    invoker.invoke(Method::PaymentsGetStarsRevenueWithdrawalUrl(Box::new(
        PaymentsGetStarsRevenueWithdrawalUrl {
            flags: 0,
            ton: false,
            peer: Box::new(peer),
            amount,
            password: Box::new(password),
        },
    )))
}

/// Reads a star revenue withdrawal URL (`payments.getStarsRevenueWithdrawalUrl`),
/// building the SRP proof from `password`.
///
/// # Errors
///
/// Returns the invoker's error, or a crypto error computing the SRP proof.
pub fn withdraw_stars_revenue(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    amount: Option<i64>,
    password: &str,
) -> Result<Object> {
    let state = fetch_password_state(invoker)?;
    let proof = password_proof(&state, password.as_bytes())?;
    get_stars_revenue_withdrawal_url(invoker, peer, amount, proof)
}

/// Increments a peer's story views (`stories.incrementStoryViews`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn increment_story_views(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    ids: Vec<i32>,
) -> Result<Object> {
    invoker.invoke(Method::StoriesIncrementStoryViews(Box::new(
        StoriesIncrementStoryViews {
            peer: Box::new(peer),
            id: ids,
        },
    )))
}

/// Reads a peer's story views (`stories.getStoriesViews`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_stories_views(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    ids: Vec<i32>,
) -> Result<Object> {
    invoker.invoke(Method::StoriesGetStoriesViews(Box::new(
        StoriesGetStoriesViews {
            peer: Box::new(peer),
            id: ids,
        },
    )))
}

/// Invokes an arbitrary canonical-layer method (`tl.invoke`).
///
/// This is the escape hatch for methods without a dedicated operation; the
/// caller supplies the decoded [`Method`].
///
/// # Errors
///
/// Returns the invoker's error.
pub fn invoke_any(invoker: &mut impl Invoker, method: Method) -> Result<Object> {
    invoker.invoke(method)
}

/// Reads a peer's notification settings (`account.getNotifySettings`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_notify_settings(invoker: &mut impl Invoker, peer: InputNotifyPeer) -> Result<Object> {
    invoker.invoke(Method::AccountGetNotifySettings(Box::new(
        AccountGetNotifySettings {
            peer: Box::new(peer),
        },
    )))
}

/// Updates a peer's notification settings (`account.updateNotifySettings`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn update_notify_settings(
    invoker: &mut impl Invoker,
    peer: InputNotifyPeer,
    settings: InputPeerNotifySettings,
) -> Result<Object> {
    invoker.invoke(Method::AccountUpdateNotifySettings(Box::new(
        AccountUpdateNotifySettings {
            peer: Box::new(peer),
            settings: Box::new(settings),
        },
    )))
}

/// Mutes (or unmutes) a peer (`account.updateNotifySettings`).
///
/// `mute_until` is a Unix timestamp: `0` unmutes, `i32::MAX` mutes indefinitely.
///
/// # Errors
///
/// Returns the invoker's error.
pub fn set_notify_mute(
    invoker: &mut impl Invoker,
    peer: InputNotifyPeer,
    mute_until: i32,
    silent: bool,
) -> Result<Object> {
    update_notify_settings(
        invoker,
        peer,
        InputPeerNotifySettings {
            flags: 0,
            show_previews: None,
            silent: Some(silent),
            mute_until: Some(mute_until),
            sound: None,
            stories_muted: None,
            stories_hide_sender: None,
            stories_sound: None,
        },
    )
}

/// Reads a user's full profile (`users.getFullUser`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_full_user(invoker: &mut impl Invoker, user: InputUser) -> Result<Object> {
    invoker.invoke(Method::UsersGetFullUser(Box::new(UsersGetFullUser {
        id: Box::new(user),
    })))
}

/// Reads a channel's broadcast statistics (`stats.getBroadcastStats`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_broadcast_stats(
    invoker: &mut impl Invoker,
    channel: InputChannel,
    dark: bool,
) -> Result<Object> {
    invoker.invoke(Method::StatsGetBroadcastStats(Box::new(
        StatsGetBroadcastStats {
            flags: 0,
            dark,
            channel: Box::new(channel),
        },
    )))
}

/// Reads a supergroup's statistics (`stats.getMegagroupStats`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_megagroup_stats(
    invoker: &mut impl Invoker,
    channel: InputChannel,
    dark: bool,
) -> Result<Object> {
    invoker.invoke(Method::StatsGetMegagroupStats(Box::new(
        StatsGetMegagroupStats {
            flags: 0,
            dark,
            channel: Box::new(channel),
        },
    )))
}

/// Options for creating or editing an invite link.
#[derive(Debug, Clone, Default)]
pub struct InviteOptions {
    /// Require an admin to approve each join.
    pub request_needed: bool,
    /// Revoke a previous permanent link (create) or this link (edit).
    pub revoke: bool,
    /// Expiry as a Unix timestamp.
    pub expire_date: Option<i32>,
    /// Maximum number of uses.
    pub usage_limit: Option<i32>,
    /// Human-readable label for the link.
    pub title: Option<String>,
}

/// Creates an invite link (`messages.exportChatInvite`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn export_invite(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    options: InviteOptions,
) -> Result<Object> {
    invoker.invoke(Method::MessagesExportChatInvite(Box::new(
        MessagesExportChatInvite {
            flags: 0,
            legacy_revoke_permanent: options.revoke,
            request_needed: options.request_needed,
            peer: Box::new(peer),
            expire_date: options.expire_date,
            usage_limit: options.usage_limit,
            title: options.title,
            subscription_pricing: None,
        },
    )))
}

/// Lists a peer's invite links (`messages.getExportedChatInvites`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn list_invites(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    revoked: bool,
    limit: i32,
) -> Result<Object> {
    invoker.invoke(Method::MessagesGetExportedChatInvites(Box::new(
        MessagesGetExportedChatInvites {
            flags: 0,
            revoked,
            peer: Box::new(peer),
            admin_id: Box::new(InputUser::InputUserSelf),
            offset_date: None,
            offset_link: None,
            limit,
        },
    )))
}

/// Reads one invite link (`messages.getExportedChatInvite`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_invite(invoker: &mut impl Invoker, peer: InputPeer, link: &str) -> Result<Object> {
    invoker.invoke(Method::MessagesGetExportedChatInvite(Box::new(
        MessagesGetExportedChatInvite {
            peer: Box::new(peer),
            link: link.to_owned(),
        },
    )))
}

/// Edits an invite link (`messages.editExportedChatInvite`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn edit_invite(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    link: &str,
    options: InviteOptions,
) -> Result<Object> {
    invoker.invoke(Method::MessagesEditExportedChatInvite(Box::new(
        MessagesEditExportedChatInvite {
            flags: 0,
            revoked: options.revoke,
            peer: Box::new(peer),
            link: link.to_owned(),
            expire_date: options.expire_date,
            usage_limit: options.usage_limit,
            request_needed: if options.request_needed {
                Some(true)
            } else {
                None
            },
            title: options.title,
        },
    )))
}

/// Revokes an invite link (`messages.deleteExportedChatInvite`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn delete_invite(invoker: &mut impl Invoker, peer: InputPeer, link: &str) -> Result<Object> {
    invoker.invoke(Method::MessagesDeleteExportedChatInvite(Box::new(
        MessagesDeleteExportedChatInvite {
            peer: Box::new(peer),
            link: link.to_owned(),
        },
    )))
}

/// Joins a chat by its invite hash (`messages.importChatInvite`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn import_invite(invoker: &mut impl Invoker, hash: &str) -> Result<Object> {
    invoker.invoke(Method::MessagesImportChatInvite(Box::new(
        MessagesImportChatInvite {
            hash: hash.to_owned(),
        },
    )))
}

/// Inspects an invite hash without joining (`messages.checkChatInvite`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn check_invite(invoker: &mut impl Invoker, hash: &str) -> Result<Object> {
    invoker.invoke(Method::MessagesCheckChatInvite(Box::new(
        MessagesCheckChatInvite {
            hash: hash.to_owned(),
        },
    )))
}

/// Lists users who joined via invites (`messages.getChatInviteImporters`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_invite_importers(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    link: Option<String>,
    requested: bool,
    limit: i32,
) -> Result<Object> {
    invoker.invoke(Method::MessagesGetChatInviteImporters(Box::new(
        MessagesGetChatInviteImporters {
            flags: 0,
            requested,
            subscription_expired: false,
            peer: Box::new(peer),
            link,
            q: None,
            offset_date: 0,
            offset_user: Box::new(InputUser::InputUserEmpty),
            limit,
        },
    )))
}

/// Approves or dismisses one join request (`messages.hideChatJoinRequest`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn hide_join_request(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    user_id: InputUser,
    approved: bool,
) -> Result<Object> {
    invoker.invoke(Method::MessagesHideChatJoinRequest(Box::new(
        MessagesHideChatJoinRequest {
            flags: 0,
            approved,
            peer: Box::new(peer),
            user_id: Box::new(user_id),
        },
    )))
}

/// Approves or dismisses all join requests (`messages.hideAllChatJoinRequests`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn hide_all_join_requests(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    link: Option<String>,
    approved: bool,
) -> Result<Object> {
    invoker.invoke(Method::MessagesHideAllChatJoinRequests(Box::new(
        MessagesHideAllChatJoinRequests {
            flags: 0,
            approved,
            peer: Box::new(peer),
            link,
        },
    )))
}

/// Reads a peer's scheduled messages (`messages.getScheduledHistory`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_scheduled_history(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    hash: i64,
) -> Result<Object> {
    invoker.invoke(Method::MessagesGetScheduledHistory(Box::new(
        MessagesGetScheduledHistory {
            peer: Box::new(peer),
            hash,
        },
    )))
}

/// Reads specific scheduled messages (`messages.getScheduledMessages`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_scheduled_messages(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    ids: Vec<i32>,
) -> Result<Object> {
    invoker.invoke(Method::MessagesGetScheduledMessages(Box::new(
        MessagesGetScheduledMessages {
            peer: Box::new(peer),
            id: ids,
        },
    )))
}

/// Sends scheduled messages immediately (`messages.sendScheduledMessages`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn send_scheduled_messages(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    ids: Vec<i32>,
) -> Result<Object> {
    invoker.invoke(Method::MessagesSendScheduledMessages(Box::new(
        MessagesSendScheduledMessages {
            peer: Box::new(peer),
            id: ids,
        },
    )))
}

/// Deletes scheduled messages (`messages.deleteScheduledMessages`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn delete_scheduled_messages(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    ids: Vec<i32>,
) -> Result<Object> {
    invoker.invoke(Method::MessagesDeleteScheduledMessages(Box::new(
        MessagesDeleteScheduledMessages {
            peer: Box::new(peer),
            id: ids,
        },
    )))
}

/// Reads a channel's boost status (`premium.getBoostsStatus`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_boosts_status(invoker: &mut impl Invoker, peer: InputPeer) -> Result<Object> {
    invoker.invoke(Method::PremiumGetBoostsStatus(Box::new(
        PremiumGetBoostsStatus {
            peer: Box::new(peer),
        },
    )))
}

/// Lists a channel's boosts (`premium.getBoostsList`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_boosts_list(invoker: &mut impl Invoker, peer: InputPeer, limit: i32) -> Result<Object> {
    invoker.invoke(Method::PremiumGetBoostsList(Box::new(
        PremiumGetBoostsList {
            flags: 0,
            gifts: false,
            peer: Box::new(peer),
            offset: String::new(),
            limit,
        },
    )))
}

/// Lists the account's own boosts (`premium.getMyBoosts`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_my_boosts(invoker: &mut impl Invoker) -> Result<Object> {
    invoker.invoke(Method::PremiumGetMyBoosts(Box::new(PremiumGetMyBoosts)))
}

/// Applies boosts to a channel (`premium.applyBoost`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn apply_boost(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    slots: Option<Vec<i32>>,
) -> Result<Object> {
    invoker.invoke(Method::PremiumApplyBoost(Box::new(PremiumApplyBoost {
        flags: 0,
        slots,
        peer: Box::new(peer),
    })))
}

/// Reads a user's boosts for a channel (`premium.getUserBoosts`).
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_user_boosts(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    user_id: InputUser,
) -> Result<Object> {
    invoker.invoke(Method::PremiumGetUserBoosts(Box::new(
        PremiumGetUserBoosts {
            peer: Box::new(peer),
            user_id: Box::new(user_id),
        },
    )))
}

/// Returns the default bot command scope.
fn default_command_scope() -> BotCommandScope {
    BotCommandScope::BotCommandScopeDefault
}

/// Returns a random non-zero message identifier.
fn random_id() -> i64 {
    let mut bytes = [0u8; 8];
    bytes.copy_from_slice(&rtd_crypto::random_bytes(8));
    let id = i64::from_le_bytes(bytes);
    if id == 0 { 1 } else { id }
}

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

    /// Invokes `method`, surfacing a bare-vector result that [`Invoker::invoke`]
    /// rejects (for example `users.getUsers`).
    ///
    /// The default wraps [`Invoker::invoke`]; live implementations override it
    /// to pass the raw result through.
    ///
    /// # Errors
    ///
    /// Returns a transport, crypto, decode or RPC error.
    fn invoke_result(&mut self, method: Method) -> Result<rtd_client::InvokeResult> {
        self.invoke(method).map(rtd_client::InvokeResult::Object)
    }

    /// Uploads `data` under `name`, returning the file reference to send.
    ///
    /// The default reports that file transfer is unsupported, so an invoker
    /// that only invokes methods still satisfies the trait.
    ///
    /// # Errors
    ///
    /// Returns an "unsupported" error by default, or the transport, crypto,
    /// decode or RPC error when implemented.
    fn upload_file(&mut self, name: &str, data: &[u8]) -> Result<InputFile> {
        let _ = (name, data);
        Err(rtd_client::Error::Unexpected(
            "file upload is not supported by this invoker".to_owned(),
        ))
    }

    /// Downloads `size` bytes of `location` from datacenter `dc`.
    ///
    /// The default reports that file transfer is unsupported, so an invoker
    /// that only invokes methods still satisfies the trait.
    ///
    /// # Errors
    ///
    /// Returns an "unsupported" error by default, or the transport, crypto,
    /// decode or RPC error when implemented.
    fn download(&mut self, location: InputFileLocation, size: usize, dc: i32) -> Result<Vec<u8>> {
        let _ = (location, size, dc);
        Err(rtd_client::Error::Unexpected(
            "file download is not supported by this invoker".to_owned(),
        ))
    }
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
            name: "messages.records",
            description: "Read a peer's history as curated JSON records",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.fromLink",
            description: "Fetch the message a private-post link points at",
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
        OpSpec {
            name: "messages.getMessages",
            description: "Fetch messages by id",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.sendMessage",
            description: "Send a text message",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.sendRichMessage",
            description: "Send a rich message from Markdown, HTML or blocks",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.sendMedia",
            description: "Send a dice emoji",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.editMessage",
            description: "Edit a message's text",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.editRichMessage",
            description: "Edit a message to rich Markdown, HTML or blocks",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.deleteMessages",
            description: "Delete messages",
            kind: OpKind::Destructive,
        },
        OpSpec {
            name: "messages.forwardMessages",
            description: "Forward messages",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.readHistory",
            description: "Mark a peer's history read",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.updatePinnedMessage",
            description: "Pin or unpin a message",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.setTyping",
            description: "Send a typing action",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.saveDraft",
            description: "Save a text draft",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.sendReaction",
            description: "React to a message",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.createChat",
            description: "Create a basic group",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "channels.createChannel",
            description: "Create a channel or supergroup",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "channels.joinChannel",
            description: "Join a channel or supergroup",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "channels.leaveChannel",
            description: "Leave a channel or supergroup",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "channels.deleteChannel",
            description: "Delete a channel or supergroup",
            kind: OpKind::Destructive,
        },
        OpSpec {
            name: "channels.editTitle",
            description: "Rename a channel or supergroup",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "channels.editAdmin",
            description: "Promote or demote an admin",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "channels.editBanned",
            description: "Ban or unban a participant",
            kind: OpKind::Destructive,
        },
        OpSpec {
            name: "channels.getParticipants",
            description: "List a channel's participants",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "channels.getAdminLog",
            description: "Read a channel's admin log",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "channels.toggleSlowMode",
            description: "Set a channel's slow mode",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "channels.toggleForum",
            description: "Enable or disable forum mode",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.deleteHistory",
            description: "Clear a peer's history",
            kind: OpKind::Destructive,
        },
        OpSpec {
            name: "messages.markDialogUnread",
            description: "Mark a dialog read or unread",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "folders.editPeerFolders",
            description: "Move a peer to a folder",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "contacts.getContacts",
            description: "List contacts",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "contacts.search",
            description: "Search contacts",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "contacts.addContact",
            description: "Add a contact",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "contacts.deleteContacts",
            description: "Delete contacts",
            kind: OpKind::Destructive,
        },
        OpSpec {
            name: "contacts.block",
            description: "Block a peer",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "contacts.unblock",
            description: "Unblock a peer",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.getCommonChats",
            description: "List common chats with a user",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "account.updateProfile",
            description: "Update the account profile",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "account.updateUsername",
            description: "Set the account username",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.createForumTopic",
            description: "Create a forum topic",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.editForumTopic",
            description: "Rename, close or reopen a forum topic",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.updatePinnedForumTopic",
            description: "Pin or unpin a forum topic",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "stories.sendStory",
            description: "Post a story",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "stories.getPeerStories",
            description: "List a peer's stories",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "stories.getStoriesArchive",
            description: "List a peer's archived stories",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "stories.readStories",
            description: "Mark stories read",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "stories.sendReaction",
            description: "React to a story",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.getInlineBotResults",
            description: "Query an inline bot",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.sendInlineBotResult",
            description: "Send an inline-bot result",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.getBotCallbackAnswer",
            description: "Press a bot callback button",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "account.getConnectedBots",
            description: "List connected business bots",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.getQuickReplies",
            description: "List quick replies",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "account.getBusinessChatLinks",
            description: "List business chat links",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "account.resolveBusinessChatLink",
            description: "Resolve a business chat link",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "updates.getDifference",
            description: "Fetch updates since a cursor",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "phone.discardCall",
            description: "End a call",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "phone.joinGroupCall",
            description: "Join a group call",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "phone.leaveGroupCall",
            description: "Leave a group call",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "payments.getStarGifts",
            description: "List the gift catalog",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "payments.getStarsGiftOptions",
            description: "List star-gift options",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "payments.getSavedStarGifts",
            description: "List a peer's saved gifts",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "payments.getUniqueStarGift",
            description: "Read a unique (NFT) gift",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "payments.getStarGiftCollections",
            description: "List a peer's gift collections",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "payments.saveStarGift",
            description: "Save or unsave a gift",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "payments.convertStarGift",
            description: "Convert a gift to stars",
            kind: OpKind::Destructive,
        },
        OpSpec {
            name: "payments.upgradeStarGift",
            description: "Upgrade a gift to unique",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "payments.transferStarGift",
            description: "Transfer a gift to a peer",
            kind: OpKind::Destructive,
        },
        OpSpec {
            name: "payments.displayStarGift",
            description: "Display a unique gift",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "payments.deleteStarGift",
            description: "Delete a collected gift",
            kind: OpKind::Destructive,
        },
        OpSpec {
            name: "wallet.getState",
            description: "Read the internal wallet state",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "wallet.getTransactions",
            description: "List internal-wallet transactions",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "wallet.sendTransfer",
            description: "Send GRAM/TON from the internal wallet",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "payments.checkCanSendGift",
            description: "Check whether a gift can be sent",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "payments.sendGift",
            description: "Buy and send a star gift",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "payments.sendGiftResale",
            description: "Buy and send a resale unique (NFT) gift",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.requestEncryption",
            description: "Request a secret chat",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.acceptEncryption",
            description: "Accept a secret chat",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.sendEncrypted",
            description: "Send a secret-chat message",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.sendEncryptedService",
            description: "Send a secret-chat service message",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.sendVote",
            description: "Vote in a poll",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.getPollResults",
            description: "Read poll results",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.transcribeAudio",
            description: "Transcribe a voice message",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.getUnreadReactions",
            description: "List unread reactions",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.readReactions",
            description: "Mark reactions read",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.getMessageReactionsList",
            description: "List a message's reactions",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.sendPaidReaction",
            description: "Send a paid reaction",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.setGameScore",
            description: "Set a game score",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.getGameHighScores",
            description: "Read game high scores",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "bots.setBotCommands",
            description: "Set the bot commands",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "bots.getBotCommands",
            description: "Read the bot commands",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "bots.resetBotCommands",
            description: "Reset the bot commands",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "bots.setBotMenuButton",
            description: "Set the bot menu button",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "bots.getBotMenuButton",
            description: "Read the bot menu button",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "payments.getStarsStatus",
            description: "Read a peer's star balance",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "payments.getStarsTransactions",
            description: "Read star transactions",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "payments.getStarsRevenueStats",
            description: "Read star revenue stats",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "payments.getStarsRevenueWithdrawalUrl",
            description: "Read a star revenue withdrawal URL",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "stories.incrementStoryViews",
            description: "Increment story views",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "stories.getStoriesViews",
            description: "Read story views",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "premium.getBoostsStatus",
            description: "Read a channel's boost status",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "premium.getBoostsList",
            description: "List a channel's boosts",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "premium.getMyBoosts",
            description: "List the account's boosts",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "premium.applyBoost",
            description: "Boost a channel",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "premium.getUserBoosts",
            description: "Read a user's boosts",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "account.getNotifySettings",
            description: "Read a peer's notification settings",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "account.updateNotifySettings",
            description: "Mute or unmute a peer",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "users.getFullUser",
            description: "Read a user's full profile",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "stats.getBroadcastStats",
            description: "Read a channel's broadcast statistics",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "stats.getMegagroupStats",
            description: "Read a supergroup's statistics",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.exportChatInvite",
            description: "Create an invite link",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.getExportedChatInvites",
            description: "List a peer's invite links",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.getExportedChatInvite",
            description: "Read one invite link",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.editExportedChatInvite",
            description: "Edit an invite link",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.deleteExportedChatInvite",
            description: "Revoke an invite link",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.importChatInvite",
            description: "Join a chat by invite hash",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.checkChatInvite",
            description: "Inspect an invite hash",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.getChatInviteImporters",
            description: "List users who joined via invites",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.hideChatJoinRequest",
            description: "Approve or dismiss a join request",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.hideAllChatJoinRequests",
            description: "Approve or dismiss all join requests",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.getScheduledHistory",
            description: "List a peer's scheduled messages",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.getScheduledMessages",
            description: "Read specific scheduled messages",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.sendScheduledMessages",
            description: "Send scheduled messages now",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.deleteScheduledMessages",
            description: "Delete scheduled messages",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.sendPoll",
            description: "Send a poll",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.sendGeo",
            description: "Send a geolocation",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.sendVenue",
            description: "Send a venue",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.sendContact",
            description: "Send a phone contact",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.sendUrl",
            description: "Send media Telegram fetches from a URL",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "media.sendFile",
            description: "Upload a local file and send it as a document",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "media.sendMarkdownFile",
            description: "Send a local Markdown file as rich text",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "media.download",
            description: "Download a message's media to a local path",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.sendEncryptedFile",
            description: "Send an encrypted file reference in a secret chat",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.requestWebView",
            description: "Open a bot web app",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.requestSimpleWebView",
            description: "Open a simple or bot-menu web app",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.prolongWebView",
            description: "Extend an open web app",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.sendGame",
            description: "Send a bot game",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.requestAppWebView",
            description: "Open a bot mini-app",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "account.updateBusinessIntro",
            description: "Set or clear the business intro",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "account.updateBusinessLocation",
            description: "Set the business location",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "account.updateBusinessWorkHours",
            description: "Set or clear the business work hours",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "account.updateBusinessGreetingMessage",
            description: "Set or clear the business greeting",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "account.updateBusinessAwayMessage",
            description: "Set or clear the business away message",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "messages.editChatAbout",
            description: "Update a group's description",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "account.getPassword",
            description: "Read the account's 2FA password state",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "account.getPasswordSettings",
            description: "Read the 2FA password settings",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "account.updatePasswordSettings",
            description: "Enable, change or remove the 2FA password",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "help.getAppConfig",
            description: "Read the server app configuration",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "help.getNearestDc",
            description: "Read the nearest datacenter",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "help.getCdnConfig",
            description: "Read the CDN configuration",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.getPinnedDialogs",
            description: "List a folder's pinned dialogs",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "channels.getFullChannel",
            description: "Read a channel's full info",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.getFullChat",
            description: "Read a basic group's full info",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.getMessageEditData",
            description: "Read a message's edit state",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "photos.getUserPhotos",
            description: "List a user's profile photos",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.getPeerDialogs",
            description: "Read several dialogs at once",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.getStickerSet",
            description: "Read a sticker set",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.getAllStickers",
            description: "List installed sticker sets",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "messages.searchStickerSets",
            description: "Search sticker sets",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "tl.invoke",
            description: "Invoke an arbitrary method given as {\"@type\",\"body\"} JSON",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "tl.call",
            description: "Invoke any method given as named JSON (method + params)",
            kind: OpKind::Write,
        },
        OpSpec {
            name: "tl.methods",
            description: "Search Telegram API methods by name (offline)",
            kind: OpKind::Read,
        },
        OpSpec {
            name: "tl.describe",
            description: "Describe a method or constructor's fields (offline)",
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

/// Dialog page size used when resolving a private channel.
const DIALOG_PAGE: i32 = 100;

/// Maximum dialog pages scanned when resolving a private channel.
const MAX_DIALOG_PAGES: usize = 20;

/// Resolves a private channel id to an `InputPeerChannel` by scanning the
/// account's dialogs (`messages.getDialogs`).
///
/// # Errors
///
/// Returns the invoker's error, or an error when no dialog carries the channel.
pub fn resolve_private_channel(invoker: &mut impl Invoker, channel_id: i64) -> Result<InputPeer> {
    let mut offset_peer = InputPeer::InputPeerEmpty;
    let mut offset_id = 0;
    let mut offset_date = 0;
    for _ in 0..MAX_DIALOG_PAGES {
        let object = invoker.invoke(Method::MessagesGetDialogs(Box::new(MessagesGetDialogs {
            flags: 0,
            exclude_pinned: false,
            folder_id: None,
            offset_date,
            offset_id,
            offset_peer: Box::new(offset_peer.clone()),
            limit: DIALOG_PAGE,
            hash: 0,
        })))?;
        let (dialogs, chats, users) = dialogs_page(&object);
        if let Some(peer) = channel_input_peer(chats, channel_id) {
            return Ok(peer);
        }
        let next = dialogs.last().and_then(|dialog| match dialog {
            Dialog::Dialog {
                peer, top_message, ..
            } => input_peer(peer, users, chats)
                .ok()
                .map(|input| (*top_message, input)),
            _ => None,
        });
        match next {
            Some((top_message, input)) if dialogs.len() >= DIALOG_PAGE as usize => {
                offset_id = top_message;
                offset_date = 0;
                offset_peer = input;
            }
            _ => break,
        }
    }
    Err(rtd_client::Error::Unexpected(format!(
        "no dialog found for private channel {channel_id}"
    )))
}

/// Extracts the dialogs, chats and users from a `messages.getDialogs` result.
fn dialogs_page(object: &Object) -> (&[Dialog], &[Chat], &[User]) {
    let Object::MessagesDialogs(page) = object else {
        return (&[], &[], &[]);
    };
    match page.as_ref() {
        MessagesDialogs::Dialogs {
            dialogs,
            chats,
            users,
            ..
        }
        | MessagesDialogs::DialogsSlice {
            dialogs,
            chats,
            users,
            ..
        } => (dialogs, chats, users),
        MessagesDialogs::DialogsNotModified { .. } => (&[], &[], &[]),
    }
}

/// Finds an `InputPeerChannel` for `channel_id` in a dialog page's chats.
fn channel_input_peer(chats: &[Chat], channel_id: i64) -> Option<InputPeer> {
    chats.iter().find_map(|chat| match chat {
        Chat::Channel {
            id,
            access_hash: Some(access_hash),
            ..
        } if *id == channel_id => Some(InputPeer::InputPeerChannel {
            channel_id,
            access_hash: *access_hash,
        }),
        _ => None,
    })
}

/// Fetches a channel post by id (`channels.getMessages`), resolving the channel's
/// access hash from the account's dialogs.
///
/// # Errors
///
/// Returns the invoker's error, or an error when the channel cannot be resolved.
pub fn messages_from_link(
    invoker: &mut impl Invoker,
    channel_id: i64,
    post_id: i32,
) -> Result<Object> {
    let peer = resolve_private_channel(invoker, channel_id)?;
    let InputPeer::InputPeerChannel {
        channel_id,
        access_hash,
    } = peer
    else {
        return Err(rtd_client::Error::Unexpected(format!(
            "resolved peer for channel {channel_id} is not a channel"
        )));
    };
    let channel = InputChannel::InputChannel {
        channel_id,
        access_hash,
    };
    invoker.invoke(Method::ChannelsGetMessages(Box::new(ChannelsGetMessages {
        channel: Box::new(channel),
        id: vec![InputMessage::InputMessageID { id: post_id }],
    })))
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
    get_history_page(invoker, peer, 0, limit)
}

/// Reads one page of a peer's history from `offset_id` (`messages.getHistory`).
///
/// `offset_id` is the exclusive upper bound (oldest-first paging walks message
/// ids downward); `0` starts from the most recent message.
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_history_page(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    offset_id: i32,
    limit: i32,
) -> Result<Object> {
    invoker.invoke(Method::MessagesGetHistory(Box::new(MessagesGetHistory {
        peer: Box::new(peer),
        offset_id,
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
    get_replies_page(invoker, peer, topic_id, 0, limit)
}

/// Reads one page of a forum topic's replies (`messages.getReplies`).
///
/// `offset_id` pages downward like [`get_history_page`].
///
/// # Errors
///
/// Returns the invoker's error.
pub fn get_replies_page(
    invoker: &mut impl Invoker,
    peer: InputPeer,
    topic_id: i32,
    offset_id: i32,
    limit: i32,
) -> Result<Object> {
    invoker.invoke(Method::MessagesGetReplies(Box::new(MessagesGetReplies {
        peer: Box::new(peer),
        msg_id: topic_id,
        offset_id,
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
    fn full_user_builds_users_get_full_user() {
        use rtd_tg::{InputUser, Method};

        let mut fake = Fake { seen: None };
        let _ = super::get_full_user(&mut fake, InputUser::InputUserSelf).expect("invoke");
        assert!(matches!(fake.seen, Some(Method::UsersGetFullUser(_))));
    }

    #[test]
    fn mute_builds_update_notify_settings() {
        use rtd_tg::{InputNotifyPeer, Method};

        let mut fake = Fake { seen: None };
        let _ =
            super::set_notify_mute(&mut fake, InputNotifyPeer::InputNotifyUsers, i32::MAX, true)
                .expect("invoke");
        match fake.seen {
            Some(Method::AccountUpdateNotifySettings(request)) => {
                assert_eq!(request.settings.mute_until, Some(i32::MAX));
                assert_eq!(request.settings.silent, Some(true));
            }
            _ => panic!("expected account.updateNotifySettings"),
        }
    }

    #[test]
    fn stats_builds_broadcast_stats() {
        use rtd_tg::{InputChannel, Method};

        let mut fake = Fake { seen: None };
        let channel = InputChannel::InputChannel {
            channel_id: 1,
            access_hash: 2,
        };
        let _ = super::get_broadcast_stats(&mut fake, channel, true).expect("invoke");
        match fake.seen {
            Some(Method::StatsGetBroadcastStats(request)) => assert!(request.dark),
            _ => panic!("expected stats.getBroadcastStats"),
        }
    }

    #[test]
    fn export_invite_builds_the_method() {
        use rtd_tg::{InputPeer, Method};

        let mut fake = Fake { seen: None };
        let options = super::InviteOptions {
            request_needed: true,
            ..super::InviteOptions::default()
        };
        let _ = super::export_invite(&mut fake, InputPeer::InputPeerSelf, options).expect("invoke");
        match fake.seen {
            Some(Method::MessagesExportChatInvite(request)) => assert!(request.request_needed),
            _ => panic!("expected messages.exportChatInvite"),
        }
    }

    #[test]
    fn import_invite_carries_the_hash() {
        use rtd_tg::Method;

        let mut fake = Fake { seen: None };
        let _ = super::import_invite(&mut fake, "abc123").expect("invoke");
        match fake.seen {
            Some(Method::MessagesImportChatInvite(request)) => assert_eq!(request.hash, "abc123"),
            _ => panic!("expected messages.importChatInvite"),
        }
    }

    #[test]
    fn delete_scheduled_messages_carries_ids() {
        use rtd_tg::{InputPeer, Method};

        let mut fake = Fake { seen: None };
        let _ = super::delete_scheduled_messages(&mut fake, InputPeer::InputPeerSelf, vec![3, 4])
            .expect("invoke");
        match fake.seen {
            Some(Method::MessagesDeleteScheduledMessages(request)) => {
                assert_eq!(request.id, vec![3, 4]);
            }
            _ => panic!("expected messages.deleteScheduledMessages"),
        }
    }

    #[test]
    fn send_poll_builds_a_send_media() {
        use rtd_tg::{InputPeer, Method};

        let mut fake = Fake { seen: None };
        let _ = super::send_poll(
            &mut fake,
            InputPeer::InputPeerSelf,
            "best?",
            vec!["a", "b"],
            false,
            false,
            true,
        )
        .expect("invoke");
        assert!(matches!(fake.seen, Some(Method::MessagesSendMedia(_))));
    }

    #[test]
    fn send_contact_builds_a_send_media() {
        use rtd_tg::{InputPeer, Method};

        let mut fake = Fake { seen: None };
        let _ = super::send_contact(&mut fake, InputPeer::InputPeerSelf, "+1", "Ada", "")
            .expect("invoke");
        assert!(matches!(fake.seen, Some(Method::MessagesSendMedia(_))));
    }

    #[test]
    fn send_url_builds_a_send_media() {
        use rtd_tg::{InputPeer, Method};

        let mut fake = Fake { seen: None };
        let _ = super::send_url(
            &mut fake,
            InputPeer::InputPeerSelf,
            "https://example.com/a.jpg",
            false,
            "",
        )
        .expect("invoke");
        assert!(matches!(fake.seen, Some(Method::MessagesSendMedia(_))));
    }

    #[test]
    fn send_rich_builds_a_rich_send_message() {
        use rtd_client::rich::RichMessage;
        use rtd_tg::{InputPeer, Method};

        let mut fake = Fake { seen: None };
        let _ = super::send_rich(
            &mut fake,
            InputPeer::InputPeerSelf,
            RichMessage::markdown("hi $x^2$"),
            super::SendOptions::default(),
        )
        .expect("invoke");
        match fake.seen {
            Some(Method::MessagesSendMessage(request)) => {
                assert!(request.rich_message.is_some());
                assert_eq!(request.message, "");
            }
            _ => panic!("expected messages.sendMessage"),
        }
    }

    #[test]
    fn edit_rich_builds_a_rich_edit_message() {
        use rtd_client::rich::RichMessage;
        use rtd_tg::{InputPeer, Method};

        let mut fake = Fake { seen: None };
        let _ = super::edit_rich(
            &mut fake,
            InputPeer::InputPeerSelf,
            7,
            RichMessage::markdown("x"),
        )
        .expect("invoke");
        match fake.seen {
            Some(Method::MessagesEditMessage(request)) => {
                assert!(request.rich_message.is_some());
                assert_eq!(request.message, None);
                assert_eq!(request.id, 7);
            }
            _ => panic!("expected messages.editMessage"),
        }
    }

    #[test]
    fn split_markdown_keeps_a_small_document_whole() {
        let chunks = super::split_markdown("# Title\n\nBody with $x^2$.", 1000);
        assert_eq!(chunks, vec!["# Title\n\nBody with $x^2$."]);
    }

    #[test]
    fn split_markdown_breaks_on_block_boundaries() {
        let chunks = super::split_markdown("# A\n\nbody a\n\n# B\n\nbody b", 14);
        assert_eq!(chunks.len(), 2);
        assert!(chunks.iter().all(|chunk| chunk.chars().count() <= 14));
        assert!(chunks[0].contains("# A"));
        assert!(chunks[1].contains("# B"));
    }

    #[test]
    fn split_markdown_splits_a_long_table_with_repeated_header() {
        let mut doc = String::from("| A | B |\n|---|---|\n");
        for i in 0..20 {
            doc.push_str(&format!("| row {i} aaaaaaaa | bbbbbbbb |\n"));
        }
        let chunks = super::split_markdown(doc.trim_end(), 120);
        assert!(chunks.len() > 1);
        for chunk in &chunks {
            assert!(chunk.starts_with("| A | B |"));
            assert!(chunk.contains("|---|---|"));
            assert!(chunk.lines().all(|line| line.starts_with('|')));
        }
    }

    #[test]
    fn send_markdown_file_sends_one_part_per_chunk() {
        let path = std::env::temp_dir().join("rtd-agent-send-md-test.md");
        std::fs::write(&path, "# A\n\nbody a\n\n# B\n\nbody b").expect("write");
        let mut fake = UploadFake { seen: None };
        let sent = super::send_markdown_file(
            &mut fake,
            InputPeer::InputPeerSelf,
            path.to_str().expect("path"),
            super::SendOptions::default(),
            true,
            10,
        )
        .expect("send");
        assert!(sent.parts >= 2);
        assert_eq!(sent.message_ids.len(), sent.parts);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn send_markdown_file_rejects_a_missing_path() {
        let mut fake = UploadFake { seen: None };
        let result = super::send_markdown_file(
            &mut fake,
            InputPeer::InputPeerSelf,
            "rtd-agent-does-not-exist.md",
            super::SendOptions::default(),
            true,
            100,
        );
        assert!(result.is_err());
    }

    /// A fake invoker that uploads a canned file and records the last method.
    struct UploadFake {
        seen: Option<Method>,
    }

    impl Invoker for UploadFake {
        fn invoke(&mut self, method: Method) -> Result<Object> {
            self.seen = Some(method);
            Ok(Object::Bool(Box::new(Bool::BoolTrue)))
        }

        fn upload_file(&mut self, _name: &str, _data: &[u8]) -> Result<rtd_tg::InputFile> {
            Ok(rtd_tg::InputFile::InputFile {
                id: 1,
                parts: 1,
                name: "file".to_owned(),
                md5_checksum: String::new(),
            })
        }
    }

    #[test]
    fn send_file_builds_a_send_media() {
        let path = std::env::temp_dir().join("rtd-agent-send-file-test.txt");
        std::fs::write(&path, b"hello").expect("write");
        let mut fake = UploadFake { seen: None };
        let _ = super::send_file(
            &mut fake,
            InputPeer::InputPeerSelf,
            path.to_str().expect("path"),
            "caption",
            false,
        )
        .expect("invoke");
        assert!(matches!(fake.seen, Some(Method::MessagesSendMedia(_))));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn send_file_rejects_a_missing_path() {
        let mut fake = UploadFake { seen: None };
        let missing =
            std::env::temp_dir().join(format!("rtd-agent-missing-{}.bin", std::process::id()));
        let result = super::send_file(
            &mut fake,
            InputPeer::InputPeerSelf,
            missing.to_str().expect("path"),
            "",
            false,
        );
        assert!(result.is_err());
    }

    /// A fake invoker returning a message without downloadable media.
    struct EmptyMessageFake;

    impl Invoker for EmptyMessageFake {
        fn invoke(&mut self, _method: Method) -> Result<Object> {
            Ok(Object::MessagesMessages(Box::new(
                rtd_tg::MessagesMessages::Messages {
                    messages: vec![rtd_tg::Message::MessageEmpty {
                        flags: 0,
                        id: 1,
                        peer_id: None,
                    }],
                    topics: Vec::new(),
                    chats: Vec::new(),
                    users: Vec::new(),
                },
            )))
        }
    }

    #[test]
    fn download_media_rejects_a_message_without_media() {
        let mut fake = EmptyMessageFake;
        let result = super::download_media(&mut fake, 1, "unused");
        assert!(result.is_err());
    }

    #[test]
    fn open_web_view_builds_the_method() {
        use rtd_tg::{InputPeer, InputUser, Method};

        let mut fake = Fake { seen: None };
        let _ = super::open_web_view(
            &mut fake,
            InputPeer::InputPeerSelf,
            InputUser::InputUserSelf,
            None,
            None,
        )
        .expect("invoke");
        assert!(matches!(fake.seen, Some(Method::MessagesRequestWebView(_))));
    }

    #[test]
    fn update_business_intro_builds_the_method() {
        use rtd_tg::Method;

        let mut fake = Fake { seen: None };
        let _ = super::update_business_intro(&mut fake, Some("t"), Some("d")).expect("invoke");
        assert!(matches!(
            fake.seen,
            Some(Method::AccountUpdateBusinessIntro(_))
        ));
    }

    #[test]
    fn update_business_location_builds_the_method() {
        use rtd_tg::Method;

        let mut fake = Fake { seen: None };
        let _ = super::update_business_location(&mut fake, 1.0, 2.0, None).expect("invoke");
        assert!(matches!(
            fake.seen,
            Some(Method::AccountUpdateBusinessLocation(_))
        ));
    }

    #[test]
    fn send_game_builds_a_send_media() {
        use rtd_tg::{InputPeer, InputUser, Method};

        let mut fake = Fake { seen: None };
        let _ = super::send_game(
            &mut fake,
            InputPeer::InputPeerSelf,
            InputUser::InputUserSelf,
            "game",
        )
        .expect("invoke");
        assert!(matches!(fake.seen, Some(Method::MessagesSendMedia(_))));
    }

    #[test]
    fn open_app_web_view_builds_the_method() {
        use rtd_tg::{InputPeer, InputUser, Method};

        let mut fake = Fake { seen: None };
        let _ = super::open_app_web_view(
            &mut fake,
            InputPeer::InputPeerSelf,
            InputUser::InputUserSelf,
            "app",
            None,
        )
        .expect("invoke");
        assert!(matches!(
            fake.seen,
            Some(Method::MessagesRequestAppWebView(_))
        ));
    }

    #[test]
    fn edit_chat_about_builds_the_method() {
        use rtd_tg::{InputPeer, Method};

        let mut fake = Fake { seen: None };
        let _ = super::edit_chat_about(&mut fake, InputPeer::InputPeerSelf, "hi").expect("invoke");
        match fake.seen {
            Some(Method::MessagesEditChatAbout(request)) => assert_eq!(request.about, "hi"),
            _ => panic!("expected messages.editChatAbout"),
        }
    }

    #[test]
    fn get_password_builds_the_method() {
        use rtd_tg::Method;

        let mut fake = Fake { seen: None };
        let _ = super::get_password(&mut fake).expect("invoke");
        assert!(matches!(fake.seen, Some(Method::AccountGetPassword(_))));
    }

    /// An invoker that answers every call with a dialogs page carrying one channel.
    struct DialogsFake;

    impl Invoker for DialogsFake {
        fn invoke(&mut self, _method: Method) -> Result<Object> {
            Ok(crate::testkit::dialogs_with_channel(2_941_121_338, 7))
        }
    }

    #[test]
    fn resolve_private_channel_finds_the_channel_in_dialogs() {
        let mut fake = DialogsFake;
        let peer = super::resolve_private_channel(&mut fake, 2_941_121_338).expect("resolve");
        assert_eq!(
            peer,
            InputPeer::InputPeerChannel {
                channel_id: 2_941_121_338,
                access_hash: 7,
            }
        );
    }

    #[test]
    fn resolve_private_channel_errors_when_absent() {
        let mut fake = DialogsFake;
        assert!(super::resolve_private_channel(&mut fake, 123).is_err());
    }

    /// An invoker that answers dialogs, then records the follow-up call.
    struct LinkFake {
        seen: Option<Method>,
    }

    impl Invoker for LinkFake {
        fn invoke(&mut self, method: Method) -> Result<Object> {
            if matches!(method, Method::MessagesGetDialogs(_)) {
                return Ok(crate::testkit::dialogs_with_channel(2_941_121_338, 7));
            }
            self.seen = Some(method);
            Ok(Object::Bool(Box::new(Bool::BoolTrue)))
        }
    }

    #[test]
    fn messages_from_link_fetches_the_post_by_id() {
        use rtd_tg::InputMessage;

        let mut fake = LinkFake { seen: None };
        let _ = super::messages_from_link(&mut fake, 2_941_121_338, 179_705).expect("fetch");
        match fake.seen {
            Some(Method::ChannelsGetMessages(request)) => {
                match request.channel.as_ref() {
                    rtd_tg::InputChannel::InputChannel {
                        channel_id,
                        access_hash,
                    } => {
                        assert_eq!(*channel_id, 2_941_121_338);
                        assert_eq!(*access_hash, 7);
                    }
                    other => panic!("expected inputChannel, got {other:?}"),
                }
                assert_eq!(
                    request.id,
                    vec![InputMessage::InputMessageID { id: 179_705 }]
                );
            }
            other => panic!("expected channels.getMessages, got {other:?}"),
        }
    }

    /// An invoker that answers `account.getPassword` with an empty state.
    struct PasswordFake {
        seen: Option<Method>,
    }

    impl Invoker for PasswordFake {
        fn invoke(&mut self, method: Method) -> Result<Object> {
            use rtd_tg::{AccountPassword, Bool, PasswordKdfAlgo, SecurePasswordKdfAlgo};
            if matches!(method, Method::AccountGetPassword(_)) {
                return Ok(Object::AccountPassword(Box::new(AccountPassword {
                    flags: 0,
                    has_recovery: false,
                    has_secure_values: false,
                    has_password: false,
                    current_algo: None,
                    srp_b: None,
                    srp_id: None,
                    hint: None,
                    email_unconfirmed_pattern: None,
                    new_algo: Box::new(PasswordKdfAlgo::PasswordKdfAlgoUnknown),
                    new_secure_algo: Box::new(SecurePasswordKdfAlgo::SecurePasswordKdfAlgoUnknown),
                    secure_random: Vec::new(),
                    pending_reset_date: None,
                    login_email_pattern: None,
                })));
            }
            self.seen = Some(method);
            Ok(Object::Bool(Box::new(Bool::BoolTrue)))
        }
    }

    #[test]
    fn remove_password_builds_update_settings_with_empty_proof() {
        use rtd_tg::{InputCheckPasswordSRP, Method};

        let mut fake = PasswordFake { seen: None };
        let _ = super::remove_password(&mut fake, "").expect("invoke");
        match fake.seen {
            Some(Method::AccountUpdatePasswordSettings(request)) => {
                assert!(request.new_settings.new_algo.is_none());
                assert!(matches!(
                    *request.password,
                    InputCheckPasswordSRP::InputCheckPasswordEmpty
                ));
            }
            _ => panic!("expected account.updatePasswordSettings"),
        }
    }

    #[test]
    fn get_password_settings_builds_the_method() {
        use rtd_tg::Method;

        let mut fake = PasswordFake { seen: None };
        let _ = super::get_password_settings(&mut fake, "").expect("invoke");
        assert!(matches!(
            fake.seen,
            Some(Method::AccountGetPasswordSettings(_))
        ));
    }

    #[test]
    fn upload_profile_photo_builds_the_method() {
        use rtd_tg::{InputFile, Method};

        let mut fake = Fake { seen: None };
        let file = InputFile::InputFile {
            id: 1,
            parts: 1,
            name: "a.jpg".to_owned(),
            md5_checksum: "x".to_owned(),
        };
        let _ = super::upload_profile_photo(&mut fake, file).expect("invoke");
        assert!(matches!(
            fake.seen,
            Some(Method::PhotosUploadProfilePhoto(_))
        ));
    }

    #[test]
    fn edit_channel_photo_builds_the_method() {
        use rtd_tg::{InputChannel, InputFile, Method};

        let mut fake = Fake { seen: None };
        let file = InputFile::InputFile {
            id: 1,
            parts: 1,
            name: "a.jpg".to_owned(),
            md5_checksum: "x".to_owned(),
        };
        let channel = InputChannel::InputChannel {
            channel_id: 1,
            access_hash: 2,
        };
        let _ = super::edit_channel_photo(&mut fake, channel, file).expect("invoke");
        assert!(matches!(fake.seen, Some(Method::ChannelsEditPhoto(_))));
    }

    #[test]
    fn get_full_channel_builds_the_method() {
        use rtd_tg::{InputChannel, Method};

        let mut fake = Fake { seen: None };
        let channel = InputChannel::InputChannel {
            channel_id: 1,
            access_hash: 2,
        };
        let _ = super::get_full_channel(&mut fake, channel).expect("invoke");
        assert!(matches!(fake.seen, Some(Method::ChannelsGetFullChannel(_))));
    }

    #[test]
    fn get_peer_dialogs_wraps_peers() {
        use rtd_tg::{InputPeer, Method};

        let mut fake = Fake { seen: None };
        let _ = super::get_peer_dialogs(&mut fake, vec![InputPeer::InputPeerSelf]).expect("invoke");
        match fake.seen {
            Some(Method::MessagesGetPeerDialogs(request)) => assert_eq!(request.peers.len(), 1),
            _ => panic!("expected messages.getPeerDialogs"),
        }
    }

    #[test]
    fn get_sticker_set_carries_the_hash() {
        use rtd_tg::{InputStickerSet, Method};

        let mut fake = Fake { seen: None };
        let set = InputStickerSet::InputStickerSetShortName {
            short_name: "tg".to_owned(),
        };
        let _ = super::get_sticker_set(&mut fake, set, 7).expect("invoke");
        match fake.seen {
            Some(Method::MessagesGetStickerSet(request)) => assert_eq!(request.hash, 7),
            _ => panic!("expected messages.getStickerSet"),
        }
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
    fn send_text_builds_a_send_message() {
        let mut fake = Fake { seen: None };
        let _ = super::send_text(
            &mut fake,
            InputPeer::InputPeerSelf,
            "hi",
            super::SendOptions::default(),
        )
        .expect("invoke");
        assert!(matches!(fake.seen, Some(Method::MessagesSendMessage(_))));
    }

    #[test]
    fn delete_messages_sets_revoke() {
        let mut fake = Fake { seen: None };
        let _ = super::delete_messages(&mut fake, vec![1, 2], true).expect("invoke");
        match fake.seen {
            Some(Method::MessagesDeleteMessages(request)) => {
                assert!(request.revoke);
                assert_eq!(request.id.len(), 2);
            }
            _ => panic!("expected messages.deleteMessages"),
        }
    }

    #[test]
    fn reaction_carries_the_emoji() {
        let mut fake = Fake { seen: None };
        let _ = super::send_reaction(&mut fake, InputPeer::InputPeerSelf, 5, "\u{1F44D}")
            .expect("invoke");
        match fake.seen {
            Some(Method::MessagesSendReaction(request)) => {
                match request
                    .reaction
                    .as_ref()
                    .and_then(|reactions| reactions.first())
                {
                    Some(rtd_tg::Reaction::ReactionEmoji { emoticon }) => {
                        assert_eq!(emoticon, "\u{1F44D}");
                    }
                    _ => panic!("expected an emoji reaction"),
                }
            }
            _ => panic!("expected messages.sendReaction"),
        }
    }

    #[test]
    fn create_group_builds_a_create_chat() {
        let mut fake = Fake { seen: None };
        let _ = super::create_group(&mut fake, "g", Vec::new()).expect("invoke");
        assert!(matches!(fake.seen, Some(Method::MessagesCreateChat(_))));
    }

    #[test]
    fn ban_sets_view_messages() {
        let mut fake = Fake { seen: None };
        let channel = rtd_tg::InputChannel::InputChannel {
            channel_id: 1,
            access_hash: 2,
        };
        let _ = super::edit_banned(&mut fake, channel, InputPeer::InputPeerSelf, true, 0)
            .expect("invoke");
        match fake.seen {
            Some(Method::ChannelsEditBanned(request)) => {
                assert!(request.banned_rights.view_messages);
            }
            _ => panic!("expected channels.editBanned"),
        }
    }

    #[test]
    fn request_encryption_builds_a_request() {
        let mut fake = Fake { seen: None };
        let _ = super::request_encryption(
            &mut fake,
            rtd_tg::InputUser::InputUserSelf,
            1,
            vec![1, 2, 3],
        )
        .expect("invoke");
        assert!(matches!(
            fake.seen,
            Some(Method::MessagesRequestEncryption(_))
        ));
    }

    #[test]
    fn send_encrypted_file_builds_the_method() {
        use rtd_tg::{InputEncryptedChat, InputEncryptedFile};

        let mut fake = Fake { seen: None };
        let peer = InputEncryptedChat {
            chat_id: 1,
            access_hash: 2,
        };
        let file = InputEncryptedFile::InputEncryptedFile {
            id: 3,
            access_hash: 4,
        };
        let _ =
            super::send_encrypted_file(&mut fake, peer, 5, vec![1, 2, 3], file).expect("invoke");
        assert!(matches!(
            fake.seen,
            Some(Method::MessagesSendEncryptedFile(_))
        ));
    }

    #[test]
    fn wallet_get_state_builds_the_method() {
        use rtd_tg::Method;

        let mut fake = Fake { seen: None };
        let _ = super::wallet_get_state(&mut fake).expect("invoke");
        assert!(matches!(fake.seen, Some(Method::WalletGetState(_))));
    }

    #[test]
    fn wallet_get_transactions_builds_the_method() {
        use rtd_tg::Method;

        let mut fake = Fake { seen: None };
        let _ = super::wallet_get_transactions(&mut fake, true, false, "", 10).expect("invoke");
        assert!(matches!(fake.seen, Some(Method::WalletGetTransactions(_))));
    }

    #[test]
    fn wallet_send_transfer_builds_the_method() {
        use rtd_tg::{InputUser, Method};

        let mut fake = Fake { seen: None };
        let _ = super::wallet_send_transfer(&mut fake, InputUser::InputUserSelf, 1, vec![1, 2, 3])
            .expect("invoke");
        assert!(matches!(fake.seen, Some(Method::WalletSendTransfer(_))));
    }

    #[test]
    fn check_can_send_gift_builds_the_method() {
        use rtd_tg::Method;

        let mut fake = Fake { seen: None };
        let _ = super::check_can_send_gift(&mut fake, 7).expect("invoke");
        assert!(matches!(
            fake.seen,
            Some(Method::PaymentsCheckCanSendGift(_))
        ));
    }

    #[test]
    fn send_star_gift_fetches_the_payment_form() {
        use rtd_tg::{InputPeer, Method};

        let mut fake = Fake { seen: None };
        // The fake answers every call with `Bool`, so the flow stops after
        // requesting the payment form (there is no `form_id` to pay).
        let result =
            super::send_star_gift(&mut fake, InputPeer::InputPeerSelf, 7, None, false, false);
        assert!(result.is_err());
        assert!(matches!(fake.seen, Some(Method::PaymentsGetPaymentForm(_))));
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
        assert_eq!(read("messages.sendRichMessage"), Some(OpKind::Write));
        assert_eq!(read("messages.editRichMessage"), Some(OpKind::Write));
        assert_eq!(read("media.sendMarkdownFile"), Some(OpKind::Write));
    }
}
