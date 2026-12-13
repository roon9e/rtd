//! `rtd-tg` — the non-GUI Telegram client command surface.
//!
//! Prints machine-readable JSON by default; human rendering is added by the
//! hardening milestone. The command set grows with the operation registry.

use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};

use rtd_agent::Error;
use rtd_agent::account::{Account, Credentials, is_password_needed};
use rtd_agent::config::Config;
use rtd_agent::ops::{self, SendOptions};
use rtd_client::rich::RichMessage;
use rtd_tg::{
    AuthSentCode, DocumentAttribute, InputChannel, InputFile, InputGroupCall, InputNotifyPeer,
    InputPeer, InputPhoneCall, InputPrivacyKey, InputPrivacyRule, InputReplyTo, InputSavedStarGift,
    InputStickerSet, InputUser, PhoneCallDiscardReason, SendMessageAction,
};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--human") {
        HUMAN.store(true, Ordering::Relaxed);
    }
    if args.iter().any(|arg| arg == "--dry-run") {
        DRY_RUN.store(true, Ordering::Relaxed);
    }
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("ERROR: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<(), Error> {
    match args.first().map(String::as_str) {
        None | Some("help" | "--help" | "-h") => {
            print_help();
            Ok(())
        }
        Some("version" | "--version" | "-V") => {
            println!("{}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("config") => {
            let config = Config::from_env();
            println!("{}", serde_json::to_string_pretty(&config)?);
            Ok(())
        }
        Some("login") => login(&args[1..]),
        Some("me") => me(),
        Some("logout") => logout(),
        Some("sessions") => sessions(&args[1..]),
        Some("privacy") => privacy(&args[1..]),
        Some("resolve") => resolve(&args[1..]),
        Some("dialogs") => dialogs(&args[1..]),
        Some("history") => history(&args[1..]),
        Some("records") => records(&args[1..]),
        Some("message-link") => message_link(&args[1..]),
        Some("topics") => topics(&args[1..]),
        Some("search") => search(&args[1..]),
        Some("search-global") => search_global(&args[1..]),
        Some("mentions") => mentions(&args[1..]),
        Some("unread-summary") => unread_summary(&args[1..]),
        Some("send") => send(&args[1..]),
        Some("send-rich") => send_rich(&args[1..]),
        Some("dice") => dice(&args[1..]),
        Some("edit") => edit(&args[1..]),
        Some("delete") => delete(&args[1..]),
        Some("forward") => forward(&args[1..]),
        Some("react") => react(&args[1..]),
        Some("read") => read(&args[1..]),
        Some("typing") => typing(&args[1..]),
        Some("draft") => draft(&args[1..]),
        Some("pin") => pin(&args[1..], false),
        Some("unpin") => pin(&args[1..], true),
        Some("send-file") => send_file(&args[1..]),
        Some("download-media") => download_media(&args[1..]),
        Some("join") => join(&args[1..]),
        Some("leave") => leave(&args[1..]),
        Some("participants") => participants(&args[1..]),
        Some("admin-log") => admin_log(&args[1..]),
        Some("create-group") => create_group(&args[1..]),
        Some("create-channel") => create_channel(&args[1..]),
        Some("kick") => kick(&args[1..], true),
        Some("unban") => kick(&args[1..], false),
        Some("promote") => promote(&args[1..]),
        Some("slow-mode") => slow_mode(&args[1..]),
        Some("forum") => forum(&args[1..]),
        Some("delete-history") => delete_history(&args[1..]),
        Some("archive") => edit_folder(&args[1..], 1),
        Some("unarchive") => edit_folder(&args[1..], 0),
        Some("contacts") => contacts(&args[1..]),
        Some("search-contacts") => search_contacts(&args[1..]),
        Some("add-contact") => add_contact(&args[1..]),
        Some("delete-contact") => delete_contact(&args[1..]),
        Some("block") => block(&args[1..]),
        Some("unblock") => unblock(&args[1..]),
        Some("common-chats") => common_chats(&args[1..]),
        Some("set-profile") => set_profile(&args[1..]),
        Some("set-username") => set_username(&args[1..]),
        Some("set-profile-photo") => set_profile_photo(&args[1..]),
        Some("set-channel-photo") => set_channel_photo(&args[1..]),
        Some("set-chat-photo") => set_chat_photo(&args[1..]),
        Some("create-topic") => create_topic(&args[1..]),
        Some("rename-topic") => rename_topic(&args[1..]),
        Some("close-topic") => set_topic_closed(&args[1..], true),
        Some("reopen-topic") => set_topic_closed(&args[1..], false),
        Some("pin-topic") => pin_topic(&args[1..], true),
        Some("unpin-topic") => pin_topic(&args[1..], false),
        Some("stories") => stories(&args[1..]),
        Some("archive-stories") => archive_stories(&args[1..]),
        Some("read-stories") => read_stories(&args[1..]),
        Some("react-story") => react_story(&args[1..]),
        Some("send-story") => send_story(&args[1..]),
        Some("inline-query") => inline_query(&args[1..]),
        Some("send-inline") => send_inline(&args[1..]),
        Some("callback") => callback(&args[1..]),
        Some("business-bots") => business_bots(),
        Some("quick-replies") => quick_replies(&args[1..]),
        Some("chat-links") => chat_links(),
        Some("resolve-link") => resolve_link(&args[1..]),
        Some("catch-up") => catch_up(&args[1..]),
        Some("export") => export(&args[1..]),
        Some("discard-call") => discard_call(&args[1..]),
        Some("group-leave") => group_leave(&args[1..]),
        Some("group-join") => group_join(&args[1..]),
        Some("gifts") => gifts(&args[1..]),
        Some("gift-options") => gift_options(),
        Some("saved-gifts") => saved_gifts(&args[1..]),
        Some("unique-gift") => unique_gift(&args[1..]),
        Some("gift-collections") => gift_collections(&args[1..]),
        Some("save-gift") => save_gift(&args[1..]),
        Some("convert-gift") => convert_gift(&args[1..]),
        Some("upgrade-gift") => upgrade_gift(&args[1..]),
        Some("transfer-gift") => transfer_gift(&args[1..]),
        Some("display-gift") => display_gift(&args[1..]),
        Some("delete-gift") => delete_gift(&args[1..]),
        Some("wallet") => wallet(),
        Some("wallet-tx") => wallet_tx(&args[1..]),
        Some("send-gram") => send_gram(&args[1..]),
        Some("check-gift") => check_gift(&args[1..]),
        Some("send-gift") => send_gift(&args[1..]),
        Some("send-gift-resale") => send_gift_resale(&args[1..]),
        Some("invoke") => invoke(&args[1..]),
        Some("call") => call(&args[1..]),
        Some("methods") => methods(&args[1..]),
        Some("describe") => describe(&args[1..]),
        Some("notify") => notify(&args[1..]),
        Some("mute") => mute(&args[1..]),
        Some("unmute") => unmute(&args[1..]),
        Some("full-user") => full_user(&args[1..]),
        Some("stats") => stats(&args[1..], false),
        Some("mg-stats") => stats(&args[1..], true),
        Some("create-invite") => create_invite(&args[1..]),
        Some("invites") => invites(&args[1..]),
        Some("invite") => invite(&args[1..]),
        Some("edit-invite") => edit_invite(&args[1..]),
        Some("revoke-invite") => revoke_invite(&args[1..]),
        Some("join-invite") => join_invite(&args[1..]),
        Some("check-invite") => check_invite(&args[1..]),
        Some("invite-importers") => invite_importers(&args[1..]),
        Some("join-request") => join_request(&args[1..]),
        Some("join-requests-hide") => join_requests_hide(&args[1..]),
        Some("scheduled") => scheduled(&args[1..]),
        Some("scheduled-ids") => scheduled_ids(&args[1..]),
        Some("send-scheduled") => send_scheduled(&args[1..]),
        Some("delete-scheduled") => delete_scheduled(&args[1..]),
        Some("send-poll") => send_poll(&args[1..]),
        Some("send-geo") => send_geo(&args[1..]),
        Some("send-venue") => send_venue(&args[1..]),
        Some("send-contact") => send_contact(&args[1..]),
        Some("send-url") => send_url(&args[1..]),
        Some("web-view") => web_view(&args[1..]),
        Some("simple-web-view") => simple_web_view(&args[1..]),
        Some("prolong-web-view") => prolong_web_view(&args[1..]),
        Some("business-intro") => business_intro(&args[1..]),
        Some("business-location") => business_location(&args[1..]),
        Some("business-hours") => business_hours(&args[1..]),
        Some("business-greeting") => business_greeting(&args[1..]),
        Some("business-away") => business_away(&args[1..]),
        Some("send-game") => send_game(&args[1..]),
        Some("app-web-view") => app_web_view(&args[1..]),
        Some("chat-about") => chat_about(&args[1..]),
        Some("password") => password(),
        Some("password-settings") => password_settings(),
        Some("set-password") => set_password(&args[1..]),
        Some("remove-password") => remove_password(),
        Some("app-config") => app_config(&args[1..]),
        Some("nearest-dc") => nearest_dc(),
        Some("cdn-config") => cdn_config(),
        Some("pinned-dialogs") => pinned_dialogs(&args[1..]),
        Some("full-channel") => full_channel(&args[1..]),
        Some("full-chat") => full_chat(&args[1..]),
        Some("edit-data") => edit_data(&args[1..]),
        Some("user-photos") => user_photos(&args[1..]),
        Some("peer-dialogs") => peer_dialogs(&args[1..]),
        Some("sticker-set") => sticker_set(&args[1..]),
        Some("sticker-set-id") => sticker_set_id(&args[1..]),
        Some("all-stickers") => all_stickers(&args[1..]),
        Some("search-stickers") => search_stickers(&args[1..]),
        Some("transcribe") => transcribe(&args[1..]),
        Some("poll-results") => poll_results(&args[1..]),
        Some("unread-reactions") => unread_reactions(&args[1..]),
        Some("read-reactions") => read_reactions(&args[1..]),
        Some("reactions") => reactions(&args[1..]),
        Some("stars") => stars(&args[1..]),
        Some("stars-tx") => stars_tx(&args[1..]),
        Some("revenue") => revenue(&args[1..]),
        Some("story-views") => story_views(&args[1..]),
        Some("boost-status") => boost_status(&args[1..]),
        Some("boosts") => boosts(&args[1..]),
        Some("my-boosts") => my_boosts(),
        Some("boost") => boost(&args[1..]),
        Some("bot-commands") => bot_commands(),
        Some(other) => Err(format!("unknown command {other:?}; run `rtd-tg help`").into()),
    }
}

/// Connects an [`Account`] using the resolved configuration.
fn connect() -> Result<Account, Error> {
    let config = Config::from_env();
    let credentials = Credentials::from_env();
    let proxy = rtd_agent::proxy::from_env()?;
    Account::connect_with(credentials, config.session_path, config.dc, proxy)
}

/// Returns an [`InputPeer`] for `target` (self, `@username`, a `t.me` link, or a
/// private-post link).
fn input_peer(account: &mut Account, target: &str) -> Result<InputPeer, Error> {
    if target == "me" || target == "self" {
        return Ok(InputPeer::InputPeerSelf);
    }
    if let Some(post) = rtd_client::parse_private_post(target) {
        return Ok(ops::resolve_private_channel(account, post.channel_id)?);
    }
    Ok(ops::resolve_username(account, username_of(target))?)
}

/// Extracts a username from `@name`, a `t.me` link, or a bare name.
fn username_of(target: &str) -> &str {
    let target = target.strip_prefix('@').unwrap_or(target);
    target
        .strip_prefix("https://t.me/")
        .or_else(|| target.strip_prefix("t.me/"))
        .unwrap_or(target)
}

/// `login sendcode|code|bot|qr`.
fn login(args: &[String]) -> Result<(), Error> {
    match args.first().map(String::as_str) {
        Some("qr") => login_qr(&args[1..]),
        Some("import-telethon") => import_telethon(&args[1..]),
        Some("import-tdata") => import_tdata(&args[1..]),
        Some("sendcode") => {
            let phone = require(args, "--phone")?;
            let mut account = connect()?;
            match account.send_code(phone)? {
                AuthSentCode::SentCode {
                    phone_code_hash, ..
                }
                | AuthSentCode::SentCodePaymentRequired {
                    phone_code_hash, ..
                } => {
                    println!("{}", serde_json::json!({ "phoneCodeHash": phone_code_hash }));
                }
                AuthSentCode::SentCodeSuccess { .. } => {
                    println!("{}", serde_json::json!({ "authorized": true }));
                }
            }
            Ok(())
        }
        Some("code") => {
            let phone = require(args, "--phone")?;
            let hash = require(args, "--hash")?;
            let code = require(args, "--code")?;
            let password = flag(args, "--password");
            let mut account = connect()?;
            match account.sign_in(phone, hash, code) {
                Ok(_) => {}
                Err(error) if is_password_needed(&error) => {
                    let password = password.ok_or("--password required for 2FA")?;
                    account.check_password(password.as_bytes())?;
                }
                Err(error) => return Err(error),
            }
            println!("{}", serde_json::json!({ "authorized": true }));
            Ok(())
        }
        Some("bot") => {
            let token = require(args, "--token")?;
            let mut account = connect()?;
            account.bot_sign_in(token)?;
            println!("{}", serde_json::json!({ "authorized": true }));
            Ok(())
        }
        _ => Err("usage: rtd-tg login sendcode --phone P | code --phone P --hash H --code C [--password PW] | bot --token T | qr".into()),
    }
}

/// `login qr` — authorize by scanning a rendered QR code.
///
/// Prints a JSON line with the `tg://login?token=` URL on stdout and the QR
/// itself (Unicode half-blocks) on stderr, then polls until the token is
/// scanned on a phone (Telegram → Settings → Devices → Link Desktop Device).
fn login_qr(args: &[String]) -> Result<(), Error> {
    let mut account = connect()?;
    loop {
        let token = account.export_login_token()?;
        println!(
            "{}",
            serde_json::json!({ "url": token.url, "expires": token.expires })
        );
        eprintln!("{}", render_qr(&token.url)?);
        if let Ok(path) = std::env::var(QR_HTML_ENV) {
            let _ = write_qr_html(&token.url, &path);
        }
        let deadline = i64::from(token.expires);
        loop {
            std::thread::sleep(std::time::Duration::from_secs(1));
            match account.qr_login_status(token.token.clone()) {
                Ok(Some(_)) => {
                    println!("{}", serde_json::json!({ "authorized": true }));
                    return Ok(());
                }
                Ok(None) => {}
                Err(error) if is_password_needed(&error) => {
                    let password = flag(args, "--password")
                        .map(str::to_owned)
                        .or_else(|| std::env::var(TWO_FACTOR_ENV).ok())
                        .filter(|value| !value.is_empty())
                        .ok_or(
                            "2FA password required after scanning; pass --password or set \
                             RTD_AGENT_2FA",
                        )?;
                    account.check_password(password.as_bytes())?;
                    println!("{}", serde_json::json!({ "authorized": true }));
                    return Ok(());
                }
                Err(error) => return Err(error),
            }
            if now_unix() >= deadline {
                break;
            }
        }
    }
}

/// The environment variable holding the account's 2FA password, if any.
const TWO_FACTOR_ENV: &str = "RTD_AGENT_2FA";

/// `login import-telethon --session <string>` — import a Telethon `StringSession`.
fn import_telethon(args: &[String]) -> Result<(), Error> {
    let session = require(args, "--session")?;
    let imported = rtd_client::storage::decode_telethon(session)?;
    store_session(&imported.session_data())?;
    println!(
        "{}",
        serde_json::json!({ "imported": true, "dc": imported.dc, "address": imported.address })
    );
    Ok(())
}

/// `login import-tdata <dir> [--passcode P]` — import a Telegram Desktop `tdata`.
fn import_tdata(args: &[String]) -> Result<(), Error> {
    let dir =
        first_positional(args).ok_or("usage: rtd-tg login import-tdata <dir> [--passcode P]")?;
    let passcode = flag(args, "--passcode").unwrap_or("");
    let accounts = rtd_client::tdesktop::read(dir, passcode.as_bytes())?;
    let account = accounts.first().ok_or("tdata has no accounts")?;
    let auth_key = account
        .keys
        .get(&account.main_dc)
        .ok_or("tdata has no key for the main datacenter")?;
    let data = rtd_client::SessionData {
        auth_key: *auth_key,
        session_id: 0,
        salt: 0,
    };
    store_session(&data)?;
    println!(
        "{}",
        serde_json::json!({ "imported": true, "dc": account.main_dc, "user_id": account.user_id })
    );
    Ok(())
}

/// Writes `data` to the configured session file.
fn store_session(data: &rtd_client::SessionData) -> Result<(), Error> {
    use rtd_client::storage::{FileStorage, Storage};
    let config = Config::from_env();
    FileStorage::new(config.session_path).store(data)?;
    Ok(())
}

/// The environment variable for the self-refreshing QR HTML output path.
const QR_HTML_ENV: &str = "RTD_AGENT_QR_HTML";

/// Writes a self-refreshing HTML page rendering `url` as an SVG QR code.
///
/// The page embeds `<meta http-equiv='refresh' content='2'>`, so a browser that
/// has it open always shows the newest token even as the login rotates them.
fn write_qr_html(url: &str, path: &str) -> Result<(), Error> {
    let svg = qr_svg(url)?;
    let html = format!(
        "<!doctype html><html><head><meta charset='utf-8'>\
         <meta http-equiv='refresh' content='2'><title>Telegram login</title>\
         </head><body style='margin:0;background:#fff;text-align:center'>\
         {svg}<p style='font:14px monospace;word-break:break-all'>{url}</p>\
         </body></html>"
    );
    let temp = format!("{path}.tmp");
    std::fs::write(&temp, html)?;
    std::fs::rename(&temp, path)?;
    Ok(())
}

/// Builds an SVG QR code for `text` with a four-module quiet zone.
fn qr_svg(text: &str) -> Result<String, Error> {
    let code = qrcode::QrCode::new(text.as_bytes())
        .map_err(|error| -> Error { format!("qr encode failed: {error:?}").into() })?;
    let width = code.width();
    let colors = code.to_colors();
    let border = 4usize;
    let size = width + border * 2;
    let mut svg = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' width='320' height='320' \
         viewBox='0 0 {size} {size}' shape-rendering='crispEdges'>\
         <rect width='{size}' height='{size}' fill='#ffffff'/><path d='"
    );
    for y in 0..width {
        for x in 0..width {
            if colors[y * width + x] == qrcode::Color::Dark {
                svg.push_str(&format!("M{} {}h1v1h-1z", x + border, y + border));
            }
        }
    }
    svg.push_str("' fill='#000000'/></svg>");
    Ok(svg)
}

