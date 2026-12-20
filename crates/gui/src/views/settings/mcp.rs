use gpui::{App, ClipboardItem, Entity, IntoElement, ParentElement, Styled, div};
use gpui_component::{ActiveTheme as _, Disableable as _};
use gpui_component::{button::Button, checkbox::Checkbox};

use crate::app::WhatsAppApp;
use crate::theme::Metrics;

pub(super) fn render(
    app: &WhatsAppApp,
    entity: Entity<WhatsAppApp>,
    metrics: Metrics,
    cx: &App,
) -> impl IntoElement + use<> {
    let enabled = oxidezap_ipc::mcp::enabled_account().is_some();
    let connected = app.settings(cx).and_then(|state| state.mcp_connected);
    let toggle = entity.clone();
    div()
        .flex()
        .flex_col()
        .gap(metrics.space_xl())
        .child(
            Checkbox::new("mcp-enabled")
                .label(crate::tr!(McpEnabled))
                .checked(enabled)
                .disabled(!enabled && !app.can_enable_mcp())
                .on_click(move |checked, _, cx| {
                    toggle.update(cx, |app, cx| app.set_mcp_enabled(*checked, cx));
                }),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(metrics.space_md())
                .p(metrics.space_lg())
                .rounded(metrics.radius_lg())
                .border_1()
                .border_color(cx.theme().border)
                .child(crate::tr!(McpClients))
                .child(div().text_color(cx.theme().muted_foreground).child(
                    match (enabled, connected) {
                        (true, Some(true)) => crate::tr!(McpCodexConnected),
                        (_, Some(false)) | (false, _) => crate::tr!(McpCodexDisconnected),
                        _ => crate::tr!(McpConnectionUnknown),
                    },
                ))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(metrics.space_md())
                        .child(
                            Button::new("mcp-check")
                                .label(crate::tr!(McpCheckConnection))
                                .on_click(move |_, _, cx| {
                                    entity.update(cx, |app, cx| app.check_codex_connection(cx))
                                }),
                        )
                        .child(
                            Button::new("mcp-copy")
                                .label(crate::tr!(McpCopyCodexConfig))
                                .on_click(|_, _, cx| {
                                    if let Ok(path) = std::env::current_exe()
                                        && let Ok(command) = serde_json::to_string(
                                            &path.with_file_name("draftline-mcp"),
                                        )
                                    {
                                        cx.write_to_clipboard(ClipboardItem::new_string(format!(
                                            "[mcp_servers.draftline-mcp]\ncommand = {command}\n\n[mcp_servers.draftline-mcp.env]\nDRAFTLINE_MCP_CLIENT = \"codex\"\n"
                                        )));
                                    }
                                }),
                        ),
                ),
        )
}
