use gpui::{AppContext, Context, WeakEntity};
use oxidezap_ipc::mcp::{Draft, Request, Response};

use super::{WhatsAppApp, notices::Tone};

impl WhatsAppApp {
    pub(crate) fn can_enable_mcp(&self) -> bool {
        self.client.is_some() && self.account_jid.is_some()
    }

    pub(crate) fn set_mcp_enabled(&mut self, checked: bool, cx: &mut Context<Self>) {
        let account = if checked {
            let Some(client) = self.client.as_ref().filter(|_| self.can_enable_mcp()) else {
                return;
            };
            Some(oxidezap_ipc::mcp::EnabledAccount {
                id: client.account().get(),
                identity: self.account_jid.clone().unwrap_or_default(),
            })
        } else {
            None
        };
        if oxidezap_ipc::mcp::set_enabled_account(account).is_err() {
            self.notify_user(crate::tr!(McpPermissionUpdateFailed), Tone::Problem, cx);
        }
        self.check_codex_connection(cx);
    }

    pub(crate) fn check_codex_connection(&mut self, cx: &mut Context<Self>) {
        let read =
            cx.background_spawn(async move { oxidezap_ipc::exchange_mcp(Request::LocalStatus) });
        cx.spawn(async move |entity: WeakEntity<Self>, cx| {
            let result = read.await;
            let _ = entity.update(cx, |app, cx| {
                let connected = match result {
                    Ok(Response::Ok { data }) => data["codex_connected"].as_bool(),
                    _ => None,
                };
                app.settings.update(cx, |state, cx| {
                    state.update_mcp_status(connected);
                    cx.notify();
                });
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(super) fn open_mcp_draft(
        &mut self,
        chat: String,
        id: u64,
        revision: u64,
        cx: &mut Context<Self>,
    ) {
        if self.chat_named(&chat).is_none() {
            return;
        }
        self.fetch_mcp_draft(chat, Some((id, revision)), cx);
    }

    pub(super) fn load_mcp_draft(&mut self, cx: &mut Context<Self>) {
        if let Some(chat) = self.visible_chat.clone() {
            self.fetch_mcp_draft(chat, None, cx);
        }
    }

    fn fetch_mcp_draft(
        &mut self,
        chat: String,
        automatic: Option<(u64, u64)>,
        cx: &mut Context<Self>,
    ) {
        let Some(client) = self.client.as_ref() else {
            return;
        };
        let Some(account_jid) = self.account_jid.clone() else {
            return;
        };
        let Some(window) = self.modal_window else {
            return;
        };
        let account_id = client.account();
        let epoch = self.incoming_file_epoch;
        let selected_chat = self.selected_chat.clone();
        let request = Request::LoadOfferedDraft {
            account_id: account_id.get(),
            account_jid: account_jid.clone(),
            chat: chat.clone(),
        };
        let read = cx.background_spawn(async move { oxidezap_ipc::exchange_mcp(request) });
        cx.spawn(async move |entity: WeakEntity<Self>, cx| {
            let result = read.await;
            let _ = window.update(cx, |_, window, cx| {
                let _ = entity.update(cx, |app, cx| {
                    if app.selected_chat != selected_chat
                        || app.incoming_file_epoch != epoch
                        || app.client.as_ref().map(|client| client.account()) != Some(account_id)
                        || app.account_jid() != Some(account_jid.as_str())
                    {
                        return;
                    }
                    let draft = match result {
                        Ok(Response::Ok { data }) => {
                            serde_json::from_value::<Draft>(data["draft"].clone()).ok()
                        }
                        _ => None,
                    };
                    let Some(draft) = draft.filter(|draft| {
                        draft.chat == chat
                            && automatic.is_none_or(|version| version == (draft.id, draft.revision))
                    }) else {
                        if automatic.is_none() {
                            app.notify_user(crate::tr!(NoMcpDraftReady), Tone::Problem, cx);
                        }
                        return;
                    };
                    if automatic.is_some() && app.selected_chat.as_deref() != Some(chat.as_str()) {
                        if app.drafts.get(&chat).is_some_and(|text| !text.is_empty())
                            || app.edit_draft.is_some()
                            || app.reply_to.is_some()
                            || app.incoming_files_busy()
                        {
                            app.notify_user(crate::tr!(McpComposerBusy), Tone::Problem, cx);
                            return;
                        }
                        if let Some(message_id) = draft.reply_to.as_deref()
                            && !app.find_chat(&chat).is_some_and(|target| {
                                target
                                    .messages
                                    .iter()
                                    .any(|message| message.id == message_id)
                            })
                        {
                            app.notify_user(crate::tr!(McpQuoteMissing), Tone::Problem, cx);
                            return;
                        }
                        app.select_chat(chat.clone(), super::ChatOpen::Restore, window, cx);
                        app.navigate_to_chat();
                        app.ensure_input_area(window, cx);
                    }
                    if app.selected_chat.as_deref() != Some(chat.as_str())
                        || (automatic.is_none()
                            && app.visible_chat.as_deref() != Some(chat.as_str()))
                    {
                        return;
                    };
                    let Some(composer) = app.input_area.as_ref() else {
                        return;
                    };
                    if app.edit_draft.is_some()
                        || app.reply_to.is_some()
                        || app.incoming_files_busy()
                        || !composer.read(cx).is_empty_for_mcp(cx)
                    {
                        app.notify_user(crate::tr!(McpComposerBusy), Tone::Problem, cx);
                        return;
                    }
                    let composer = composer.clone();
                    if let Some(message_id) = draft.reply_to.as_deref() {
                        if !app.selected_chat_data().is_some_and(|chat| {
                            chat.messages.iter().any(|msg| msg.id == message_id)
                        }) {
                            app.notify_user(crate::tr!(McpQuoteMissing), Tone::Problem, cx);
                            return;
                        }
                        app.begin_reply(message_id, window, cx);
                        if app.reply_to.as_ref().map(|quote| quote.message_id.as_str())
                            != Some(message_id)
                        {
                            return;
                        }
                    }
                    composer.update(cx, |view, cx| {
                        view.swap_text(&draft.text, window, cx);
                    });
                    app.focus_composer(window, cx);
                    let applied = Request::DraftApplied {
                        id: draft.id,
                        revision: draft.revision,
                        chat,
                    };
                    cx.background_spawn(async move {
                        let _ = oxidezap_ipc::exchange_mcp(applied);
                    })
                    .detach();
                });
            });
        })
        .detach();
    }
}