/// Returns the current Unix time in seconds.
fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs() as i64)
        .unwrap_or(0)
}

/// Renders `text` as a QR code using Unicode half-blocks (two module rows per
/// line), with a two-module quiet zone.
fn render_qr(text: &str) -> Result<String, Error> {
    let code = qrcode::QrCode::new(text.as_bytes())
        .map_err(|error| -> Error { format!("qr encode failed: {error:?}").into() })?;
    let width = code.width();
    let colors = code.to_colors();
    let dark = |x: usize, y: usize| -> bool {
        x < width && y < width && colors[y * width + x] == qrcode::Color::Dark
    };
    let border = 2usize;
    let span = width + border * 2;
    let mut out = String::new();
    let mut row = 0;
    while row < span {
        for col in 0..span {
            let module = |x: isize, y: isize| -> bool {
                if x < 0 || y < 0 {
                    return false;
                }
                dark(x as usize, y as usize)
            };
            let x = col as isize - border as isize;
            let top = module(x, row as isize - border as isize);
            let bottom = module(x, (row + 1) as isize - border as isize);
            out.push(match (top, bottom) {
                (true, true) => '█',
                (true, false) => '▀',
                (false, true) => '▄',
                (false, false) => ' ',
            });
        }
        out.push('\n');
        row += 2;
    }
    Ok(out)
}

/// `me`.
fn me() -> Result<(), Error> {
    let mut account = connect()?;
    let user = account.self_user()?;
    println!(
        "{}",
        rtd_client::json::format(&rtd_tg::Object::User(Box::new(user)))
    );
    Ok(())
}

/// `logout`.
fn logout() -> Result<(), Error> {
    let mut account = connect()?;
    let _ = ops::log_out(&mut account)?;
    let _ = std::fs::remove_file(account.session_path());
    println!("{}", serde_json::json!({ "loggedOut": true }));
    Ok(())
}

/// `sessions [revoke --hash H]`.
fn sessions(args: &[String]) -> Result<(), Error> {
    let mut account = connect()?;
    if let Some("revoke") = args.first().map(String::as_str) {
        let hash = require(args, "--hash")?.parse::<i64>()?;
        let object = ops::reset_authorization(&mut account, hash)?;
        print_object(&object);
        return Ok(());
    }
    let object = ops::get_authorizations(&mut account)?;
    print_object(&object);
    Ok(())
}

/// `privacy get --key K`.
fn privacy(args: &[String]) -> Result<(), Error> {
    let key_name = require(args, "--key")?;
    let key = privacy_key(key_name).ok_or_else(|| format!("unknown privacy key {key_name:?}"))?;
    let mut account = connect()?;
    let object = ops::get_privacy(&mut account, key)?;
    print_object(&object);
    Ok(())
}

/// `resolve <peer>`.
fn resolve(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg resolve <peer>")?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    println!("{}", serde_json::json!({ "peer": format!("{peer:?}") }));
    Ok(())
}

/// `dialogs [--limit N]`.
fn dialogs(args: &[String]) -> Result<(), Error> {
    let limit = limit(args, 20);
    let mut account = connect()?;
    let object = ops::get_dialogs(&mut account, limit)?;
    print_object(&object);
    Ok(())
}

/// `history <peer> [--topic ID] [--limit N]`.
fn history(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg history <peer> [--topic ID]")?;
    let limit = limit(args, 20);
    let topic = flag(args, "--topic").and_then(|value| value.parse::<i32>().ok());
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    let object = match topic {
        Some(topic) => ops::get_replies(&mut account, peer, topic, limit)?,
        None => ops::get_history(&mut account, peer, limit)?,
    };
    print_object(&object);
    Ok(())
}

/// `records <peer> [--topic ID] [--all] [--limit N]` — curated JSON records.
///
/// With `--topic`, the forum topic's replies (`messages.getReplies`) are read
/// instead of the peer's top-level history. With `--all`, pages through the
/// whole history/topic (Telegram caps one call at ~100) until exhausted or
/// `--limit` messages were collected.
fn records(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args)
        .ok_or("usage: rtd-tg records <peer> [--topic ID] [--all] [--limit N]")?;
    let limit = limit(args, 20);
    let topic = flag(args, "--topic").and_then(|value| value.parse::<i32>().ok());
    let all = has_flag(args, "--all");
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;

    if !all {
        let object = match topic {
            Some(topic) => ops::get_replies(&mut account, peer, topic, limit)?,
            None => ops::get_history(&mut account, peer, limit)?,
        };
        println!(
            "{}",
            serde_json::to_string_pretty(&rtd_agent::records::message_records(&object))?
        );
        return Ok(());
    }

    let cap = if limit <= 0 { i32::MAX } else { limit };
    let mut collected: Vec<serde_json::Value> = Vec::new();
    let mut offset_id = 0i32;
    loop {
        let remaining = cap.saturating_sub(collected.len() as i32);
        if remaining <= 0 {
            break;
        }
        let page = remaining.min(100);
        let object = match topic {
            Some(topic) => {
                ops::get_replies_page(&mut account, peer.clone(), topic, offset_id, page)?
            }
            None => ops::get_history_page(&mut account, peer.clone(), offset_id, page)?,
        };
        let batch = rtd_agent::records::message_records(&object);
        let items = batch.as_array().cloned().unwrap_or_default();
        if items.is_empty() {
            break;
        }
        let oldest = items
            .iter()
            .filter_map(|value| value.get("id").and_then(serde_json::Value::as_i64))
            .min();
        let short_page = items.len() < page as usize;
        collected.extend(items);
        if short_page {
            break;
        }
        match oldest {
            Some(id) if id > 0 => offset_id = id as i32,
            _ => break,
        }
        std::thread::sleep(std::time::Duration::from_millis(1200));
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::Value::Array(collected))?
    );
    Ok(())
}

/// `message-link <link>` — fetch the message a private-post link points at.
fn message_link(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg message-link <link>")?;
    let post = rtd_client::parse_private_post(target)
        .ok_or_else(|| format!("not a private-post link: {target:?}"))?;
    let post_id = post.post_id.ok_or("private-post link has no message id")?;
    let mut account = connect()?;
    let object = ops::messages_from_link(&mut account, post.channel_id, post_id)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&rtd_agent::records::message_records(&object))?
    );
    Ok(())
}

/// `topics <peer> [--json] [--limit N]`.
///
/// With `--json`, prints curated topic records (`{id, title, top_message, ...}`)
/// instead of the raw TL dump; the `id` is the `--topic` argument for `records`.
fn topics(args: &[String]) -> Result<(), Error> {
    let target =
        first_positional(args).ok_or("usage: rtd-tg topics <peer> [--json] [--limit N]")?;
    let limit = limit(args, 20);
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    let object = ops::get_forum_topics(&mut account, peer, limit)?;
    if has_flag(args, "--json") {
        println!(
            "{}",
            serde_json::to_string_pretty(&rtd_agent::records::forum_topic_records(&object))?
        );
        return Ok(());
    }
    print_object(&object);
    Ok(())
}

/// `search <peer> <query> [--limit N]`.
fn search(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg search <peer> <query>")?;
    let query = positional_at(args, 1).ok_or("usage: rtd-tg search <peer> <query>")?;
    let limit = limit(args, 20);
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    let object = ops::search(&mut account, peer, query, limit)?;
    print_object(&object);
    Ok(())
}

/// `search-global <query> [--limit N]`.
fn search_global(args: &[String]) -> Result<(), Error> {
    let query = first_positional(args).ok_or("usage: rtd-tg search-global <query>")?;
    let limit = limit(args, 20);
    let mut account = connect()?;
    let object = ops::search_global(&mut account, query, limit)?;
    print_object(&object);
    Ok(())
}

/// `mentions <peer> [--limit N]`.
fn mentions(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg mentions <peer> [--limit N]")?;
    let limit = limit(args, 20);
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    let object = ops::get_unread_mentions(&mut account, peer, limit)?;
    print_object(&object);
    Ok(())
}

