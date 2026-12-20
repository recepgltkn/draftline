//! The opt-in local endpoint for history, drafts, images and approved sends.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use crate::state::StateHub;
use anyhow::{Context, Result, ensure};
use oxidezap_core::AccountId;
use oxidezap_ipc::mcp::{Draft, MAX_DRAFT_BYTES, MAX_FRAME_BYTES, Request, Response, SendPreview};
use serde_json::json;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};

use crate::account::AccountRegistry;

const MAX_DRAFTS: usize = 8;

#[derive(PartialEq, Eq)]
struct Access {
    account: AccountId,
    identity: String,
    chat: String,
}

#[derive(Clone, Default, serde::Deserialize, serde::Serialize)]
struct Drafts {
    next: u64,
    rows: BTreeMap<u64, Draft>,
    #[serde(skip)]
    offered: Option<(u64, u64)>,
    #[serde(skip)]
    applied: bool,
}

impl Drafts {
    fn current(&self, id: u64, revision: u64) -> Result<&Draft, &'static str> {
        let draft = self.rows.get(&id).ok_or("draft_not_found")?;
        (draft.revision == revision)
            .then_some(draft)
            .ok_or("draft_conflict")
    }
}

#[derive(serde::Deserialize, serde::Serialize)]
struct SavedDrafts {
    identity: String,
    chat: String,
    drafts: Drafts,
}

fn load_drafts(path: &Path, access: &Access) -> Result<Drafts> {
    use std::io::Read;
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    let file = match std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
    {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Drafts::default()),
        Err(error) => return Err(error.into()),
    };
    let metadata = file.metadata()?;
    ensure!(
        metadata.is_file()
            && metadata.uid() == rustix::process::getuid().as_raw()
            && metadata.mode() & 0o077 == 0
            && metadata.len() <= 512 * 1024,
        "invalid MCP draft file"
    );
    let mut data = Vec::new();
    file.take(512 * 1024 + 1).read_to_end(&mut data)?;
    let saved: SavedDrafts = serde_json::from_slice(&data)?;
    if saved.identity != access.identity || (!access.chat.is_empty() && saved.chat != access.chat) {
        return Ok(Drafts::default());
    }
    ensure!(
        saved.drafts.rows.len() <= MAX_DRAFTS
            && saved.drafts.rows.iter().all(|(id, draft)| *id == draft.id
                && *id <= saved.drafts.next
                && (access.chat.is_empty() || draft.chat == access.chat)
                && validate(&draft.text).is_ok()),
        "invalid MCP drafts"
    );
    Ok(saved.drafts)
}

fn save_drafts(path: &Path, access: &Access, drafts: &Drafts) -> Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let scratch = path.with_extension("tmp");
    match std::fs::remove_file(&scratch) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&scratch)?;
    let data = SavedDrafts {
        identity: access.identity.clone(),
        chat: access.chat.clone(),
        drafts: drafts.clone(),
    };
    serde_json::to_writer(&mut file, &data)?;
    file.flush()?;
    file.sync_all()?;
    std::fs::rename(scratch, path)?;
    Ok(())
}

fn validate(text: &str) -> Result<(), &'static str> {
    if text.trim().is_empty() || text.len() > MAX_DRAFT_BYTES || text.contains('\0') {
        return Err("invalid_draft_text");
    }
    Ok(())
}

