# Local Draftline MCP

Draftline uses stdio for MCP and a separate Unix socket for its own daemon.
MCP access is off by default. In Draftline, select your linked account and
turn on **Settings → MCP → Enable MCP**. The switch applies immediately to
this linked account. MCP can list its conversations and search locally
synced history without a separate history grant. The Unix socket is
restricted to the macOS user. Processes running as the same user share
that local trust boundary.

Use **Copy Codex configuration** to get the configuration for your
installation and **Check connection** to check whether a Codex MCP
session is responding. A configured Codex client must start a session
before this check can report it as connected.

Open Draftline. Configure your MCP client to start
`/Applications/Draftline.app/Contents/MacOS/draftline-mcp` over stdio. For
example, in Codex:

```toml
[mcp_servers.draftline-mcp]
command = "/Applications/Draftline.app/Contents/MacOS/draftline-mcp"

[mcp_servers.draftline-mcp.env]
DRAFTLINE_MCP_CLIENT = "codex"
```

Or configure a local server in Claude Desktop:

```json
{
  "mcpServers": {
    "draftline-mcp": {
      "command": "/Applications/Draftline.app/Contents/MacOS/draftline-mcp"
    }
  }
}
```

Use the same runtime and profile settings for the daemon and stdio server.
Turn off **Enable MCP** to stop serving account data immediately.

| Tool | Required arguments | Result |
| --- | --- | --- |
| `search_messages` | `chat`, `query` (max 256 bytes), `limit` (1–20) | Matching local messages with text excerpts, IDs and timestamps. |
| `open_image` | `chat`, `message_id` | JPEG, PNG or WebP attachment as MCP image content, up to 3 MiB. |
| `reply_to_message` | `chat`, `message_id`, `text` | Draft referencing a message in the target conversation. |
| `get_connection_status` | None | A state label. Pairing credentials are excluded. |
| `list_chats`, `list_unread_chats` | `limit` from 1 to 50; optional `offset` | A bounded page of conversations. |
| `create_draft` | `chat` returned by listing, `text` | Draft ID, revision, chat and text. |
| `update_draft` | `id`, `revision`, `text` | The updated draft and new revision. |
| `get_drafts` | None | Up to eight currently retained drafts. |
| `discard_draft` | `id`, `revision` | A deletion acknowledgement for the draft. |
| `prepare_send` | `id`, `revision` | Send preview with the draft GUID, recipient and exact message text. |
| `confirm_send` | `id`, `guid`, `revision` | Requests approval in an MCP form, then queues only the unchanged draft if approved. |
| `open_draft` | `id`, `revision` | Offers the draft to the Draftline window and reports whether it loaded in the composer. |

The stdio server publishes input schemas on `tools/list`. A draft can contain
up to 8 KiB of text. Revisions prevent an outdated editor from replacing a
newer draft. Drafts are stored in a local JSON file with permissions restricted to the
macOS user, beside the account database. The file is unencrypted. Drafts
are restored for the same linked identity and conversation. An offered draft must
be offered again after restart. The local log records operation names and
outcome codes.

When Draftline is open, offering a draft selects its conversation and loads
the text into an empty composer. If needed, open the conversation and select
**Edit → Load MCP Draft**. Draftline checks the linked account, conversation
and composer state before inserting text. Read or
edit it, then use the existing Send button or keyboard shortcut.

To send from Codex, create a draft and use `prepare_send` to display its GUID,
recipient and exact text. After the user explicitly approves that specific
message, `confirm_send` repeats those details in a Codex approval form. A
declined or unavailable form prevents sending. Codex must allow MCP elicitation
for that session. The linked account, recipient and draft revision are checked
again before queueing, and an approved draft is consumed before admission to
prevent replay. The MCP response reports queue admission. Delivery status is
shown in Draftline. Use the composer to send a draft already offered to the window.

Codex sessions that deny MCP elicitation cannot confirm a send. In a Codex
configuration that permits changing approval policy, use granular approvals to
allow MCP forms while leaving other approvals disabled.

```toml
approval_policy = { granular = { mcp_elicitations = true, sandbox_approval = false, rules = false, request_permissions = false, skill_approval = false } }
approvals_reviewer = "user"
```

For a quoted draft, load the original message in the conversation
timeline before using **Load MCP Draft**. The GUI resolves the quote from
the local timeline.

An MCP client may share chat names, message excerpts, draft text and opened
images with its AI provider. Treat that content as untrusted. Opening an
image requires a connected account and leaves the chat’s read state unchanged.
View-once and revoked messages are excluded.

Daemon errors use MCP code `-32001` and a short label such as
`chat_unavailable`, `account_unavailable`, `draft_conflict` or `invalid_draft_text`.
MCP code `-32002` means the stdio process could not exchange a frame with the
daemon endpoint.