/// `send <peer> <text> [--topic ID] [--reply ID] [--schedule TS] [--silent]`.
fn send(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg send <peer> <text>")?;
    let text = positional_at(args, 1).ok_or("usage: rtd-tg send <peer> <text>")?;
    if dry_run(
        "messages.sendMessage",
        serde_json::json!({ "peer": target, "text": text }),
    ) {
        return Ok(());
    }
    let topic = flag(args, "--topic").and_then(|value| value.parse::<i32>().ok());
    let reply = flag(args, "--reply").and_then(|value| value.parse::<i32>().ok());
    let options = SendOptions {
        silent: has_flag(args, "--silent"),
        no_webpage: has_flag(args, "--no-webpage"),
        schedule_date: flag(args, "--schedule").and_then(|value| value.parse::<i32>().ok()),
        reply_to: reply_to(topic, reply),
    };
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    let object = ops::send_text(&mut account, peer, text, options)?;
    print_object(&object);
    Ok(())
}

/// `send-rich <peer> [--markdown <text> | --html <text> | --markdown-file <path>]`.
fn send_rich(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or(
        "usage: rtd-tg send-rich <peer> [--markdown <text> | --html <text> | --markdown-file <path>]",
    )?;
    let file = flag(args, "--markdown-file");
    let markdown = flag(args, "--markdown");
    let html = flag(args, "--html");
    let sources =
        u8::from(file.is_some()) + u8::from(markdown.is_some()) + u8::from(html.is_some());
    if sources != 1 {
        return Err("send-rich needs exactly one of --markdown, --html or --markdown-file".into());
    }
    if dry_run(
        "messages.sendRichMessage",
        serde_json::json!({ "peer": target }),
    ) {
        return Ok(());
    }
    let topic = flag(args, "--topic").and_then(|value| value.parse::<i32>().ok());
    let reply = flag(args, "--reply").and_then(|value| value.parse::<i32>().ok());
    let options = SendOptions {
        silent: has_flag(args, "--silent"),
        no_webpage: has_flag(args, "--no-webpage"),
        schedule_date: flag(args, "--schedule").and_then(|value| value.parse::<i32>().ok()),
        reply_to: reply_to(topic, reply),
    };
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    if let Some(path) = file {
        let split = !has_flag(args, "--no-split");
        let limit = flag(args, "--limit")
            .and_then(|value| value.parse::<usize>().ok())
            .unwrap_or(8000);
        let sent = ops::send_markdown_file(&mut account, peer, path, options, split, limit)?;
        println!(
            "{}",
            serde_json::json!({ "parts": sent.parts, "message_ids": sent.message_ids })
        );
        return Ok(());
    }
    let rich = match (markdown, html) {
        (Some(text), _) => RichMessage::markdown(text),
        (_, Some(text)) => RichMessage::html(text),
        _ => return Err("send-rich needs a rich source".into()),
    };
    print_object(&ops::send_rich(&mut account, peer, rich, options)?);
    Ok(())
}

/// `dice <peer> <emoji>`.
fn dice(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg dice <peer> <emoji>")?;
    let emoticon = positional_at(args, 1).ok_or("usage: rtd-tg dice <peer> <emoji>")?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    let object = ops::send_dice(&mut account, peer, emoticon)?;
    print_object(&object);
    Ok(())
}

/// `edit <peer> <id> <text>`.
fn edit(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg edit <peer> <id> <text>")?;
    let id = positional_at(args, 1)
        .ok_or("usage: rtd-tg edit <peer> <id> <text>")?
        .parse::<i32>()?;
    let text = positional_at(args, 2).ok_or("usage: rtd-tg edit <peer> <id> <text>")?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    let object = ops::edit_message(&mut account, peer, id, text)?;
    print_object(&object);
    Ok(())
}

/// `delete <id>... [--revoke]`.
fn delete(args: &[String]) -> Result<(), Error> {
    let ids = id_list(args, 0)?;
    if dry_run("messages.deleteMessages", serde_json::json!({ "ids": ids })) {
        return Ok(());
    }
    let mut account = connect()?;
    let object = ops::delete_messages(&mut account, ids, has_flag(args, "--revoke"))?;
    print_object(&object);
    Ok(())
}

/// `forward <from> <to> <id>...`.
fn forward(args: &[String]) -> Result<(), Error> {
    let from = first_positional(args).ok_or("usage: rtd-tg forward <from> <to> <id>...")?;
    let to = positional_at(args, 1).ok_or("usage: rtd-tg forward <from> <to> <id>...")?;
    let ids = id_list(args, 2)?;
    let mut account = connect()?;
    let from_peer = input_peer(&mut account, from)?;
    let to_peer = input_peer(&mut account, to)?;
    let object = ops::forward_messages(&mut account, from_peer, to_peer, ids)?;
    print_object(&object);
    Ok(())
}

/// `react <peer> <msg-id> <emoji>`.
fn react(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg react <peer> <msg-id> <emoji>")?;
    let msg_id = positional_at(args, 1)
        .ok_or("usage: rtd-tg react <peer> <msg-id> <emoji>")?
        .parse::<i32>()?;
    let emoticon = positional_at(args, 2).ok_or("usage: rtd-tg react <peer> <msg-id> <emoji>")?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    let object = ops::send_reaction(&mut account, peer, msg_id, emoticon)?;
    print_object(&object);
    Ok(())
}

/// `read <peer> [--max-id N]`.
fn read(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg read <peer> [--max-id N]")?;
    let max_id = flag(args, "--max-id")
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(0);
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    let object = ops::read_history(&mut account, peer, max_id)?;
    print_object(&object);
    Ok(())
}

/// `typing <peer> [--action typing|cancel]`.
fn typing(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg typing <peer> [--action typing]")?;
    let action = match flag(args, "--action").unwrap_or("typing") {
        "cancel" => SendMessageAction::SendMessageCancelAction,
        _ => SendMessageAction::SendMessageTypingAction,
    };
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    let object = ops::set_typing(&mut account, peer, action)?;
    print_object(&object);
    Ok(())
}

/// `draft <peer> <text>`.
fn draft(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg draft <peer> <text>")?;
    let text = positional_at(args, 1).ok_or("usage: rtd-tg draft <peer> <text>")?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    let object = ops::save_draft(&mut account, peer, text)?;
    print_object(&object);
    Ok(())
}

/// `pin|unpin <peer> <id>`.
fn pin(args: &[String], unpin: bool) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg pin <peer> <id>")?;
    let id = positional_at(args, 1)
        .ok_or("usage: rtd-tg pin <peer> <id>")?
        .parse::<i32>()?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    let object = ops::update_pinned_message(&mut account, peer, id, unpin)?;
    print_object(&object);
    Ok(())
}

/// Builds a reply/topic target, if either is set.
fn reply_to(topic: Option<i32>, reply: Option<i32>) -> Option<InputReplyTo> {
    if topic.is_none() && reply.is_none() {
        return None;
    }
    // For a forum topic with no explicit reply, reply to the topic's top message
    // itself; otherwise `reply_to_msg_id: 0` makes Telegram ignore `top_msg_id`
    // and the message lands in the General topic.
    Some(InputReplyTo::InputReplyToMessage {
        flags: 0,
        reply_to_msg_id: reply.or(topic).unwrap_or(0),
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

/// `send-file <peer> <path> [--caption C] [--silent]`.
fn send_file(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg send-file <peer> <path>")?;
    let path = positional_at(args, 1).ok_or("usage: rtd-tg send-file <peer> <path>")?;
    let caption = flag(args, "--caption").unwrap_or("");
    let silent = args.iter().any(|argument| argument == "--silent");
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::send_file(&mut account, peer, path, caption, silent)?);
    Ok(())
}

/// `download-media <msg-id> <path>`.
fn download_media(args: &[String]) -> Result<(), Error> {
    let msg_id = positional_at(args, 0)
        .ok_or("usage: rtd-tg download-media <msg-id> <path>")?
        .parse::<i32>()?;
    let path = positional_at(args, 1).ok_or("usage: rtd-tg download-media <msg-id> <path>")?;
    let mut account = connect()?;
    let bytes = ops::download_media(&mut account, msg_id, path)?;
    println!("{}", serde_json::json!({ "path": path, "bytes": bytes }));
    Ok(())
}

/// `unread-summary [--limit N]` — list dialogs with unread state.
fn unread_summary(args: &[String]) -> Result<(), Error> {
    let limit = limit(args, 100);
    let mut account = connect()?;
    let object = ops::get_dialogs(&mut account, limit)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&unread_summary_of(&object))?
    );
    Ok(())
}

/// Builds a JSON array of unread dialogs from a `messages.getDialogs` result.
fn unread_summary_of(object: &rtd_tg::Object) -> serde_json::Value {
    use rtd_tg::{Chat, Dialog, MessagesDialogs, Peer, User};

    let rtd_tg::Object::MessagesDialogs(page) = object else {
        return serde_json::Value::Array(Vec::new());
    };
    let (dialogs, chats, users) = match page.as_ref() {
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
        MessagesDialogs::DialogsNotModified { .. } => {
            return serde_json::Value::Array(Vec::new());
        }
    };

    let mut names: std::collections::HashMap<i64, String> = std::collections::HashMap::new();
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

    let mut entries = Vec::new();
    for dialog in dialogs {
        let Dialog::Dialog {
            peer,
            unread_count,
            unread_mentions_count,
            unread_reactions_count,
            ..
        } = dialog
        else {
            continue;
        };
        if *unread_count == 0 && *unread_mentions_count == 0 && *unread_reactions_count == 0 {
            continue;
        }
        let peer_id = match peer.as_ref() {
            Peer::PeerUser { user_id } => *user_id,
            Peer::PeerChat { chat_id } => *chat_id,
            Peer::PeerChannel { channel_id } => *channel_id,
        };
        entries.push(serde_json::json!({
            "peer_id": peer_id,
            "name": names.get(&peer_id).cloned().unwrap_or_default(),
            "unread": unread_count,
            "mentions": unread_mentions_count,
            "reactions": unread_reactions_count,
        }));
    }
    serde_json::Value::Array(entries)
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

/// Returns an [`InputChannel`] for `target`.
fn input_channel(account: &mut Account, target: &str) -> Result<InputChannel, Error> {
    match input_peer(account, target)? {
        InputPeer::InputPeerChannel {
            channel_id,
            access_hash,
        } => Ok(InputChannel::InputChannel {
            channel_id,
            access_hash,
        }),
        _ => Err("peer is not a channel or supergroup".into()),
    }
}

/// Returns an [`InputUser`] for `target`.
fn input_user(account: &mut Account, target: &str) -> Result<InputUser, Error> {
    match input_peer(account, target)? {
        InputPeer::InputPeerUser {
            user_id,
            access_hash,
        } => Ok(InputUser::InputUser {
            user_id,
            access_hash,
        }),
        InputPeer::InputPeerSelf => Ok(InputUser::InputUserSelf),
        _ => Err("peer is not a user".into()),
    }
}

/// `join <channel>`.
fn join(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg join <channel>")?;
    let mut account = connect()?;
    let channel = input_channel(&mut account, target)?;
    print_object(&ops::join_channel(&mut account, channel)?);
    Ok(())
}

/// `leave <channel>`.
fn leave(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg leave <channel>")?;
    let mut account = connect()?;
    let channel = input_channel(&mut account, target)?;
    print_object(&ops::leave_channel(&mut account, channel)?);
    Ok(())
}

/// `participants <channel> [--offset N] [--limit N]`.
fn participants(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg participants <channel>")?;
    let offset = flag(args, "--offset")
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(0);
    let limit = limit(args, 20);
    let mut account = connect()?;
    let channel = input_channel(&mut account, target)?;
    print_object(&ops::get_participants(
        &mut account,
        channel,
        offset,
        limit,
    )?);
    Ok(())
}

/// `admin-log <channel> [--max-id A] [--min-id B] [--limit N]`.
fn admin_log(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg admin-log <channel>")?;
    let max_id = flag(args, "--max-id")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(0);
    let min_id = flag(args, "--min-id")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(0);
    let limit = limit(args, 20);
    let mut account = connect()?;
    let channel = input_channel(&mut account, target)?;
    print_object(&ops::get_admin_log(
        &mut account,
        channel,
        max_id,
        min_id,
        limit,
    )?);
    Ok(())
}

/// `create-group <title> <user>...`.
fn create_group(args: &[String]) -> Result<(), Error> {
    let title = first_positional(args).ok_or("usage: rtd-tg create-group <title> <user>...")?;
    let mut account = connect()?;
    let mut users = Vec::new();
    for target in args.iter().filter(|arg| !arg.starts_with("--")).skip(1) {
        users.push(input_user(&mut account, target)?);
    }
    print_object(&ops::create_group(&mut account, title, users)?);
    Ok(())
}

/// `create-channel <title> [--about A] [--broadcast] [--megagroup] [--forum]`.
fn create_channel(args: &[String]) -> Result<(), Error> {
    let title = first_positional(args).ok_or("usage: rtd-tg create-channel <title> [--about A]")?;
    let about = flag(args, "--about").unwrap_or("");
    let broadcast = has_flag(args, "--broadcast");
    let megagroup = has_flag(args, "--megagroup") || !broadcast;
    let forum = has_flag(args, "--forum");
    let mut account = connect()?;
    print_object(&ops::create_channel(
        &mut account,
        title,
        about,
        broadcast,
        megagroup,
        forum,
    )?);
    Ok(())
}

/// `kick|unban <channel> <user>`.
fn kick(args: &[String], banned: bool) -> Result<(), Error> {
    let channel_target = first_positional(args).ok_or("usage: rtd-tg kick <channel> <user>")?;
    let user_target = positional_at(args, 1).ok_or("usage: rtd-tg kick <channel> <user>")?;
    let mut account = connect()?;
    let channel = input_channel(&mut account, channel_target)?;
    let participant = input_peer(&mut account, user_target)?;
    print_object(&ops::edit_banned(
        &mut account,
        channel,
        participant,
        banned,
        0,
    )?);
    Ok(())
}

/// `promote <channel> <user> [--rank R]`.
fn promote(args: &[String]) -> Result<(), Error> {
    let channel_target = first_positional(args).ok_or("usage: rtd-tg promote <channel> <user>")?;
    let user_target = positional_at(args, 1).ok_or("usage: rtd-tg promote <channel> <user>")?;
    let rank = flag(args, "--rank").map(str::to_owned);
    let mut account = connect()?;
    let channel = input_channel(&mut account, channel_target)?;
    let user = input_user(&mut account, user_target)?;
    print_object(&ops::edit_admin(&mut account, channel, user, true, rank)?);
    Ok(())
}

/// `slow-mode <channel> <seconds>`.
fn slow_mode(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg slow-mode <channel> <seconds>")?;
    let seconds = positional_at(args, 1)
        .ok_or("usage: rtd-tg slow-mode <channel> <seconds>")?
        .parse::<i32>()?;
    let mut account = connect()?;
    let channel = input_channel(&mut account, target)?;
    print_object(&ops::toggle_slow_mode(&mut account, channel, seconds)?);
    Ok(())
}

/// `forum <channel> on|off`.
fn forum(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg forum <channel> on|off")?;
    let enabled = matches!(positional_at(args, 1), Some("on" | "enable" | "true"));
    let mut account = connect()?;
    let channel = input_channel(&mut account, target)?;
    print_object(&ops::toggle_forum(&mut account, channel, enabled)?);
    Ok(())
}

/// `delete-history <peer> [--revoke]`.
fn delete_history(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg delete-history <peer> [--revoke]")?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::delete_history(
        &mut account,
        peer,
        0,
        has_flag(args, "--revoke"),
    )?);
    Ok(())
}