struct Socket(PathBuf);
impl Drop for Socket {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

pub async fn listen(
    accounts: Arc<AccountRegistry>,
    stores: Arc<oxidezap_session::StoreRegistry>,
) -> Result<()> {
    let path = oxidezap_ipc::mcp::socket_path().context("MCP socket directory unavailable")?;
    crate::private_dir::prepare(path.parent().context("invalid MCP path")?, "MCP")?;
    reclaim_stale(&path).await?;
    let listener = UnixListener::bind(&path)?;
    let _socket = Socket(path);
    let directory = Path::new(stores.database_path())
        .parent()
        .context("missing MCP data directory")?
        .join("draftline-mcp");
    crate::private_dir::prepare(&directory, "MCP drafts")?;
    let mut context = LocalContext::default();
    let image_slot = Arc::new(tokio::sync::Semaphore::new(1));
    loop {
        let (stream, _) = listener.accept().await?;
        if !stream
            .peer_cred()
            .is_ok_and(|peer| peer.uid() == rustix::process::getuid().as_raw())
        {
            continue;
        }
        let _ = tokio::time::timeout(
            Duration::from_millis(500),
            respond(
                stream,
                &accounts,
                &stores,
                &directory,
                &mut context,
                &image_slot,
            ),
        )
        .await;
    }
}

async fn reclaim_stale(path: &Path) -> Result<()> {
    use std::os::unix::fs::FileTypeExt;
    let metadata = match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.into()),
    };
    ensure!(
        metadata.file_type().is_socket(),
        "MCP endpoint is not a socket"
    );
    match tokio::time::timeout(Duration::from_millis(250), UnixStream::connect(path)).await {
        Ok(Err(error)) if error.kind() == std::io::ErrorKind::ConnectionRefused => {
            Ok(std::fs::remove_file(path)?)
        }
        _ => anyhow::bail!("MCP endpoint already in use"),
    }
}

#[derive(Default)]
struct LocalContext {
    access: Option<Access>,
    drafts: Drafts,
    generation: Option<(u64, usize)>,
    codex_seen: Option<tokio::time::Instant>,
}

async fn respond(
    mut stream: UnixStream,
    accounts: &Arc<AccountRegistry>,
    stores: &oxidezap_session::StoreRegistry,
    directory: &Path,
    context: &mut LocalContext,
    image_slot: &Arc<tokio::sync::Semaphore>,
) -> Result<()> {
    let mut framed = Vec::new();
    BufReader::new((&mut stream).take((MAX_FRAME_BYTES + 1) as u64))
        .read_until(b'\n', &mut framed)
        .await?;
    ensure!(
        framed.ends_with(b"\n") && framed.len() <= MAX_FRAME_BYTES,
        "invalid MCP frame"
    );
    let result = match serde_json::from_slice::<Request>(&framed) {
        Ok(Request::OpenImage { chat, message_id }) => {
            let Ok(permit) = Arc::clone(image_slot).try_acquire_owned() else {
                return write_result(stream, Err("image_busy")).await;
            };
            let accounts = Arc::clone(accounts);
            tokio::spawn(async move {
                let _permit = permit;
                let result = tokio::time::timeout(
                    Duration::from_secs(18),
                    open_image(&accounts, &chat, message_id),
                )
                .await
                .unwrap_or(Err("image_timeout"));
                let _ = tokio::time::timeout(Duration::from_secs(2), write_result(stream, result))
                    .await;
            });
            return Ok(());
        }
        Ok(request) => {
            let operation = request.operation();
            let result = handle_local(accounts, stores, directory, context, request).await;
            if matches!(operation, "local_status" | "codex_heartbeat") {
                return write_result(stream, result).await;
            }
            log::info!(
                "MCP {operation}: {}",
                result.as_ref().map_or_else(|error| *error, |_| "ok")
            );
            result
        }
        Err(_) => Err("invalid_request"),
    };
    write_result(stream, result).await
}

async fn write_result(
    mut stream: UnixStream,
    result: Result<serde_json::Value, &'static str>,
) -> Result<()> {
    let response = match result {
        Ok(data) => Response::Ok { data },
        Err(code) => Response::Error {
            code: code.to_owned(),
        },
    };
    let mut bytes = serde_json::to_vec(&response)?;
    bytes.push(b'\n');
    stream.write_all(&bytes).await?;
    Ok(())
}

