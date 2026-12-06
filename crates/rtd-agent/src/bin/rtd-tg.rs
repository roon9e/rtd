//! `rtd-tg` — the non-GUI Telegram client command surface.
//!
//! Prints machine-readable JSON by default; human rendering is added by the
//! hardening milestone. The command set grows with the operation registry.

use std::process::ExitCode;

use rtd_agent::Error;
use rtd_agent::account::{Account, Credentials, DEFAULT_DC, is_password_needed};
use rtd_agent::config::Config;
use rtd_agent::ops;
use rtd_tg::{AuthSentCode, InputPrivacyKey};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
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
        Some(other) => Err(format!("unknown command {other:?}; run `rtd-tg help`").into()),
    }
}

/// Connects an [`Account`] using the resolved configuration.
fn connect() -> Result<Account, Error> {
    let config = Config::from_env();
    let credentials = Credentials::from_env();
    Account::connect(credentials, config.session_path, DEFAULT_DC)
}

/// `login sendcode|code|bot`.
fn login(args: &[String]) -> Result<(), Error> {
    match args.first().map(String::as_str) {
        Some("sendcode") => {
            let phone = require(args, "--phone")?;
            let mut account = connect()?;
            let sent = account.send_code(phone)?;
            match sent {
                AuthSentCode::SentCode {
                    phone_code_hash, ..
                }
                | AuthSentCode::SentCodePaymentRequired {
                    phone_code_hash, ..
                } => {
                    println!(
                        "{}",
                        serde_json::json!({ "phoneCodeHash": phone_code_hash })
                    );
                    Ok(())
                }
                AuthSentCode::SentCodeSuccess { .. } => {
                    println!("{}", serde_json::json!({ "authorized": true }));
                    Ok(())
                }
            }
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
        _ => Err("usage: rtd-tg login sendcode --phone P | code --phone P --hash H --code C [--password PW] | bot --token T".into()),
    }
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
        println!("{}", rtd_client::json::format(&object));
        return Ok(());
    }
    let object = ops::get_authorizations(&mut account)?;
    println!("{}", rtd_client::json::format(&object));
    Ok(())
}

/// `privacy get --key K`.
fn privacy(args: &[String]) -> Result<(), Error> {
    let key_name = require(args, "--key")?;
    let key = privacy_key(key_name).ok_or_else(|| format!("unknown privacy key {key_name:?}"))?;
    let mut account = connect()?;
    let object = ops::get_privacy(&mut account, key)?;
    println!("{}", rtd_client::json::format(&object));
    Ok(())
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

/// Returns the value of `--name`, if present.
fn flag<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter()
        .position(|arg| arg == name)
        .and_then(|index| args.get(index + 1))
        .map(String::as_str)
}

/// Returns the value of `--name`, or an error when it is missing.
fn require<'a>(args: &'a [String], name: &str) -> Result<&'a str, Error> {
    flag(args, name).ok_or_else(|| format!("missing {name}").into())
}

fn print_help() {
    println!(
        "rtd-tg {} - non-GUI Telegram client",
        env!("CARGO_PKG_VERSION")
    );
    println!();
    println!("Usage: rtd-tg <command>");
    println!();
    println!("Commands:");
    println!("  login sendcode --phone P        Send a login code");
    println!("  login code --phone P --hash H --code C [--password PW]");
    println!("  login bot --token T             Authorize a bot");
    println!("  me                              Show the account's own user");
    println!("  logout                          Log out and delete the session");
    println!("  sessions [revoke --hash H]      List or terminate authorizations");
    println!("  privacy get --key K             Read a privacy setting");
    println!("  config                          Print the resolved configuration");
    println!("  version                         Print the version");
    println!("  help                            Print this help");
}