/// `archive|unarchive <peer>`.
fn edit_folder(args: &[String], folder_id: i32) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg archive <peer>")?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::edit_peer_folders(&mut account, peer, folder_id)?);
    Ok(())
}

/// `contacts [--hash H]`.
fn contacts(args: &[String]) -> Result<(), Error> {
    let hash = flag(args, "--hash")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(0);
    let mut account = connect()?;
    print_object(&ops::get_contacts(&mut account, hash)?);
    Ok(())
}

/// `search-contacts <query> [--limit N]`.
fn search_contacts(args: &[String]) -> Result<(), Error> {
    let query = first_positional(args).ok_or("usage: rtd-tg search-contacts <query>")?;
    let limit = limit(args, 20);
    let mut account = connect()?;
    print_object(&ops::search_contacts(&mut account, query, limit)?);
    Ok(())
}

/// `add-contact <user> [--first F] [--last L] [--phone P]`.
fn add_contact(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg add-contact <user>")?;
    let first = flag(args, "--first").unwrap_or("");
    let last = flag(args, "--last").unwrap_or("");
    let phone = flag(args, "--phone").unwrap_or("");
    let mut account = connect()?;
    let user = input_user(&mut account, target)?;
    print_object(&ops::add_contact(&mut account, user, first, last, phone)?);
    Ok(())
}

/// `delete-contact <user>...`.
fn delete_contact(args: &[String]) -> Result<(), Error> {
    let mut account = connect()?;
    let mut ids = Vec::new();
    for target in args.iter().filter(|arg| !arg.starts_with("--")) {
        ids.push(input_user(&mut account, target)?);
    }
    print_object(&ops::delete_contacts(&mut account, ids)?);
    Ok(())
}

/// `block <peer>`.
fn block(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg block <peer>")?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::block(&mut account, peer)?);
    Ok(())
}

/// `unblock <peer>`.
fn unblock(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg unblock <peer>")?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::unblock(&mut account, peer)?);
    Ok(())
}

/// `common-chats <user> [--limit N]`.
fn common_chats(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg common-chats <user>")?;
    let limit = limit(args, 20);
    let mut account = connect()?;
    let user = input_user(&mut account, target)?;
    print_object(&ops::get_common_chats(&mut account, user, limit)?);
    Ok(())
}

/// `set-profile [--first F] [--last L] [--about A]`.
fn set_profile(args: &[String]) -> Result<(), Error> {
    let first = flag(args, "--first").map(str::to_owned);
    let last = flag(args, "--last").map(str::to_owned);
    let about = flag(args, "--about").map(str::to_owned);
    let mut account = connect()?;
    print_object(&ops::update_profile(&mut account, first, last, about)?);
    Ok(())
}

/// `set-username <username>`.
fn set_username(args: &[String]) -> Result<(), Error> {
    let username = first_positional(args).ok_or("usage: rtd-tg set-username <username>")?;
    let mut account = connect()?;
    print_object(&ops::update_username(&mut account, username)?);
    Ok(())
}

/// Reads a file and uploads it, returning the `InputFile`.
fn upload_path(account: &mut Account, path: &str) -> Result<InputFile, Error> {
    let data = std::fs::read(path)?;
    let name = std::path::Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("photo.jpg");
    account.upload_file(name, &data)
}

/// `set-profile-photo <path>`.
fn set_profile_photo(args: &[String]) -> Result<(), Error> {
    let path = first_positional(args).ok_or("usage: rtd-tg set-profile-photo <path>")?;
    let mut account = connect()?;
    let file = upload_path(&mut account, path)?;
    print_object(&ops::upload_profile_photo(&mut account, file)?);
    Ok(())
}

/// `set-channel-photo <channel> <path>`.
fn set_channel_photo(args: &[String]) -> Result<(), Error> {
    let usage = "usage: rtd-tg set-channel-photo <channel> <path>";
    let target = first_positional(args).ok_or(usage)?;
    let path = positional_at(args, 1).ok_or(usage)?;
    let mut account = connect()?;
    let file = upload_path(&mut account, path)?;
    let channel = match input_peer(&mut account, target)? {
        InputPeer::InputPeerChannel {
            channel_id,
            access_hash,
        } => InputChannel::InputChannel {
            channel_id,
            access_hash,
        },
        _ => return Err("target is not a channel".into()),
    };
    print_object(&ops::edit_channel_photo(&mut account, channel, file)?);
    Ok(())
}

/// `set-chat-photo <chat-id> <path>`.
fn set_chat_photo(args: &[String]) -> Result<(), Error> {
    let usage = "usage: rtd-tg set-chat-photo <chat-id> <path>";
    let chat_id = first_positional(args).ok_or(usage)?.parse::<i64>()?;
    let path = positional_at(args, 1).ok_or(usage)?;
    let mut account = connect()?;
    let file = upload_path(&mut account, path)?;
    print_object(&ops::edit_chat_photo(&mut account, chat_id, file)?);
    Ok(())
}

/// `create-topic <peer> <title> [--emoji ID]`.
fn create_topic(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg create-topic <peer> <title>")?;
    let title = positional_at(args, 1).ok_or("usage: rtd-tg create-topic <peer> <title>")?;
    let emoji = flag(args, "--emoji").and_then(|value| value.parse::<i64>().ok());
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::create_topic(&mut account, peer, title, emoji)?);
    Ok(())
}

/// `rename-topic <peer> <topic-id> <title>`.
fn rename_topic(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg rename-topic <peer> <id> <title>")?;
    let topic_id = positional_at(args, 1)
        .ok_or("usage: rtd-tg rename-topic <peer> <id> <title>")?
        .parse::<i32>()?;
    let title = positional_at(args, 2).ok_or("usage: rtd-tg rename-topic <peer> <id> <title>")?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::edit_topic(
        &mut account,
        peer,
        topic_id,
        Some(title.to_owned()),
        None,
    )?);
    Ok(())
}

/// `close-topic|reopen-topic <peer> <topic-id>`.
fn set_topic_closed(args: &[String], closed: bool) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg close-topic <peer> <id>")?;
    let topic_id = positional_at(args, 1)
        .ok_or("usage: rtd-tg close-topic <peer> <id>")?
        .parse::<i32>()?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::edit_topic(
        &mut account,
        peer,
        topic_id,
        None,
        Some(closed),
    )?);
    Ok(())
}

/// `pin-topic|unpin-topic <peer> <topic-id>`.
fn pin_topic(args: &[String], pinned: bool) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg pin-topic <peer> <id>")?;
    let topic_id = positional_at(args, 1)
        .ok_or("usage: rtd-tg pin-topic <peer> <id>")?
        .parse::<i32>()?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::pin_topic(&mut account, peer, topic_id, pinned)?);
    Ok(())
}

/// `stories [peer]`.
fn stories(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).unwrap_or("me");
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::get_peer_stories(&mut account, peer)?);
    Ok(())
}

/// `archive-stories [peer] [--limit N]`.
fn archive_stories(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).unwrap_or("me");
    let limit = limit(args, 20);
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::get_stories_archive(&mut account, peer, limit)?);
    Ok(())
}

/// `read-stories [peer] [--max-id N]`.
fn read_stories(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).unwrap_or("me");
    let max_id = flag(args, "--max-id")
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(0);
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::read_stories(&mut account, peer, max_id)?);
    Ok(())
}

/// `react-story <peer> <story-id> <emoji>`.
fn react_story(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg react-story <peer> <id> <emoji>")?;
    let story_id = positional_at(args, 1)
        .ok_or("usage: rtd-tg react-story <peer> <id> <emoji>")?
        .parse::<i32>()?;
    let emoticon = positional_at(args, 2).ok_or("usage: rtd-tg react-story <peer> <id> <emoji>")?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::react_story(&mut account, peer, story_id, emoticon)?);
    Ok(())
}

/// `send-story <path> [--caption C] [--period SECONDS]`.
fn send_story(args: &[String]) -> Result<(), Error> {
    let path = first_positional(args).ok_or("usage: rtd-tg send-story <path>")?;
    let caption = flag(args, "--caption").unwrap_or("");
    let period = flag(args, "--period").and_then(|value| value.parse::<i32>().ok());
    let mut account = connect()?;
    let data = std::fs::read(path)?;
    let name = std::path::Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("story");
    let file = account.upload_file(name, &data)?;
    let attributes = vec![DocumentAttribute::DocumentAttributeFilename {
        file_name: name.to_owned(),
    }];
    let media = rtd_client::message::document_media(file, mime_of(name), attributes);
    let privacy = vec![InputPrivacyRule::InputPrivacyValueAllowAll];
    print_object(&ops::send_story(
        &mut account,
        InputPeer::InputPeerSelf,
        media,
        caption,
        period,
        privacy,
    )?);
    Ok(())
}

/// `inline-query <bot> <query>`.
fn inline_query(args: &[String]) -> Result<(), Error> {
    let bot_target = first_positional(args).ok_or("usage: rtd-tg inline-query <bot> <query>")?;
    let query = positional_at(args, 1).ok_or("usage: rtd-tg inline-query <bot> <query>")?;
    let mut account = connect()?;
    let bot = input_user(&mut account, bot_target)?;
    print_object(&ops::inline_query(
        &mut account,
        bot,
        InputPeer::InputPeerSelf,
        query,
    )?);
    Ok(())
}

/// `send-inline <peer> <query-id> <result-id>`.
fn send_inline(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg send-inline <peer> <qid> <rid>")?;
    let query_id = positional_at(args, 1)
        .ok_or("usage: rtd-tg send-inline <peer> <qid> <rid>")?
        .parse::<i64>()?;
    let result_id = positional_at(args, 2).ok_or("usage: rtd-tg send-inline <peer> <qid> <rid>")?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::send_inline_result(
        &mut account,
        peer,
        query_id,
        result_id,
    )?);
    Ok(())
}

/// `callback <peer> <msg-id>`.
fn callback(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args)
        .ok_or("usage: rtd-tg callback <peer> <msg-id> [--index N | --data BASE64 | --list]")?;
    let msg_id = positional_at(args, 1)
        .ok_or("usage: rtd-tg callback <peer> <msg-id> [--index N | --data BASE64 | --list]")?
        .parse::<i32>()?;
    let index = flag(args, "--index")
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(0);
    let explicit = flag(args, "--data").and_then(rtd_client::json::base64_decode);
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;

    if has_flag(args, "--list") {
        let object = ops::get_messages(&mut account, vec![msg_id])?;
        for (position, button) in rtd_agent::records::inline_buttons(&object)
            .iter()
            .enumerate()
        {
            println!(
                "[{position}] {} (data {} bytes, url {})",
                button.text,
                button.data.as_ref().map_or(0, Vec::len),
                button.url.as_deref().unwrap_or("-"),
            );
        }
        return Ok(());
    }

    let data = match explicit {
        Some(data) => Some(data),
        None => {
            let object = ops::get_messages(&mut account, vec![msg_id])?;
            rtd_agent::records::inline_buttons(&object)
                .get(index)
                .and_then(|button| button.data.clone())
        }
    };
    if data.is_none() {
        return Err(
            "no callback data: pass --data, or an --index whose button is a callback".into(),
        );
    }
    print_object(&ops::request_callback_answer(
        &mut account,
        peer,
        msg_id,
        data,
    )?);
    Ok(())
}

/// `business-bots`.
fn business_bots() -> Result<(), Error> {
    let mut account = connect()?;
    print_object(&ops::get_connected_bots(&mut account)?);
    Ok(())
}

/// `quick-replies [--hash H]`.
fn quick_replies(args: &[String]) -> Result<(), Error> {
    let hash = flag(args, "--hash")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(0);
    let mut account = connect()?;
    print_object(&ops::get_quick_replies(&mut account, hash)?);
    Ok(())
}