async fn handle_local(
    accounts: &AccountRegistry,
    stores: &oxidezap_session::StoreRegistry,
    directory: &Path,
    state: &mut LocalContext,
    request: Request,
) -> Result<serde_json::Value, &'static str> {
    let enabled = oxidezap_ipc::mcp::enabled_account();
    if matches!(request, Request::LocalStatus) {
        let connected = enabled.is_some()
            && state
                .codex_seen
                .is_some_and(|seen| seen.elapsed() < Duration::from_secs(8));
        return Ok(json!({ "enabled": enabled.is_some(), "codex_connected": connected }));
    }
    if matches!(request, Request::CodexHeartbeat) {
        state.codex_seen = enabled.as_ref().map(|_| tokio::time::Instant::now());
        return Ok(json!({ "enabled": enabled.is_some() }));
    }
    let Some(selection) = enabled else {
        state.access = None;
        state.drafts = Drafts::default();
        state.generation = None;
        state.codex_seen = None;
        return Err("mcp_disabled");
    };
    let account = AccountId::new(selection.id).map_err(|_| "account_unavailable")?;
    let runtime = accounts
        .get(account)
        .filter(|runtime| !runtime.is_stopping())
        .ok_or("account_unavailable")?;
    let hub = runtime.hub();
    let identity = hub
        .linked_identity()
        .filter(|identity| *identity == selection.identity)
        .ok_or("account_unavailable")?;
    let access = Access {
        account,
        identity,
        chat: String::new(),
    };
    let draft_path = directory.join(format!("drafts-{account}.json"));
    if state.access.as_ref() != Some(&access) {
        state.drafts =
            load_drafts(&draft_path, &access).map_err(|_| "draft_storage_unavailable")?;
        state.access = Some(Access {
            account,
            identity: access.identity.clone(),
            chat: String::new(),
        });
        state.generation = None;
    }
    match request {
        Request::SearchMessages { chat, query, limit } => {
            search_messages(&access, accounts, stores, &chat, &query, limit).await
        }
        Request::ConfirmSend { preview } => {
            confirm_send(&access, &runtime, stores, &draft_path, state, preview).await
        }
        request => {
            let previous = state.drafts.clone();
            let previous_generation = state.generation;
            let result = dispatch_for_hub(
                &access,
                &hub,
                &mut state.drafts,
                &mut state.generation,
                request,
            );
            if (state.drafts.rows != previous.rows || state.drafts.next != previous.next)
                && save_drafts(&draft_path, &access, &state.drafts).is_err()
            {
                state.drafts = previous;
                state.generation = previous_generation;
                return Err("draft_storage_unavailable");
            }
            result
        }
    }
}

async fn search_messages(
    access: &Access,
    accounts: &AccountRegistry,
    stores: &oxidezap_session::StoreRegistry,
    chat: &str,
    query: &str,
    limit: u8,
) -> Result<serde_json::Value, &'static str> {
    if (!access.chat.is_empty() && chat != access.chat)
        || !(1..=20).contains(&limit)
        || query.trim().is_empty()
        || query.len() > 256
    {
        return Err("invalid_search");
    }
    let runtime = accounts.get(access.account).ok_or("account_unavailable")?;
    let hub = runtime.hub();
    let (epoch, _, _) = hub
        .mcp_scope(&access.identity, chat)
        .ok_or("account_unavailable")?;
    let jid = chat.parse().map_err(|_| "chat_unavailable")?;
    let account_store = stores
        .store(access.account)
        .await
        .map_err(|_| "history_unavailable")?;
    let history = oxidezap_chat_store::ChatStore::new_prepared(&account_store)
        .await
        .map_err(|_| "history_unavailable")?;
    let hits = history
        .search_messages_in_chat(&jid, query, i64::from(limit))
        .await
        .map_err(|_| "history_unavailable")?;
    if !accounts
        .get(access.account)
        .is_some_and(|current| !current.is_stopping() && current.hub().id() == hub.id())
        || !hub
            .mcp_scope(&access.identity, chat)
            .is_some_and(|(current, _, _)| current == epoch)
    {
        return Err("account_unavailable");
    }
    if !oxidezap_ipc::mcp::enabled_account().is_some_and(|enabled| {
        enabled.id == access.account.get() && enabled.identity == access.identity
    }) {
        return Err("mcp_disabled");
    }
    let messages: Vec<_> = hits.into_iter().filter(|hit| !hit.revoked).map(|hit| {
        let text: String = hit.text.unwrap_or_default().chars().take(2048).collect();
        json!({ "id": hit.id, "text": text, "timestamp_ms": hit.timestamp.timestamp_millis(), "from_me": hit.from_me })
    }).collect();
    Ok(json!({ "messages": messages }))
}

