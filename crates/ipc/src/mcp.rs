//! The local MCP endpoint accepts only this protocol.
use serde::{Deserialize, Serialize};

pub const MAX_FRAME_BYTES: usize = 128 * 1024;
pub const MAX_DRAFT_BYTES: usize = 8 * 1024;

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub enum Request {
    GetConnectionStatus,
    LocalStatus,
    CodexHeartbeat,
    OpenImage {
        chat: String,
        message_id: String,
    },
    SearchMessages {
        chat: String,
        query: String,
        limit: u8,
    },
    ListChats {
        offset: usize,
        limit: usize,
        unread_only: bool,
    },
    ReplyToMessage {
        chat: String,
        message_id: String,
        text: String,
    },
    CreateDraft {
        chat: String,
        text: String,
    },
    UpdateDraft {
        id: u64,
        revision: u64,
        text: String,
    },
    GetDrafts,
    DiscardDraft {
        id: u64,
        revision: u64,
    },
    PrepareSend {
        id: u64,
        revision: u64,
    },
    ConfirmSend {
        preview: SendPreview,
    },
    OpenDraft {
        id: u64,
        revision: u64,
    },
    DraftOpenStatus {
        id: u64,
        revision: u64,
    },
    DraftApplied {
        id: u64,
        revision: u64,
        chat: String,
    },
    LoadOfferedDraft {
        account_id: i32,
        account_jid: String,
        chat: String,
    },
}

impl Request {
    pub const fn operation(&self) -> &'static str {
        match self {
            Self::OpenImage { .. } => "open_image",
            Self::SearchMessages { .. } => "search_messages",
            Self::LocalStatus => "local_status",
            Self::CodexHeartbeat => "codex_heartbeat",
            Self::GetConnectionStatus => "get_connection_status",
            Self::ListChats {
                unread_only: true, ..
            } => "list_unread_chats",
            Self::ListChats { .. } => "list_chats",
            Self::ReplyToMessage { .. } => "reply_to_message",
            Self::CreateDraft { .. } => "create_draft",
            Self::UpdateDraft { .. } => "update_draft",
            Self::GetDrafts => "get_drafts",
            Self::DiscardDraft { .. } => "discard_draft",
            Self::PrepareSend { .. } => "prepare_send",
            Self::ConfirmSend { .. } => "confirm_send",
            Self::OpenDraft { .. } => "open_draft",
            Self::DraftOpenStatus { .. } => "draft_open_status",
            Self::DraftApplied { .. } => "draft_applied",
            Self::LoadOfferedDraft { .. } => "load_offered_draft",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Draft {
    pub id: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guid: Option<String>,
    pub revision: u64,
    pub chat: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SendPreview {
    pub id: u64,
    pub guid: String,
    pub revision: u64,
    pub chat: String,
    pub recipient: String,
    pub text: String,
    pub reply_to: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum Response {
    Ok { data: serde_json::Value },
    Error { code: String },
}

#[cfg(test)]
mod tests {
    use super::Request;

    #[test]
    fn the_mcp_endpoint_cannot_decode_a_send_or_forward_a_raw_request() {
        for operation in [
            "send_message",
            "send_text",
            "mark_read",
            "call",
            "exec",
            "raw_request",
        ] {
            let value = serde_json::json!({ "operation": operation });
            assert!(serde_json::from_value::<Request>(value).is_err());
        }
        assert!(
            serde_json::from_value::<Request>(serde_json::json!({
                "operation": "create_draft", "chat": "synthetic", "text": "Example",
                "send": true,
            }))
            .is_err()
        );
    }
}

pub const MAX_IMAGE_BYTES: usize = 3 * 1024 * 1024;
pub const MAX_IMAGE_RESPONSE_BYTES: usize = MAX_IMAGE_BYTES.div_ceil(3) * 4 + 1024;
pub const MAX_RESPONSE_BYTES: usize = 512 * 1024;

#[cfg(target_os = "macos")]
pub fn socket_path() -> Option<std::path::PathBuf> {
    let name = crate::account_id().map_or_else(
        || "mcp.sock".to_owned(),
        |profile| format!("mcp-{profile}.sock"),
    );
    Some(crate::state_dir()?.join(name))
}

#[cfg(target_os = "macos")]
fn settings_path() -> Option<std::path::PathBuf> {
    let name = crate::account_id().map_or_else(
        || "draftline-mcp.json".to_owned(),
        |profile| format!("draftline-mcp-{profile}.json"),
    );
    Some(crate::background::path()?.with_file_name(name))
}

#[cfg(target_os = "macos")]
#[derive(Deserialize, Serialize)]
pub struct EnabledAccount {
    pub id: i32,
    pub identity: String,
}

#[cfg(target_os = "macos")]
pub fn enabled_account() -> Option<EnabledAccount> {
    use std::io::Read;
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    let file = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(settings_path()?)
        .ok()?;
    if !file.metadata().is_ok_and(|metadata| {
        metadata.is_file()
            && metadata.uid() == rustix::process::getuid().as_raw()
            && metadata.mode() & 0o077 == 0
    }) {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(4096).read_to_end(&mut bytes).ok()?;
    let account: EnabledAccount = serde_json::from_slice(&bytes).ok()?;
    (account.id > 0 && !account.identity.is_empty()).then_some(account)
}

#[cfg(target_os = "macos")]
pub fn set_enabled_account(account: Option<EnabledAccount>) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let path =
        settings_path().ok_or_else(|| std::io::Error::other("missing configuration directory"))?;
    let Some(account) = account else {
        return match std::fs::remove_file(path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            result => result,
        };
    };
    std::fs::create_dir_all(path.parent().expect("configuration parent"))?;
    let scratch = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&scratch)?;
    let result = (|| {
        file.write_all(&serde_json::to_vec(&account)?)?;
        std::fs::rename(&scratch, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(scratch);
    }
    result
}