/// `chat-links`.
fn chat_links() -> Result<(), Error> {
    let mut account = connect()?;
    print_object(&ops::get_business_chat_links(&mut account)?);
    Ok(())
}

/// `resolve-link <slug>`.
fn resolve_link(args: &[String]) -> Result<(), Error> {
    let slug = first_positional(args).ok_or("usage: rtd-tg resolve-link <slug>")?;
    let mut account = connect()?;
    print_object(&ops::resolve_business_chat_link(&mut account, slug)?);
    Ok(())
}

/// `catch-up`.
fn catch_up(_args: &[String]) -> Result<(), Error> {
    let config = Config::from_env();
    let cursor_path = std::path::PathBuf::from(format!("{}.cursor", config.session_path));
    let cursor = rtd_agent::cursor::Cursor::load(&cursor_path);
    let mut account = connect()?;
    let object = ops::get_difference(&mut account, cursor.pts, cursor.qts, cursor.date)?;
    if let Some(next) = rtd_agent::cursor::from_difference(&object) {
        next.save(&cursor_path)?;
    }
    print_object(&object);
    Ok(())
}

/// `export <peer> <path> [--limit N]`.
fn export(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg export <peer> <path>")?;
    let path = positional_at(args, 1).ok_or("usage: rtd-tg export <peer> <path>")?;
    let limit = limit(args, 100);
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    let object = ops::get_history(&mut account, peer, limit)?;
    let json = rtd_client::json::format(&object);
    std::fs::write(path, &json)?;
    println!(
        "{}",
        serde_json::json!({ "path": path, "bytes": json.len() })
    );
    Ok(())
}

/// `discard-call <call-id> <access-hash> <duration> [--busy]`.
fn discard_call(args: &[String]) -> Result<(), Error> {
    let id = positional_at(args, 0)
        .ok_or("usage: rtd-tg discard-call <id> <hash> <duration>")?
        .parse::<i64>()?;
    let access_hash = positional_at(args, 1)
        .ok_or("usage: rtd-tg discard-call <id> <hash> <duration>")?
        .parse::<i64>()?;
    let duration = positional_at(args, 2)
        .ok_or("usage: rtd-tg discard-call <id> <hash> <duration>")?
        .parse::<i32>()?;
    let reason = if has_flag(args, "--busy") {
        PhoneCallDiscardReason::PhoneCallDiscardReasonBusy
    } else {
        PhoneCallDiscardReason::PhoneCallDiscardReasonHangup
    };
    let mut account = connect()?;
    let peer = InputPhoneCall { id, access_hash };
    print_object(&ops::discard_call(
        &mut account,
        peer,
        duration,
        reason,
        false,
    )?);
    Ok(())
}

/// `group-leave <call-id> <access-hash> <source>`.
fn group_leave(args: &[String]) -> Result<(), Error> {
    let id = positional_at(args, 0)
        .ok_or("usage: rtd-tg group-leave <id> <hash> <source>")?
        .parse::<i64>()?;
    let access_hash = positional_at(args, 1)
        .ok_or("usage: rtd-tg group-leave <id> <hash> <source>")?
        .parse::<i64>()?;
    let source = positional_at(args, 2)
        .ok_or("usage: rtd-tg group-leave <id> <hash> <source>")?
        .parse::<i32>()?;
    let mut account = connect()?;
    let call = InputGroupCall::InputGroupCall { id, access_hash };
    print_object(&ops::leave_group_call(&mut account, call, source)?);
    Ok(())
}

/// `group-join <call-id> <access-hash> <params-json> [--muted]`.
fn group_join(args: &[String]) -> Result<(), Error> {
    let id = positional_at(args, 0)
        .ok_or("usage: rtd-tg group-join <id> <hash> <params>")?
        .parse::<i64>()?;
    let access_hash = positional_at(args, 1)
        .ok_or("usage: rtd-tg group-join <id> <hash> <params>")?
        .parse::<i64>()?;
    let params = positional_at(args, 2).ok_or("usage: rtd-tg group-join <id> <hash> <params>")?;
    let mut account = connect()?;
    let call = InputGroupCall::InputGroupCall { id, access_hash };
    print_object(&ops::join_group_call(
        &mut account,
        call,
        InputPeer::InputPeerSelf,
        params,
        has_flag(args, "--muted"),
    )?);
    Ok(())
}

/// `gifts [--hash H]`.
fn gifts(args: &[String]) -> Result<(), Error> {
    let hash = flag(args, "--hash")
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(0);
    let mut account = connect()?;
    print_object(&ops::get_star_gifts(&mut account, hash)?);
    Ok(())
}

/// `gift-options`.
fn gift_options() -> Result<(), Error> {
    let mut account = connect()?;
    print_object(&ops::get_stars_gift_options(&mut account)?);
    Ok(())
}

/// `saved-gifts [peer] [--limit N]`.
fn saved_gifts(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).unwrap_or("me");
    let limit = limit(args, 20);
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::get_saved_star_gifts(&mut account, peer, limit)?);
    Ok(())
}

/// `unique-gift <slug>`.
fn unique_gift(args: &[String]) -> Result<(), Error> {
    let slug = first_positional(args).ok_or("usage: rtd-tg unique-gift <slug>")?;
    let mut account = connect()?;
    print_object(&ops::get_unique_star_gift(&mut account, slug)?);
    Ok(())
}

/// `gift-collections [peer] [--hash H]`.
fn gift_collections(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).unwrap_or("me");
    let hash = flag(args, "--hash")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(0);
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::get_star_gift_collections(&mut account, peer, hash)?);
    Ok(())
}

/// Whether `--human` rendering is enabled.
static HUMAN: AtomicBool = AtomicBool::new(false);

/// Whether `--dry-run` is enabled.
static DRY_RUN: AtomicBool = AtomicBool::new(false);

/// Reports a dry-run action and returns whether to skip the mutation.
fn dry_run(action: &str, detail: serde_json::Value) -> bool {
    if DRY_RUN.load(Ordering::Relaxed) {
        println!(
            "{}",
            serde_json::json!({ "dryRun": true, "action": action, "detail": detail })
        );
        true
    } else {
        false
    }
}

/// Builds a saved-gift reference from a slug or `--msg-id`.
fn saved_gift(args: &[String]) -> Result<InputSavedStarGift, Error> {
    if let Some(msg_id) = flag(args, "--msg-id").and_then(|value| value.parse::<i32>().ok()) {
        return Ok(InputSavedStarGift::InputSavedStarGiftUser { msg_id });
    }
    let slug = first_positional(args).ok_or("gift requires <slug> or --msg-id N")?;
    Ok(InputSavedStarGift::InputSavedStarGiftSlug {
        slug: slug.to_owned(),
    })
}

/// `save-gift <slug> [--unsave]`.
fn save_gift(args: &[String]) -> Result<(), Error> {
    let gift = saved_gift(args)?;
    let mut account = connect()?;
    print_object(&ops::save_star_gift(
        &mut account,
        gift,
        has_flag(args, "--unsave"),
    )?);
    Ok(())
}

/// `convert-gift <slug>`.
fn convert_gift(args: &[String]) -> Result<(), Error> {
    let gift = saved_gift(args)?;
    let mut account = connect()?;
    print_object(&ops::convert_star_gift(&mut account, gift)?);
    Ok(())
}

/// `upgrade-gift <slug> [--keep]`.
fn upgrade_gift(args: &[String]) -> Result<(), Error> {
    let gift = saved_gift(args)?;
    let mut account = connect()?;
    print_object(&ops::upgrade_star_gift(
        &mut account,
        gift,
        has_flag(args, "--keep"),
    )?);
    Ok(())
}

/// `transfer-gift <slug> <to>`.
fn transfer_gift(args: &[String]) -> Result<(), Error> {
    let gift = saved_gift(args)?;
    let to_target = positional_at(args, 1).ok_or("usage: rtd-tg transfer-gift <slug> <to>")?;
    let mut account = connect()?;
    let to = input_peer(&mut account, to_target)?;
    print_object(&ops::transfer_star_gift(&mut account, gift, to)?);
    Ok(())
}

/// `display-gift <slug> [--peer P]`.
fn display_gift(args: &[String]) -> Result<(), Error> {
    let slug = first_positional(args).ok_or("usage: rtd-tg display-gift <slug>")?;
    let peer_target = flag(args, "--peer");
    let mut account = connect()?;
    let peer = match peer_target {
        Some(target) => Some(input_peer(&mut account, target)?),
        None => None,
    };
    print_object(&ops::display_star_gift(&mut account, slug, peer)?);
    Ok(())
}

/// `delete-gift <slug>`.
fn delete_gift(args: &[String]) -> Result<(), Error> {
    let gift = saved_gift(args)?;
    let mut account = connect()?;
    print_object(&ops::delete_star_gift(&mut account, gift)?);
    Ok(())
}

/// `wallet` — read the internal wallet state.
fn wallet() -> Result<(), Error> {
    let mut account = connect()?;
    print_object(&ops::wallet_get_state(&mut account)?);
    Ok(())
}

/// `wallet-tx [--inbound] [--outbound] [--limit N]`.
fn wallet_tx(args: &[String]) -> Result<(), Error> {
    let limit = limit(args, 20);
    let mut account = connect()?;
    print_object(&ops::wallet_get_transactions(
        &mut account,
        has_flag(args, "--inbound"),
        has_flag(args, "--outbound"),
        "",
        limit,
    )?);
    Ok(())
}

/// `send-gram <user> <data-base64>` — send GRAM/TON from the internal wallet.
fn send_gram(args: &[String]) -> Result<(), Error> {
    let usage = "usage: rtd-tg send-gram <user> <data-base64>";
    let target = first_positional(args).ok_or(usage)?;
    let data = rtd_client::json::base64_decode(positional_at(args, 1).ok_or(usage)?)
        .ok_or("data must be base64")?;
    let random_id = flag(args, "--random-id")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or_else(|| now_unix().wrapping_mul(1000));
    let mut account = connect()?;
    let user = input_user(&mut account, target)?;
    print_object(&ops::wallet_send_transfer(
        &mut account,
        user,
        random_id,
        data,
    )?);
    Ok(())
}

/// `check-gift <gift-id>`.
fn check_gift(args: &[String]) -> Result<(), Error> {
    let gift_id = first_positional(args)
        .ok_or("usage: rtd-tg check-gift <gift-id>")?
        .parse::<i64>()?;
    let mut account = connect()?;
    print_object(&ops::check_can_send_gift(&mut account, gift_id)?);
    Ok(())
}

/// `send-gift <peer> <gift-id> [--message M] [--hide-name] [--upgrade]`.
fn send_gift(args: &[String]) -> Result<(), Error> {
    let usage = "usage: rtd-tg send-gift <peer> <gift-id> [--message M] [--hide-name] [--upgrade]";
    let target = first_positional(args).ok_or(usage)?;
    let gift_id = positional_at(args, 1).ok_or(usage)?.parse::<i64>()?;
    let message = flag(args, "--message");
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::send_star_gift(
        &mut account,
        peer,
        gift_id,
        message,
        has_flag(args, "--hide-name"),
        has_flag(args, "--upgrade"),
    )?);
    Ok(())
}

/// `send-gift-resale <slug> <to> [--message M] [--ton] [--show-name]`.
fn send_gift_resale(args: &[String]) -> Result<(), Error> {
    let usage = "usage: rtd-tg send-gift-resale <slug> <to> [--message M] [--ton] [--show-name]";
    let slug = first_positional(args).ok_or(usage)?;
    let to_target = positional_at(args, 1).ok_or(usage)?;
    let message = flag(args, "--message");
    let mut account = connect()?;
    let to = input_peer(&mut account, to_target)?;
    print_object(&ops::send_star_gift_resale(
        &mut account,
        slug,
        to,
        message,
        has_flag(args, "--ton"),
        has_flag(args, "--show-name"),
    )?);
    Ok(())
}

/// `invoke '<{"@type":...,"body":...}>'`.
fn invoke(args: &[String]) -> Result<(), Error> {
    let text = first_positional(args).ok_or("usage: rtd-tg invoke '<method-json>'")?;
    let value = rtd_client::json::parse(text)?;
    let method = rtd_client::json::decode_method(&value)?;
    let mut account = connect()?;
    print_object(&ops::invoke_any(&mut account, method)?);
    Ok(())
}

/// `call <method> [params-json]` — invoke any method from named JSON.
fn call(args: &[String]) -> Result<(), Error> {
    let name = first_positional(args).ok_or("usage: rtd-tg call <method> ['<params-json>']")?;
    let params = positional_at(args, 1).unwrap_or("{}");
    let params: serde_json::Value = serde_json::from_str(params)?;
    let serde_json::Value::Object(mut map) = params else {
        return Err("params must be a JSON object".into());
    };
    map.insert(
        rtd_json::TYPE_FIELD.to_owned(),
        serde_json::Value::String(name.to_owned()),
    );
    let method = rtd_json::decode_method(&serde_json::Value::Object(map))
        .map_err(|error| error.to_string())?;
    let mut account = connect()?;
    let result = account.invoke_raw(method)?;
    print_result(&result)
}

/// Prints an invoke result as pretty named JSON (objects, and bare vectors as
/// a JSON array).
fn print_result(result: &rtd_client::InvokeResult) -> Result<(), Error> {
    let value = match result {
        rtd_client::InvokeResult::Object(object) => {
            rtd_json::encode_object(object).map_err(|error| error.to_string())?
        }
        rtd_client::InvokeResult::Vector(items) => {
            let mut values = Vec::with_capacity(items.len());
            for object in items {
                values.push(rtd_json::encode_object(object).map_err(|error| error.to_string())?);
            }
            serde_json::Value::Array(values)
        }
    };
    println!("{}", serde_json::to_string_pretty(&value)?);
    Ok(())
}