async fn open_image(
    accounts: &AccountRegistry,
    chat: &str,
    message_id: String,
) -> Result<serde_json::Value, &'static str> {
    use crate::session_bridge::{Action, SessionCommand};
    use base64::Engine as _;

    if chat.is_empty() || chat.len() > 128 || message_id.is_empty() || message_id.len() > 128 {
        return Err("invalid_image_request");
    }
    let selection = oxidezap_ipc::mcp::enabled_account().ok_or("mcp_disabled")?;
    let account = AccountId::new(selection.id).map_err(|_| "account_unavailable")?;
    let runtime = accounts
        .get(account)
        .filter(|runtime| !runtime.is_stopping())
        .ok_or("account_unavailable")?;
    let hub = runtime.hub();
    let Some((epoch, connection, Some(_))) = hub.mcp_scope(&selection.identity, chat) else {
        return Err("chat_unavailable");
    };
    if !connection.is_connected() {
        return Err("account_offline");
    }
    let (image, result) = tokio::sync::oneshot::channel();
    let (reply, _accepted) = tokio::sync::oneshot::channel();
    runtime
        .commands()
        .try_send(SessionCommand {
            action: Action::OpenMcpImage {
                chat: chat.to_owned(),
                message_id,
                image,
            },
            reply,
        })
        .map_err(|_| "image_busy")?;
    let bytes = result.await.map_err(|_| "account_unavailable")??;
    if !oxidezap_ipc::mcp::enabled_account()
        .is_some_and(|enabled| enabled.id == selection.id && enabled.identity == selection.identity)
    {
        return Err("mcp_disabled");
    }
    if !accounts
        .get(account)
        .is_some_and(|current| !current.is_stopping() && current.hub().id() == hub.id())
        || !hub
            .mcp_scope(&selection.identity, chat)
            .is_some_and(|(current, _, summary)| current == epoch && summary.is_some())
    {
        return Err("account_unavailable");
    }
    if bytes.len() > oxidezap_ipc::mcp::MAX_IMAGE_BYTES {
        return Err("image_too_large");
    }
    let mime_type = match bytes.as_slice() {
        [0xff, 0xd8, 0xff, ..] => "image/jpeg",
        [137, b'P', b'N', b'G', 13, 10, 26, 10, ..] => "image/png",
        [
            b'R',
            b'I',
            b'F',
            b'F',
            _,
            _,
            _,
            _,
            b'W',
            b'E',
            b'B',
            b'P',
            ..,
        ] => "image/webp",
        _ => return Err("unsupported_image_format"),
    };
    Ok(json!({
        "data": base64::engine::general_purpose::STANDARD.encode(bytes),
        "mime_type": mime_type,
    }))
}

fn new_draft_guid() -> Result<String, &'static str> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(|_| "draft_guid_unavailable")?;
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let mut guid = String::with_capacity(36);
    use std::fmt::Write as _;
    for (index, byte) in bytes.iter().enumerate() {
        if [4, 6, 8, 10].contains(&index) {
            guid.push('-');
        }
        write!(guid, "{byte:02x}").expect("writing a UUID to a String");
    }
    Ok(guid)
}

fn send_preview(
    drafts: &Drafts,
    hub: &StateHub,
    id: u64,
    revision: u64,
) -> Result<SendPreview, &'static str> {
    let draft = drafts.current(id, revision)?;
    if drafts.offered == Some((id, revision)) {
        return Err("draft_already_offered_to_window");
    }
    let chat = hub
        .chat(&draft.chat)
        .filter(|chat| !chat.is_status())
        .ok_or("chat_unavailable")?;
    if !(chat.jid.ends_with("@s.whatsapp.net")
        || chat.jid.ends_with("@lid")
        || chat.jid.ends_with("@g.us"))
    {
        return Err("unsupported_recipient");
    }
    Ok(SendPreview {
        id,
        revision,
        guid: draft.guid.clone().ok_or("draft_guid_unavailable")?,
        chat: draft.chat.clone(),
        recipient: chat.name,
        text: draft.text.clone(),
        reply_to: draft.reply_to.clone(),
    })
}

async fn confirm_send(
    access: &Access,
    runtime: &crate::account::AccountRuntime,
    stores: &oxidezap_session::StoreRegistry,
    path: &Path,
    state: &mut LocalContext,
    approved: SendPreview,
) -> Result<serde_json::Value, &'static str> {
    use crate::session_bridge::{Action, SessionCommand};

    let hub = runtime.hub();
    let (epoch, connection, _) = hub
        .mcp_scope(&access.identity, &approved.chat)
        .ok_or("account_unavailable")?;
    if state.generation != Some((hub.id(), epoch)) {
        return Err("account_unavailable");
    }
    if !connection.is_connected() {
        return Err("account_offline");
    }
    if send_preview(&state.drafts, &hub, approved.id, approved.revision)? != approved {
        return Err("approval_mismatch");
    }
    let quoted = if let Some(message_id) = approved.reply_to.as_deref() {
        use oxidezap_chat_store::MessageKind;
        use oxidezap_core::{QuotedKind, QuotedMessage};
        let jid = approved.chat.parse().map_err(|_| "chat_unavailable")?;
        let store = stores
            .store(access.account)
            .await
            .map_err(|_| "history_unavailable")?;
        let history = oxidezap_chat_store::ChatStore::new_prepared(&store)
            .await
            .map_err(|_| "history_unavailable")?;
        let message = history
            .message(&jid, message_id)
            .await
            .map_err(|_| "history_unavailable")?
            .filter(|message| !message.revoked)
            .ok_or("quote_unavailable")?;
        let kind = match message.kind {
            MessageKind::Image => Some(QuotedKind::Image),
            MessageKind::Video | MessageKind::VideoNote => Some(QuotedKind::Video),
            MessageKind::Audio | MessageKind::VoiceNote => Some(QuotedKind::Audio),
            MessageKind::Document => Some(QuotedKind::Document),
            MessageKind::Sticker => Some(QuotedKind::Sticker),
            _ => None,
        };
        Some(QuotedMessage {
            remote_jid: None,
            message_id: message.id,
            sender: message.sender_jid.to_string(),
            sender_name: String::new(),
            preview: message.text.unwrap_or_default(),
            kind,
        })
    } else {
        None
    };

    if runtime.is_stopping() {
        return Err("account_unavailable");
    }
    let commands = runtime.commands();
    let slot = commands
        .try_reserve()
        .map_err(|_| "send_queue_unavailable")?;
    // Persist consumption before admitting a send. A restart or lost response
    // must never make an already approved draft eligible for another attempt.
    let mut remaining = state.drafts.clone();
    remaining
        .rows
        .remove(&approved.id)
        .ok_or("draft_not_found")?;
    save_drafts(path, access, &remaining).map_err(|_| "draft_storage_unavailable")?;
    state.drafts = remaining;

    let (reply, _outcome) = tokio::sync::oneshot::channel();
    slot.send(SessionCommand {
        action: Action::SendMcpText {
            identity: access.identity.clone(),
            epoch,
            request: oxidezap_ipc::SendText {
                jid: approved.chat,
                text: approved.text,
                local_id: None,
                quoted,
            },
        },
        reply,
    });
    Ok(json!({ "guid": approved.guid, "status": "queued_for_send" }))
}