/// `methods <query> [--limit N]` — search Telegram API methods offline.
fn methods(args: &[String]) -> Result<(), Error> {
    let query = first_positional(args).unwrap_or("");
    let limit = flag(args, "--limit")
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(40);
    let list = rtd_json::search_methods(query, limit);
    println!("{}", serde_json::to_string_pretty(&list)?);
    Ok(())
}

/// `describe <name>` — describe a method or constructor offline.
fn describe(args: &[String]) -> Result<(), Error> {
    let name = first_positional(args).ok_or("usage: rtd-tg describe <name>")?;
    let value =
        rtd_json::describe(name).ok_or_else(|| format!("unknown method or type {name:?}"))?;
    println!("{}", serde_json::to_string_pretty(&value)?);
    Ok(())
}

/// Resolves a notification target (`users`/`chats`/`broadcasts` or a peer).
fn notify_input_peer(account: &mut Account, target: &str) -> Result<InputNotifyPeer, Error> {
    match target {
        "users" | "@users" => Ok(InputNotifyPeer::InputNotifyUsers),
        "chats" | "@chats" => Ok(InputNotifyPeer::InputNotifyChats),
        "broadcasts" | "@broadcasts" => Ok(InputNotifyPeer::InputNotifyBroadcasts),
        _ => Ok(InputNotifyPeer::InputNotifyPeer {
            peer: std::boxed::Box::new(input_peer(account, target)?),
        }),
    }
}

/// `notify <peer>` — read a peer's notification settings.
fn notify(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg notify <peer>")?;
    let mut account = connect()?;
    let peer = notify_input_peer(&mut account, target)?;
    print_object(&ops::get_notify_settings(&mut account, peer)?);
    Ok(())
}

/// `mute <peer> [--until TS]` — mute a peer.
fn mute(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg mute <peer> [--until TS]")?;
    let until = flag(args, "--until")
        .map(str::parse::<i32>)
        .transpose()?
        .unwrap_or(i32::MAX);
    let mut account = connect()?;
    let peer = notify_input_peer(&mut account, target)?;
    print_object(&ops::set_notify_mute(&mut account, peer, until, true)?);
    Ok(())
}

/// `unmute <peer>` — unmute a peer.
fn unmute(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg unmute <peer>")?;
    let mut account = connect()?;
    let peer = notify_input_peer(&mut account, target)?;
    print_object(&ops::set_notify_mute(&mut account, peer, 0, false)?);
    Ok(())
}

/// `full-user <peer>` — read a user's full profile.
fn full_user(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg full-user <peer>")?;
    let mut account = connect()?;
    let user = input_user(&mut account, target)?;
    print_object(&ops::get_full_user(&mut account, user)?);
    Ok(())
}

/// `stats <channel> [--dark]` / `mg-stats <channel> [--dark]` — read stats.
fn stats(args: &[String], megagroup: bool) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg stats <channel> [--dark]")?;
    let dark = has_flag(args, "--dark");
    let mut account = connect()?;
    let channel = match input_peer(&mut account, target)? {
        InputPeer::InputPeerChannel {
            channel_id,
            access_hash,
        } => InputChannel::InputChannel {
            channel_id,
            access_hash,
        },
        _ => return Err("target is not a channel".into()),
    };
    let object = if megagroup {
        ops::get_megagroup_stats(&mut account, channel, dark)?
    } else {
        ops::get_broadcast_stats(&mut account, channel, dark)?
    };
    print_object(&object);
    Ok(())
}

/// Builds invite options from CLI flags.
fn invite_options_from(args: &[String]) -> ops::InviteOptions {
    ops::InviteOptions {
        request_needed: has_flag(args, "--request"),
        revoke: has_flag(args, "--revoke"),
        expire_date: flag(args, "--expire").and_then(|value| value.parse::<i32>().ok()),
        usage_limit: flag(args, "--usage").and_then(|value| value.parse::<i32>().ok()),
        title: flag(args, "--title").map(str::to_owned),
    }
}

/// `create-invite <peer> [--request] [--expire TS] [--usage N] [--title T] [--revoke]`.
fn create_invite(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args)
        .ok_or("usage: rtd-tg create-invite <peer> [--request] [--expire TS] [--usage N]")?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::export_invite(
        &mut account,
        peer,
        invite_options_from(args),
    )?);
    Ok(())
}

/// `invites <peer> [--revoked] [--limit N]`.
fn invites(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg invites <peer> [--revoked]")?;
    let revoked = has_flag(args, "--revoked");
    let limit = flag(args, "--limit")
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(50);
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::list_invites(&mut account, peer, revoked, limit)?);
    Ok(())
}

/// `invite <peer> <link>`.
fn invite(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg invite <peer> <link>")?;
    let link = positional_at(args, 1).ok_or("usage: rtd-tg invite <peer> <link>")?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::get_invite(&mut account, peer, link)?);
    Ok(())
}

/// `edit-invite <peer> <link> [--request] [--expire TS] [--usage N] [--title T] [--revoke]`.
fn edit_invite(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg edit-invite <peer> <link>")?;
    let link = positional_at(args, 1).ok_or("usage: rtd-tg edit-invite <peer> <link>")?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::edit_invite(
        &mut account,
        peer,
        link,
        invite_options_from(args),
    )?);
    Ok(())
}

/// `revoke-invite <peer> <link>`.
fn revoke_invite(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg revoke-invite <peer> <link>")?;
    let link = positional_at(args, 1).ok_or("usage: rtd-tg revoke-invite <peer> <link>")?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::delete_invite(&mut account, peer, link)?);
    Ok(())
}

/// `join-invite <hash>`.
fn join_invite(args: &[String]) -> Result<(), Error> {
    let hash = first_positional(args).ok_or("usage: rtd-tg join-invite <hash>")?;
    let mut account = connect()?;
    print_object(&ops::import_invite(&mut account, hash)?);
    Ok(())
}

/// `check-invite <hash>`.
fn check_invite(args: &[String]) -> Result<(), Error> {
    let hash = first_positional(args).ok_or("usage: rtd-tg check-invite <hash>")?;
    let mut account = connect()?;
    print_object(&ops::check_invite(&mut account, hash)?);
    Ok(())
}

/// `invite-importers <peer> [--link L] [--requested] [--limit N]`.
fn invite_importers(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg invite-importers <peer>")?;
    let requested = has_flag(args, "--requested");
    let limit = flag(args, "--limit")
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(50);
    let link = flag(args, "--link").map(str::to_owned);
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::get_invite_importers(
        &mut account,
        peer,
        link,
        requested,
        limit,
    )?);
    Ok(())
}

/// `join-request <peer> <user> [--approve]`.
fn join_request(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg join-request <peer> <user>")?;
    let user_target = positional_at(args, 1).ok_or("usage: rtd-tg join-request <peer> <user>")?;
    let approved = has_flag(args, "--approve");
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    let user = input_user(&mut account, user_target)?;
    print_object(&ops::hide_join_request(&mut account, peer, user, approved)?);
    Ok(())
}

/// `join-requests-hide <peer> [--link L] [--approve]`.
fn join_requests_hide(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg join-requests-hide <peer>")?;
    let approved = has_flag(args, "--approve");
    let link = flag(args, "--link").map(str::to_owned);
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::hide_all_join_requests(
        &mut account,
        peer,
        link,
        approved,
    )?);
    Ok(())
}

/// `scheduled <peer> [--hash H]`.
fn scheduled(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg scheduled <peer>")?;
    let hash = flag(args, "--hash")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(0);
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::get_scheduled_history(&mut account, peer, hash)?);
    Ok(())
}

/// `scheduled-ids <peer> <id>...`.
fn scheduled_ids(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg scheduled-ids <peer> <id>...")?;
    let ids = id_list(args, 1)?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::get_scheduled_messages(&mut account, peer, ids)?);
    Ok(())
}

/// `send-scheduled <peer> <id>...`.
fn send_scheduled(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg send-scheduled <peer> <id>...")?;
    let ids = id_list(args, 1)?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::send_scheduled_messages(&mut account, peer, ids)?);
    Ok(())
}

/// `delete-scheduled <peer> <id>...`.
fn delete_scheduled(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg delete-scheduled <peer> <id>...")?;
    let ids = id_list(args, 1)?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::delete_scheduled_messages(&mut account, peer, ids)?);
    Ok(())
}

/// Returns the non-flag positionals from `start` as owned strings.
fn positionals_from(args: &[String], start: usize) -> Vec<String> {
    args.iter()
        .filter(|arg| !arg.starts_with("--"))
        .skip(start)
        .map(String::clone)
        .collect()
}

/// `send-poll <peer> <question> <answer>... [--multiple] [--quiz] [--public]`.
fn send_poll(args: &[String]) -> Result<(), Error> {
    let usage = "usage: rtd-tg send-poll <peer> <question> <answer>...";
    let target = first_positional(args).ok_or(usage)?;
    let question = positional_at(args, 1).ok_or(usage)?;
    let answers_owned = positionals_from(args, 2);
    let answers: Vec<&str> = answers_owned.iter().map(String::as_str).collect();
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::send_poll(
        &mut account,
        peer,
        question,
        answers,
        has_flag(args, "--multiple"),
        has_flag(args, "--quiz"),
        has_flag(args, "--public"),
    )?);
    Ok(())
}

/// `send-geo <peer> <lat> <long>`.
fn send_geo(args: &[String]) -> Result<(), Error> {
    let usage = "usage: rtd-tg send-geo <peer> <lat> <long>";
    let target = first_positional(args).ok_or(usage)?;
    let lat = positional_at(args, 1).ok_or(usage)?.parse::<f64>()?;
    let long = positional_at(args, 2).ok_or(usage)?.parse::<f64>()?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::send_geo(&mut account, peer, lat, long)?);
    Ok(())
}

/// `send-venue <peer> <lat> <long> <title> <address>`.
fn send_venue(args: &[String]) -> Result<(), Error> {
    let usage = "usage: rtd-tg send-venue <peer> <lat> <long> <title> <address>";
    let target = first_positional(args).ok_or(usage)?;
    let lat = positional_at(args, 1).ok_or(usage)?.parse::<f64>()?;
    let long = positional_at(args, 2).ok_or(usage)?.parse::<f64>()?;
    let title = positional_at(args, 3).ok_or(usage)?;
    let address = positional_at(args, 4).ok_or(usage)?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::send_venue(
        &mut account,
        peer,
        lat,
        long,
        title,
        address,
    )?);
    Ok(())
}

/// `send-contact <peer> <phone> <first> [last]`.
fn send_contact(args: &[String]) -> Result<(), Error> {
    let usage = "usage: rtd-tg send-contact <peer> <phone> <first> [last]";
    let target = first_positional(args).ok_or(usage)?;
    let phone = positional_at(args, 1).ok_or(usage)?;
    let first = positional_at(args, 2).ok_or(usage)?;
    let last = positional_at(args, 3).unwrap_or("");
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::send_contact(&mut account, peer, phone, first, last)?);
    Ok(())
}

/// `send-url <peer> <url> [--document] [--caption C]`.
fn send_url(args: &[String]) -> Result<(), Error> {
    let usage = "usage: rtd-tg send-url <peer> <url> [--document]";
    let target = first_positional(args).ok_or(usage)?;
    let url = positional_at(args, 1).ok_or(usage)?;
    let caption = flag(args, "--caption").unwrap_or("");
    let as_document = has_flag(args, "--document");
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::send_url(
        &mut account,
        peer,
        url,
        as_document,
        caption,
    )?);
    Ok(())
}

/// `web-view <peer> <bot> [--url U] [--start S]`.
fn web_view(args: &[String]) -> Result<(), Error> {
    let usage = "usage: rtd-tg web-view <peer> <bot> [--url U] [--start S]";
    let target = first_positional(args).ok_or(usage)?;
    let bot_target = positional_at(args, 1).ok_or(usage)?;
    let url = flag(args, "--url").map(str::to_owned);
    let start = flag(args, "--start").map(str::to_owned);
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    let bot = input_user(&mut account, bot_target)?;
    print_object(&ops::open_web_view(&mut account, peer, bot, url, start)?);
    Ok(())
}

/// `simple-web-view <bot> [--url U] [--start S]`.
fn simple_web_view(args: &[String]) -> Result<(), Error> {
    let usage = "usage: rtd-tg simple-web-view <bot> [--url U] [--start S]";
    let bot_target = first_positional(args).ok_or(usage)?;
    let url = flag(args, "--url").map(str::to_owned);
    let start = flag(args, "--start").map(str::to_owned);
    let mut account = connect()?;
    let bot = input_user(&mut account, bot_target)?;
    print_object(&ops::request_simple_web_view(
        &mut account,
        bot,
        url,
        start,
    )?);
    Ok(())
}

/// `prolong-web-view <peer> <bot> <query-id>`.
fn prolong_web_view(args: &[String]) -> Result<(), Error> {
    let usage = "usage: rtd-tg prolong-web-view <peer> <bot> <query-id>";
    let target = first_positional(args).ok_or(usage)?;
    let bot_target = positional_at(args, 1).ok_or(usage)?;
    let query_id = positional_at(args, 2).ok_or(usage)?.parse::<i64>()?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    let bot = input_user(&mut account, bot_target)?;
    print_object(&ops::prolong_web_view(&mut account, peer, bot, query_id)?);
    Ok(())
}