fn dispatch_for_hub(
    access: &Access,
    hub: &StateHub,
    drafts: &mut Drafts,
    generation: &mut Option<(u64, usize)>,
    request: Request,
) -> Result<serde_json::Value, &'static str> {
    let Some((epoch, connection, _)) = hub
        .mcp_scope(&access.identity, &access.chat)
        .filter(|_| hub.account_id() == access.account)
    else {
        if generation.take().is_some() {
            drafts.rows.clear();
            drafts.offered = None;
        }
        return Err("account_unavailable");
    };
    let account_generation = (hub.id(), epoch);
    if generation.is_some_and(|previous| previous != account_generation) {
        drafts.rows.clear();
        drafts.offered = None;
    }
    *generation = Some(account_generation);
    let chat_for = |target: &str| {
        (access.chat.is_empty() || target == access.chat)
            .then(|| hub.chat(target))
            .flatten()
            .filter(|chat| !chat.is_status())
    };
    match request {
        Request::LocalStatus
        | Request::CodexHeartbeat
        | Request::OpenImage { .. }
        | Request::ConfirmSend { .. }
        | Request::SearchMessages { .. } => Err("invalid_request"),
        Request::GetConnectionStatus => {
            use oxidezap_ipc::ConnectionState;
            let state = match connection {
                ConnectionState::Connecting => "connecting",
                ConnectionState::Pairing { .. } => "pairing",
                ConnectionState::Syncing => "syncing",
                ConnectionState::Connected => "connected",
                ConnectionState::Disconnected { .. } => "disconnected",
                ConnectionState::LoggedOut { .. } => "logged_out",
            };
            Ok(json!({ "state": state }))
        }
        Request::ListChats {
            offset,
            limit,
            unread_only,
        } => {
            if !(1..=50).contains(&limit) {
                return Err("invalid_limit");
            }
            let mut chats = hub
                .snapshot()
                .chats
                .into_iter()
                .filter(|chat| {
                    !chat.is_status() && (access.chat.is_empty() || chat.jid == access.chat)
                })
                .filter(|chat| !unread_only || chat.has_unread())
                .skip(offset);
            let rows: Vec<_> = chats
                .by_ref()
                .take(limit)
                .map(|chat| json!({ "chat": chat.jid, "name": chat.name, "unread": chat.unread }))
                .collect();
            Ok(
                json!({ "chats": rows, "next_offset": chats.next().map(|_| offset.saturating_add(limit)) }),
            )
        }
        Request::CreateDraft { chat: target, text } => {
            create_draft(drafts, chat_for(&target), target, text, None)
        }
        Request::ReplyToMessage {
            chat: target,
            message_id,
            text,
        } => {
            if message_id.is_empty()
                || message_id.len() > 256
                || message_id.chars().any(char::is_control)
            {
                return Err("invalid_message_id");
            }
            create_draft(drafts, chat_for(&target), target, text, Some(message_id))
        }
        Request::UpdateDraft { id, revision, text } => {
            validate(&text)?;
            drafts.current(id, revision)?;
            let draft = drafts.rows.get_mut(&id).ok_or("draft_not_found")?;
            draft.revision = revision.checked_add(1).ok_or("draft_limit")?;
            draft.text = text;
            Ok(json!(draft))
        }
        Request::GetDrafts => Ok(json!({ "drafts": drafts.rows.values().collect::<Vec<_>>() })),
        Request::DiscardDraft { id, revision } => {
            drafts.current(id, revision)?;
            drafts.rows.remove(&id);
            Ok(json!({ "discarded": true }))
        }
        Request::PrepareSend { id, revision } => {
            let draft = drafts.current(id, revision)?;
            if chat_for(&draft.chat).is_none() {
                return Err("chat_unavailable");
            }
            if draft.guid.is_none() {
                let guid = new_draft_guid()?;
                drafts.rows.get_mut(&id).ok_or("draft_not_found")?.guid = Some(guid);
            }
            Ok(json!(send_preview(drafts, hub, id, revision)?))
        }
        Request::OpenDraft { id, revision } => {
            let draft = drafts.current(id, revision)?;
            if chat_for(&draft.chat).is_none() {
                return Err("chat_unavailable");
            }
            let chat = draft.chat.clone();
            drafts.offered = Some((id, revision));
            drafts.applied = false;
            hub.signal(&oxidezap_ipc::DaemonMessage::McpDraftOffered { chat, id, revision });
            Ok(json!({ "ready_to_load": true, "window_attached": hub.windows_attached() }))
        }
        Request::DraftOpenStatus { id, revision } => Ok(
            json!({ "loaded_in_composer": drafts.offered == Some((id, revision)) && drafts.applied }),
        ),
        Request::DraftApplied { id, revision, chat } => {
            let draft = drafts.current(id, revision)?;
            if drafts.offered != Some((id, revision)) || draft.chat != chat {
                return Err("no_offered_draft");
            }
            drafts.applied = true;
            Ok(json!({ "loaded_in_composer": true }))
        }
        Request::LoadOfferedDraft {
            account_id,
            account_jid,
            chat: target,
        } => {
            if account_id != access.account.get()
                || account_jid != access.identity
                || chat_for(&target).is_none()
            {
                return Err("chat_unavailable");
            }
            let (id, revision) = drafts.offered.ok_or("no_offered_draft")?;
            let draft = drafts.current(id, revision)?;
            if draft.chat != target {
                return Err("chat_unavailable");
            }
            Ok(json!({ "draft": draft }))
        }
    }
}

fn create_draft(
    drafts: &mut Drafts,
    chat: Option<oxidezap_ipc::ChatSummary>,
    target: String,
    text: String,
    reply_to: Option<String>,
) -> Result<serde_json::Value, &'static str> {
    if !chat.is_some_and(|chat| chat.jid == target) {
        return Err("chat_unavailable");
    }
    validate(&text)?;
    if drafts.rows.len() >= MAX_DRAFTS {
        return Err("draft_limit");
    }
    drafts.next = drafts.next.checked_add(1).ok_or("draft_limit")?;
    let draft = Draft {
        id: drafts.next,
        guid: Some(new_draft_guid()?),
        revision: 1,
        chat: target,
        text,
        reply_to,
    };
    let result = json!(&draft);
    drafts.rows.insert(draft.id, draft);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_draft_requires_the_current_revision() {
        let mut drafts = Drafts::default();
        drafts.rows.insert(
            1,
            Draft {
                id: 1,
                guid: None,
                revision: 2,
                chat: "fixture-chat".to_owned(),
                text: "fixture draft".to_owned(),
                reply_to: None,
            },
        );
        assert_eq!(drafts.current(1, 1).unwrap_err(), "draft_conflict");
        assert_eq!(drafts.current(2, 2).unwrap_err(), "draft_not_found");
        assert_eq!(drafts.current(1, 2).unwrap().chat, "fixture-chat");
    }

    #[test]
    fn a_draft_stays_in_its_chat_and_cannot_cross_an_account_reset() {
        use crate::state::Change;
        use oxidezap_ipc::{AccountIdentity, ChatSummary, DaemonEvent};

        let hub = StateHub::new();
        let access = Access {
            account: AccountId::LEGACY,
            identity: "fixture-account".into(),
            chat: String::new(),
        };
        let seed = || {
            hub.set_account(AccountIdentity {
                jid: Some(access.identity.clone()),
                ..Default::default()
            });
            hub.apply(Change::live(DaemonEvent::ChatUpdated(ChatSummary {
                jid: "fixture-chat".into(),
                name: "Fixture".into(),
                unread: 3,
                manually_unread: false,
                last_message: None,
                pinned_at_ms: None,
                group_hierarchy: None,
                muted_until_ms: None,
            })));
        };
        seed();
        let mut drafts = Drafts::default();
        let mut epoch = None;
        let mut dispatch =
            |request| dispatch_for_hub(&access, &hub, &mut drafts, &mut epoch, request);
        assert_eq!(
            dispatch(Request::CreateDraft {
                chat: "other-chat".into(),
                text: "Draft".into()
            }),
            Err("chat_unavailable")
        );
        let created = dispatch(Request::CreateDraft {
            chat: "fixture-chat".into(),
            text: "Draft".into(),
        })
        .unwrap();
        let mut second_chat = hub.chat("fixture-chat").unwrap();
        second_chat.jid = "other-chat".into();
        hub.apply(Change::live(DaemonEvent::ChatUpdated(second_chat)));
        let id = created["id"].as_u64().unwrap();
        dispatch(Request::OpenDraft { id, revision: 1 }).unwrap();
        let load = |account_id, chat: &str| Request::LoadOfferedDraft {
            account_id,
            account_jid: access.identity.clone(),
            chat: chat.into(),
        };
        assert_eq!(dispatch(load(2, "fixture-chat")), Err("chat_unavailable"));
        assert_eq!(dispatch(load(1, "other-chat")), Err("chat_unavailable"));
        assert_eq!(
            dispatch(load(1, "fixture-chat")).unwrap()["draft"]["text"],
            "Draft"
        );
        assert_eq!(hub.chat("fixture-chat").unwrap().unread, 3);
        dispatch(Request::UpdateDraft {
            id,
            revision: 1,
            text: "Revised".into(),
        })
        .unwrap();
        assert_eq!(dispatch(load(1, "fixture-chat")), Err("draft_conflict"));
        dispatch(Request::OpenDraft { id, revision: 2 }).unwrap();
        hub.forget_account();
        seed();
        assert_eq!(dispatch(load(1, "fixture-chat")), Err("no_offered_draft"));
        assert_eq!(dispatch(Request::GetDrafts).unwrap()["drafts"], json!([]));
    }

    #[test]
    fn persisted_quoted_draft_reopens_only_for_its_scope() {
        let directory =
            std::env::temp_dir().join(format!("draftline-persist-test-{}", std::process::id()));
        std::fs::create_dir(&directory).unwrap();
        let path = directory.join("drafts.json");
        let mut access = Access {
            account: AccountId::LEGACY,
            identity: "fixture-account".into(),
            chat: "fixture-chat".into(),
        };
        let draft = Draft {
            id: 1,
            guid: None,
            revision: 2,
            chat: access.chat.clone(),
            text: "draft".into(),
            reply_to: Some("original".into()),
        };
        let drafts = Drafts {
            next: 1,
            rows: BTreeMap::from([(1, draft.clone())]),
            offered: Some((1, 2)),
            applied: false,
        };
        save_drafts(&path, &access, &drafts).unwrap();
        let loaded = load_drafts(&path, &access).unwrap();
        assert_eq!(loaded.current(1, 2).unwrap(), &draft);
        assert!(loaded.offered.is_none());
        access.chat = "another-chat".into();
        assert!(load_drafts(&path, &access).unwrap().rows.is_empty());
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(directory).unwrap();
    }

    #[test]
    fn draft_text_is_bounded_and_nonempty() {
        assert!(validate("Draft").is_ok());
        assert!(validate("  ").is_err());
        assert!(validate("\0").is_err());
        assert!(validate(&"a".repeat(MAX_DRAFT_BYTES + 1)).is_err());
    }
}