/// Parses a `start,end;start,end` weekly-open spec into minute pairs.
fn parse_weekly(spec: &str) -> Result<Vec<(i32, i32)>, Error> {
    let mut out = Vec::new();
    for pair in spec.split(';').filter(|entry| !entry.trim().is_empty()) {
        let (start, end) = pair
            .split_once(',')
            .ok_or("weekly entries must be start,end")?;
        out.push((start.trim().parse::<i32>()?, end.trim().parse::<i32>()?));
    }
    Ok(out)
}

/// `business-intro [--title T --description D] [--clear]`.
fn business_intro(args: &[String]) -> Result<(), Error> {
    let clear = has_flag(args, "--clear");
    let (title, description) = if clear {
        (None, None)
    } else {
        (
            Some(require(args, "--title")?),
            Some(require(args, "--description")?),
        )
    };
    let mut account = connect()?;
    print_object(&ops::update_business_intro(
        &mut account,
        title,
        description,
    )?);
    Ok(())
}

/// `business-location <lat> <long> [--address A]`.
fn business_location(args: &[String]) -> Result<(), Error> {
    let usage = "usage: rtd-tg business-location <lat> <long> [--address A]";
    let lat = first_positional(args).ok_or(usage)?.parse::<f64>()?;
    let long = positional_at(args, 1).ok_or(usage)?.parse::<f64>()?;
    let address = flag(args, "--address");
    let mut account = connect()?;
    print_object(&ops::update_business_location(
        &mut account,
        lat,
        long,
        address,
    )?);
    Ok(())
}

/// `business-hours --timezone T [--weekly "s,e;s,e"] [--clear]`.
fn business_hours(args: &[String]) -> Result<(), Error> {
    let clear = has_flag(args, "--clear");
    let timezone = flag(args, "--timezone").unwrap_or("");
    let weekly = match flag(args, "--weekly") {
        Some(spec) => parse_weekly(spec)?,
        None => Vec::new(),
    };
    let mut account = connect()?;
    print_object(&ops::update_business_work_hours(
        &mut account,
        clear,
        timezone,
        weekly,
    )?);
    Ok(())
}

/// `business-greeting <shortcut-id> <no-activity-days> [--clear]`.
fn business_greeting(args: &[String]) -> Result<(), Error> {
    let clear = has_flag(args, "--clear");
    let (shortcut_id, no_activity_days) = if clear {
        (0, 0)
    } else {
        (
            first_positional(args)
                .ok_or("usage: rtd-tg business-greeting <shortcut-id> <no-activity-days>")?
                .parse::<i32>()?,
            positional_at(args, 1)
                .ok_or("usage: rtd-tg business-greeting <shortcut-id> <no-activity-days>")?
                .parse::<i32>()?,
        )
    };
    let mut account = connect()?;
    print_object(&ops::update_business_greeting(
        &mut account,
        clear,
        shortcut_id,
        no_activity_days,
    )?);
    Ok(())
}

/// `business-away <shortcut-id> [--offline-only] [--clear]`.
fn business_away(args: &[String]) -> Result<(), Error> {
    let clear = has_flag(args, "--clear");
    let offline_only = has_flag(args, "--offline-only");
    let shortcut_id = if clear {
        0
    } else {
        first_positional(args)
            .ok_or("usage: rtd-tg business-away <shortcut-id> [--offline-only]")?
            .parse::<i32>()?
    };
    let mut account = connect()?;
    print_object(&ops::update_business_away(
        &mut account,
        clear,
        shortcut_id,
        offline_only,
    )?);
    Ok(())
}

/// `send-game <peer> <bot> <short-name>`.
fn send_game(args: &[String]) -> Result<(), Error> {
    let usage = "usage: rtd-tg send-game <peer> <bot> <short-name>";
    let target = first_positional(args).ok_or(usage)?;
    let bot_target = positional_at(args, 1).ok_or(usage)?;
    let short_name = positional_at(args, 2).ok_or(usage)?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    let bot = input_user(&mut account, bot_target)?;
    print_object(&ops::send_game(&mut account, peer, bot, short_name)?);
    Ok(())
}

/// `app-web-view <peer> <bot> <short-name> [--start S]`.
fn app_web_view(args: &[String]) -> Result<(), Error> {
    let usage = "usage: rtd-tg app-web-view <peer> <bot> <short-name> [--start S]";
    let target = first_positional(args).ok_or(usage)?;
    let bot_target = positional_at(args, 1).ok_or(usage)?;
    let short_name = positional_at(args, 2).ok_or(usage)?;
    let start = flag(args, "--start").map(str::to_owned);
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    let bot = input_user(&mut account, bot_target)?;
    print_object(&ops::open_app_web_view(
        &mut account,
        peer,
        bot,
        short_name,
        start,
    )?);
    Ok(())
}

/// `chat-about <peer> <about>`.
fn chat_about(args: &[String]) -> Result<(), Error> {
    let usage = "usage: rtd-tg chat-about <peer> <about>";
    let target = first_positional(args).ok_or(usage)?;
    let about = positional_at(args, 1).ok_or(usage)?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::edit_chat_about(&mut account, peer, about)?);
    Ok(())
}

/// `password` — read the 2FA password state.
fn password() -> Result<(), Error> {
    let mut account = connect()?;
    print_object(&ops::get_password(&mut account)?);
    Ok(())
}

/// `password-settings` — read the 2FA password settings (current password from
/// `RTD_AGENT_2FA`).
fn password_settings() -> Result<(), Error> {
    let current = std::env::var("RTD_AGENT_2FA").unwrap_or_default();
    let mut account = connect()?;
    print_object(&ops::get_password_settings(&mut account, &current)?);
    Ok(())
}

/// `set-password --new NEW [--hint H]` — enable or change the 2FA password.
fn set_password(args: &[String]) -> Result<(), Error> {
    let new_password = require(args, "--new")?;
    let hint = flag(args, "--hint");
    let current = std::env::var("RTD_AGENT_2FA").unwrap_or_default();
    let mut account = connect()?;
    print_object(&ops::set_password(
        &mut account,
        &current,
        new_password,
        hint,
    )?);
    Ok(())
}

/// `remove-password` — remove the 2FA password.
fn remove_password() -> Result<(), Error> {
    let current = std::env::var("RTD_AGENT_2FA").unwrap_or_default();
    let mut account = connect()?;
    print_object(&ops::remove_password(&mut account, &current)?);
    Ok(())
}

/// `app-config [--hash H]`.
fn app_config(args: &[String]) -> Result<(), Error> {
    let hash = flag(args, "--hash")
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(0);
    let mut account = connect()?;
    print_object(&ops::get_app_config(&mut account, hash)?);
    Ok(())
}

/// `nearest-dc`.
fn nearest_dc() -> Result<(), Error> {
    let mut account = connect()?;
    print_object(&ops::get_nearest_dc(&mut account)?);
    Ok(())
}

/// `cdn-config`.
fn cdn_config() -> Result<(), Error> {
    let mut account = connect()?;
    print_object(&ops::get_cdn_config(&mut account)?);
    Ok(())
}

/// `pinned-dialogs [--folder N]`.
fn pinned_dialogs(args: &[String]) -> Result<(), Error> {
    let folder_id = flag(args, "--folder")
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(0);
    let mut account = connect()?;
    print_object(&ops::get_pinned_dialogs(&mut account, folder_id)?);
    Ok(())
}

/// `full-channel <channel>`.
fn full_channel(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg full-channel <channel>")?;
    let mut account = connect()?;
    let channel = match input_peer(&mut account, target)? {
        InputPeer::InputPeerChannel {
            channel_id,
            access_hash,
        } => InputChannel::InputChannel {
            channel_id,
            access_hash,
        },
        _ => return Err("target is not a channel".into()),
    };
    print_object(&ops::get_full_channel(&mut account, channel)?);
    Ok(())
}

/// `full-chat <chat-id>`.
fn full_chat(args: &[String]) -> Result<(), Error> {
    let chat_id = first_positional(args)
        .ok_or("usage: rtd-tg full-chat <chat-id>")?
        .parse::<i64>()?;
    let mut account = connect()?;
    print_object(&ops::get_full_chat(&mut account, chat_id)?);
    Ok(())
}

/// `edit-data <peer> <msg-id>`.
fn edit_data(args: &[String]) -> Result<(), Error> {
    let usage = "usage: rtd-tg edit-data <peer> <msg-id>";
    let target = first_positional(args).ok_or(usage)?;
    let id = positional_at(args, 1).ok_or(usage)?.parse::<i32>()?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::get_message_edit_data(&mut account, peer, id)?);
    Ok(())
}

/// `user-photos <peer> [--offset N] [--limit N]`.
fn user_photos(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg user-photos <peer>")?;
    let offset = flag(args, "--offset")
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(0);
    let limit = flag(args, "--limit")
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(100);
    let mut account = connect()?;
    let user = input_user(&mut account, target)?;
    print_object(&ops::get_user_photos(&mut account, user, offset, 0, limit)?);
    Ok(())
}

/// `peer-dialogs <peer>...`.
fn peer_dialogs(args: &[String]) -> Result<(), Error> {
    let mut account = connect()?;
    let mut peers = Vec::new();
    for target in args.iter().filter(|arg| !arg.starts_with("--")) {
        peers.push(input_peer(&mut account, target)?);
    }
    print_object(&ops::get_peer_dialogs(&mut account, peers)?);
    Ok(())
}

/// `sticker-set <short-name> [--hash H]`.
fn sticker_set(args: &[String]) -> Result<(), Error> {
    let short_name =
        first_positional(args).ok_or("usage: rtd-tg sticker-set <short-name> [--hash H]")?;
    let hash = flag(args, "--hash")
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(0);
    let mut account = connect()?;
    let set = InputStickerSet::InputStickerSetShortName {
        short_name: short_name.to_owned(),
    };
    print_object(&ops::get_sticker_set(&mut account, set, hash)?);
    Ok(())
}

/// `sticker-set-id <id> <access-hash> [--hash H]`.
fn sticker_set_id(args: &[String]) -> Result<(), Error> {
    let usage = "usage: rtd-tg sticker-set-id <id> <access-hash> [--hash H]";
    let id = first_positional(args).ok_or(usage)?.parse::<i64>()?;
    let access_hash = positional_at(args, 1).ok_or(usage)?.parse::<i64>()?;
    let hash = flag(args, "--hash")
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(0);
    let mut account = connect()?;
    let set = InputStickerSet::InputStickerSetID { id, access_hash };
    print_object(&ops::get_sticker_set(&mut account, set, hash)?);
    Ok(())
}

/// `all-stickers [--hash H]`.
fn all_stickers(args: &[String]) -> Result<(), Error> {
    let hash = flag(args, "--hash")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(0);
    let mut account = connect()?;
    print_object(&ops::get_all_stickers(&mut account, hash)?);
    Ok(())
}

/// `search-stickers <query> [--hash H]`.
fn search_stickers(args: &[String]) -> Result<(), Error> {
    let query = first_positional(args).ok_or("usage: rtd-tg search-stickers <query>")?;
    let hash = flag(args, "--hash")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(0);
    let mut account = connect()?;
    print_object(&ops::search_sticker_sets(&mut account, query, hash)?);
    Ok(())
}

/// `transcribe <peer> <msg-id>`.
fn transcribe(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg transcribe <peer> <msg-id>")?;
    let msg_id = positional_at(args, 1)
        .ok_or("usage: rtd-tg transcribe <peer> <msg-id>")?
        .parse::<i32>()?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::transcribe_audio(&mut account, peer, msg_id)?);
    Ok(())
}

/// `poll-results <peer> <msg-id> [--hash H]`.
fn poll_results(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg poll-results <peer> <msg-id>")?;
    let msg_id = positional_at(args, 1)
        .ok_or("usage: rtd-tg poll-results <peer> <msg-id>")?
        .parse::<i32>()?;
    let poll_hash = flag(args, "--hash")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(0);
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::get_poll_results(
        &mut account,
        peer,
        msg_id,
        poll_hash,
    )?);
    Ok(())
}

/// `unread-reactions <peer> [--limit N]`.
fn unread_reactions(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg unread-reactions <peer>")?;
    let limit = limit(args, 20);
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::get_unread_reactions(&mut account, peer, limit)?);
    Ok(())
}

/// `read-reactions <peer>`.
fn read_reactions(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg read-reactions <peer>")?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::read_reactions(&mut account, peer)?);
    Ok(())
}

/// `reactions <peer> <msg-id> [--limit N]`.
fn reactions(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg reactions <peer> <msg-id>")?;
    let id = positional_at(args, 1)
        .ok_or("usage: rtd-tg reactions <peer> <msg-id>")?
        .parse::<i32>()?;
    let limit = limit(args, 20);
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::get_message_reactions_list(
        &mut account,
        peer,
        id,
        limit,
    )?);
    Ok(())
}

/// `stars [peer]`.
fn stars(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).unwrap_or("me");
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::get_stars_status(&mut account, peer)?);
    Ok(())
}

/// `stars-tx [peer] [--limit N]`.
fn stars_tx(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).unwrap_or("me");
    let limit = limit(args, 20);
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::get_stars_transactions(&mut account, peer, limit)?);
    Ok(())
}

/// `revenue [peer]`.
fn revenue(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).unwrap_or("me");
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::get_stars_revenue_stats(&mut account, peer)?);
    Ok(())
}

/// `story-views [peer] <story-id>...`.
fn story_views(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).unwrap_or("me");
    let ids = id_list(args, 1)?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::get_stories_views(&mut account, peer, ids)?);
    Ok(())
}

/// `boost-status <channel>`.
fn boost_status(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg boost-status <channel>")?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::get_boosts_status(&mut account, peer)?);
    Ok(())
}

/// `boosts <channel> [--limit N]`.
fn boosts(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg boosts <channel>")?;
    let limit = limit(args, 20);
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::get_boosts_list(&mut account, peer, limit)?);
    Ok(())
}

/// `my-boosts`.
fn my_boosts() -> Result<(), Error> {
    let mut account = connect()?;
    print_object(&ops::get_my_boosts(&mut account)?);
    Ok(())
}

/// `boost <channel>`.
fn boost(args: &[String]) -> Result<(), Error> {
    let target = first_positional(args).ok_or("usage: rtd-tg boost <channel>")?;
    let mut account = connect()?;
    let peer = input_peer(&mut account, target)?;
    print_object(&ops::apply_boost(&mut account, peer, None)?);
    Ok(())
}

/// `bot-commands`.
fn bot_commands() -> Result<(), Error> {
    let mut account = connect()?;
    print_object(&ops::get_bot_commands(&mut account)?);
    Ok(())
}

/// Prints an object as JSON (pretty-printed when `--human` is set).
fn print_object(object: &rtd_tg::Object) {
    let json = rtd_client::json::format(object);
    if HUMAN.load(Ordering::Relaxed) {
        match serde_json::from_str::<serde_json::Value>(&json) {
            Ok(value) => println!(
                "{}",
                serde_json::to_string_pretty(&value).unwrap_or_else(|_| json.clone())
            ),
            Err(_) => println!("{json}"),
        }
    } else {
        println!("{json}");
    }
}

/// Parses a privacy key name.
fn privacy_key(name: &str) -> Option<InputPrivacyKey> {
    Some(match name {
        "status" => InputPrivacyKey::InputPrivacyKeyStatusTimestamp,
        "profile_photo" => InputPrivacyKey::InputPrivacyKeyProfilePhoto,
        "phone_number" => InputPrivacyKey::InputPrivacyKeyPhoneNumber,
        "call" => InputPrivacyKey::InputPrivacyKeyPhoneCall,
        "forwards" => InputPrivacyKey::InputPrivacyKeyForwards,
        "chat_invite" => InputPrivacyKey::InputPrivacyKeyChatInvite,
        "voice_messages" => InputPrivacyKey::InputPrivacyKeyVoiceMessages,
        "about" => InputPrivacyKey::InputPrivacyKeyAbout,
        "added_by_phone" => InputPrivacyKey::InputPrivacyKeyAddedByPhone,
        _ => return None,
    })
}

/// Returns the first non-flag positional argument.
fn first_positional(args: &[String]) -> Option<&str> {
    positional_at(args, 0)
}

/// Returns the `index`-th non-flag positional argument.
fn positional_at(args: &[String], index: usize) -> Option<&str> {
    args.iter()
        .filter(|arg| !arg.starts_with("--"))
        .nth(index)
        .map(String::as_str)
}

/// Parses the non-flag arguments from `start` as a list of ids.
fn id_list(args: &[String], start: usize) -> Result<Vec<i32>, Error> {
    args.iter()
        .filter(|arg| !arg.starts_with("--"))
        .skip(start)
        .map(|arg| arg.parse::<i32>().map_err(Into::into))
        .collect()
}

/// Returns the value of `--name`, if present.
fn flag<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter()
        .position(|arg| arg == name)
        .and_then(|index| args.get(index + 1))
        .map(String::as_str)
}

/// Reports whether the boolean flag `--name` is present.
fn has_flag(args: &[String], name: &str) -> bool {
    args.iter().any(|arg| arg == name)
}

/// Returns the value of `--name`, or an error when it is missing.
fn require<'a>(args: &'a [String], name: &str) -> Result<&'a str, Error> {
    flag(args, name).ok_or_else(|| format!("missing {name}").into())
}

/// Returns the `--limit` value, or `default`.
fn limit(args: &[String], default: i32) -> i32 {
    flag(args, "--limit")
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

fn print_help() {
    println!(
        "rtd-tg {} - non-GUI Telegram client",
        env!("CARGO_PKG_VERSION")
    );
    println!();
    println!("Usage: rtd-tg <command>");
    println!();
    println!("Auth:");
    println!("  login sendcode --phone P        Send a login code");
    println!("  login code --phone P --hash H --code C [--password PW]");
    println!("  login bot --token T             Authorize a bot");
    println!("  login qr                        Authorize by scanning a QR code");
    println!("  login import-telethon --session STR | import-tdata <dir> [--passcode P]");
    println!("  me / logout                     Show self / log out");
    println!("  sessions [revoke --hash H]      List or terminate authorizations");
    println!("  privacy get --key K             Read a privacy setting");
    println!();
    println!("Read:");
    println!("  resolve <peer>                  Resolve a peer");
    println!("  dialogs [--limit N]             List dialogs");
    println!("  history <peer> [--topic ID] [--limit N]");
    println!("  records <peer> [--topic ID] [--all] [--limit N]  Curated records (+attachments)");
    println!("  message-link <link>             Fetch a private-post link's message");
    println!("  topics <peer> [--json] [--limit N]  List forum topics (curated with --json)");
    println!("  search <peer> <query> [--limit N]");
    println!("  search-global <query> [--limit N]");
    println!("  mentions <peer> [--limit N]");
    println!("  unread-summary [--limit N]      Summarize unread dialogs");
    println!();
    println!("Write:");
    println!("  send <peer> <text> [--topic ID] [--reply ID] [--schedule TS] [--silent]");
    println!(
        "  send-rich <peer> [--markdown T | --html T | --markdown-file PATH] [--no-split] [--limit N]"
    );
    println!("  dice <peer> <emoji>             Send a dice");
    println!("  edit <peer> <id> <text>         Edit a message");
    println!("  delete <id>... [--revoke]       Delete messages");
    println!("  forward <from> <to> <id>...     Forward messages");
    println!("  react <peer> <msg-id> <emoji>   React to a message");
    println!("  read <peer> [--max-id N]        Mark history read");
    println!("  typing <peer> [--action typing|cancel]");
    println!("  draft <peer> <text>             Save a draft");
    println!("  pin|unpin <peer> <id>           Pin or unpin a message");
    println!("  send-file <peer> <path> [--caption C]");
    println!("  download-media <msg-id> <path>");
    println!();
    println!("Chats:");
    println!("  join <channel> / leave <channel>");
    println!("  create-group <title> <user>...   Create a basic group");
    println!("  create-channel <title> [--about A] [--broadcast|--megagroup|--forum]");
    println!("  participants <channel> [--offset N] [--limit N]");
    println!("  admin-log <channel> [--max-id A] [--min-id B] [--limit N]");
    println!("  kick|unban <channel> <user>      Ban or unban a member");
    println!("  promote <channel> <user> [--rank R]");
    println!("  slow-mode <channel> <seconds>");
    println!("  forum <channel> on|off");
    println!("  delete-history <peer> [--revoke]");
    println!("  archive|unarchive <peer>");
    println!();
    println!("Contacts:");
    println!("  contacts [--hash H]");
    println!("  search-contacts <query> [--limit N]");
    println!("  add-contact <user> [--first F] [--last L] [--phone P]");
    println!("  delete-contact <user>...");
    println!("  block|unblock <peer>");
    println!("  common-chats <user> [--limit N]");
    println!("  set-profile [--first F] [--last L] [--about A]");
    println!("  set-username <username>");
    println!(
        "  set-profile-photo <path> | set-channel-photo <channel> <path> | set-chat-photo <chat-id> <path>"
    );
    println!();
    println!("Topics:");
    println!("  create-topic <peer> <title> [--emoji ID]");
    println!("  rename-topic <peer> <id> <title>");
    println!("  close-topic|reopen-topic <peer> <id>");
    println!("  pin-topic|unpin-topic <peer> <id>");
    println!();
    println!("Stories:");
    println!("  stories [peer]                  List a peer's stories");
    println!("  archive-stories [peer] [--limit N]");
    println!("  read-stories [peer] [--max-id N]");
    println!("  react-story <peer> <id> <emoji>");
    println!("  send-story <path> [--caption C] [--period SECONDS]");
    println!();
    println!("Bots:");
    println!("  inline-query <bot> <query>      Query an inline bot");
    println!("  send-inline <peer> <qid> <rid>  Send an inline result");
    println!("  callback <peer> <msg-id> [--index N | --list]  Press an inline button");
    println!(
        "  web-view <peer> <bot> [--url U] [--start S] | simple-web-view <bot> | prolong-web-view <peer> <bot> <qid>"
    );
    println!("  send-game <peer> <bot> <short-name> | app-web-view <peer> <bot> <short-name>");
    println!();
    println!("Business:");
    println!("  business-bots                   List connected business bots");
    println!("  quick-replies [--hash H]        List quick replies");
    println!("  chat-links                      List business chat links");
    println!("  resolve-link <slug>             Resolve a business chat link");
    println!("  business-intro [--title T --description D] [--clear]");
    println!("  business-location <lat> <long> [--address A]");
    println!("  business-hours --timezone T [--weekly \"s,e;s,e\"] [--clear]");
    println!("  business-greeting <shortcut-id> <no-activity-days> [--clear]");
    println!("  business-away <shortcut-id> [--offline-only] [--clear]");
    println!();
    println!("Digests:");
    println!("  catch-up                        Fetch missed updates since the cursor");
    println!("  export <peer> <path> [--limit N]  Export a transcript");
    println!();
    println!("Calls:");
    println!("  discard-call <id> <hash> <duration> [--busy]");
    println!("  group-join <id> <hash> <params> [--muted]");
    println!("  group-leave <id> <hash> <source>");
    println!();
    println!("Gifts:");
    println!("  gifts [--hash H]                List the gift catalog");
    println!("  gift-options                    List star-gift options");
    println!("  saved-gifts [peer] [--limit N]  List a peer's saved gifts");
    println!("  unique-gift <slug>              Read a unique (NFT) gift");
    println!("  gift-collections [peer] [--hash H]");
    println!("  save-gift <slug> [--unsave]     Save or unsave a gift");
    println!("  convert-gift <slug>             Convert a gift to stars");
    println!("  upgrade-gift <slug> [--keep]    Upgrade a gift to unique");
    println!("  transfer-gift <slug> <to>       Transfer a gift");
    println!("  display-gift <slug> [--peer P]  Display a unique gift");
    println!("  delete-gift <slug>              Delete a gift");
    println!(
        "  check-gift <gift-id> | send-gift <peer> <gift-id> [--message M] [--hide-name] [--upgrade]"
    );
    println!("  send-gift-resale <slug> <to> [--message M] [--ton] [--show-name]");
    println!("  wallet | wallet-tx [--inbound] [--outbound] | send-gram <user> <data-base64>");
    println!();
    println!("More:");
    println!("  call <method> ['<params-json>']  Invoke any method from named JSON");
    println!("  methods <query> [--limit N] | describe <name>   Discover the API offline");
    println!("  invoke '<json>'                 Invoke any TL method (@type + base64 body)");
    println!("  notify <peer> | mute <peer> [--until TS] | unmute <peer>");
    println!("  full-user <peer>                Read a user's full profile");
    println!("  stats <channel> [--dark] | mg-stats <channel> [--dark]");
    println!("  create-invite <peer> [--request] [--expire TS] [--usage N] [--title T]");
    println!("  invites <peer> [--revoked] | invite <peer> <link> | revoke-invite <peer> <link>");
    println!("  edit-invite <peer> <link> [--request] [--expire TS] [--usage N] [--revoke]");
    println!("  join-invite <hash> | check-invite <hash>");
    println!("  invite-importers <peer> [--link L] [--requested]");
    println!("  join-request <peer> <user> [--approve] | join-requests-hide <peer> [--link L]");
    println!("  scheduled <peer> [--hash H] | scheduled-ids <peer> <id>...");
    println!("  send-scheduled <peer> <id>... | delete-scheduled <peer> <id>...");
    println!("  send-poll <peer> <question> <answer>... [--multiple] [--quiz] [--public]");
    println!("  send-geo <peer> <lat> <long> | send-venue <peer> <lat> <long> <title> <address>");
    println!("  send-contact <peer> <phone> <first> [last]");
    println!("  send-url <peer> <url> [--document] [--caption C]");
    println!("  chat-about <peer> <about>       Update a group's description");
    println!("  password | app-config [--hash H] | nearest-dc | cdn-config");
    println!("  password-settings | set-password --new NEW [--hint H] | remove-password");
    println!("  pinned-dialogs [--folder N]");
    println!("  full-channel <channel> | full-chat <chat-id> | edit-data <peer> <msg-id>");
    println!("  user-photos <peer> [--offset N] [--limit N]");
    println!("  peer-dialogs <peer>...          Read several dialogs at once");
    println!("  sticker-set <short-name> | sticker-set-id <id> <access-hash>");
    println!("  all-stickers [--hash H] | search-stickers <query> [--hash H]");
    println!("  transcribe <peer> <msg-id>      Transcribe a voice message");
    println!("  poll-results <peer> <msg-id> [--hash H]");
    println!("  unread-reactions <peer> [--limit N] / read-reactions <peer>");
    println!("  reactions <peer> <msg-id> [--limit N]");
    println!("  stars [peer] / stars-tx [peer] / revenue [peer]");
    println!("  story-views [peer] <id>...");
    println!("  boost-status <channel> / boosts <channel> / my-boosts / boost <channel>");
    println!("  bot-commands");
    println!();
    println!("  config / version / help");
}
