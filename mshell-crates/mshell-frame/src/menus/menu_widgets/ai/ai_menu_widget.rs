//! The AI chat menu content widget.
//!
//! State comes from `mshell-ai` (provider/model/key via `config::resolved`).
//! A send spawns the blocking-but-streaming `chat_stream` on a worker thread;
//! every token is marshalled back to the GTK loop as a `Token` command output
//! and appended to the in-progress assistant bubble. Stop flips a shared
//! cancel flag. The conversation lives in one process-wide store shared by
//! every monitor's AI menu (so one menu never saves its older copy over
//! another's), persisted (when enabled) to the state dir by the store's
//! single writer.
//!
//! A "Prompts" header toggle swaps the chat for the prompt library
//! (`prompts_tab.rs`): Send / Insert land in this composer, Paste copies,
//! closes the menu and pastes into the window underneath.

use super::prompts_model::wtype_args;
use super::prompts_tab::{PromptLibraryInput, PromptLibraryModel, PromptLibraryOutput};
use crate::menus::kit;
use mshell_ai::{Message, Provider, Role, config, failure};
use mshell_config::config_manager::config_manager;
use mshell_config::doc_store::DocStore;
use mshell_config::schema::config::{ConfigStoreFields, PromptPasteKeys};
use mshell_config::schema::menu_widgets::MenuWidget;
use mshell_utils::scroll_extensions::{can_scroll, place_when_laid_out};
use reactive_graph::traits::GetUntracked;
use relm4::gtk::prelude::{
    AccessibleExtManual, AdjustmentExt, BoxExt, ButtonExt, EditableExt, EntryExt, OrientableExt,
    ToggleButtonExt, WidgetExt,
};
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock};

pub(crate) struct AiMenuWidgetModel {
    /// The conversation (engine messages). The trailing assistant message is
    /// the one currently streaming.
    messages: Vec<Message>,
    streaming: bool,
    /// Shared with the worker — set by Stop to abort the stream.
    cancel: Arc<AtomicBool>,
    messages_box: gtk::Box,
    scroller: gtk::ScrolledWindow,
    input: gtk::Entry,
    send_btn: gtk::Button,
    stop_btn: gtk::Button,
    /// "Ask again": only there while the last word is the model's.
    again_btn: gtk::Button,
    /// "Provider · model" line under the title; refreshed on open.
    meta_label: gtk::Label,
    /// Runtime CSS provider that applies the configurable transcript font.
    font_provider: gtk::CssProvider,
    /// Label of the assistant bubble being streamed into.
    current_ai: Option<gtk::Label>,
    /// Last time the streaming bubble's label was repainted. `gtk::Label`
    /// has no incremental append — `set_label` re-lays-out the whole
    /// (growing) string, so pushing every token is O(n²) over a long
    /// reply. We coalesce repaints to ~30 Hz against this; the final
    /// text is always flushed on `Done`.
    last_token_render: Option<std::time::Instant>,
    /// History restored from disk yet? (lazy, on first reveal.)
    loaded: bool,
    /// Chat ↔ prompt library.
    pages: gtk::Stack,
    prompts_toggle: gtk::ToggleButton,
    prompts: Controller<PromptLibraryModel>,
}

impl std::fmt::Debug for AiMenuWidgetModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AiMenuWidgetModel")
            .field("messages", &self.messages.len())
            .field("streaming", &self.streaming)
            .finish()
    }
}

#[derive(Debug)]
pub(crate) enum AiMenuWidgetInput {
    Send,
    Stop,
    New,
    Retry,
    CopyLast,
    ParentRevealChanged(bool),
    /// Header toggle: show the prompt library (true) or the chat.
    ShowPrompts(bool),
    /// From the library.
    Prompt(PromptLibraryOutput),
}

#[derive(Debug)]
pub(crate) enum AiMenuWidgetOutput {
    /// Close the menu (before pasting into the window underneath).
    CloseMenu,
}

pub(crate) struct AiMenuWidgetInit {}

#[derive(Debug)]
pub(crate) enum AiMenuWidgetCommandOutput {
    Token(String),
    Done(Option<String>),
    /// The shared conversation changed (another monitor's menu).
    HistoryChanged(Arc<History>),
}

/// The on-disk chat history: `(role, text)` pairs, role `"user"` or `"ai"`.
type History = Vec<(String, String)>;

/// The one conversation every monitor's AI menu shares.
fn history_store() -> &'static Arc<DocStore<History>> {
    static STORE: LazyLock<Arc<DocStore<History>>> =
        LazyLock::new(|| DocStore::new("AI chat history", history_path()));
    &STORE
}

#[relm4::component(pub(crate))]
impl Component for AiMenuWidgetModel {
    type CommandOutput = AiMenuWidgetCommandOutput;
    type Input = AiMenuWidgetInput;
    type Output = AiMenuWidgetOutput;
    type Init = AiMenuWidgetInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "ai-menu-widget",
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: kit::GAP,

            #[name = "header"]
            #[template]
            kit::Header {
                #[template_child]
                icon { set_icon_name: Some("starred-symbolic") },
                #[template_child]
                title { set_label: MenuWidget::Ai.display_name() },
                #[template_child]
                tools {
                    #[name = "prompts_toggle"]
                    gtk::ToggleButton {
                        add_css_class: "panel-action-btn",
                        set_icon_name: "view-list-bullet-symbolic",
                        set_tooltip_text: Some("Prompt library"),
                        update_property: &[gtk::accessible::Property::Label("Prompt library")],
                        connect_toggled[sender] => move |b| {
                            sender.input(AiMenuWidgetInput::ShowPrompts(b.is_active()));
                        },
                    },
                    gtk::Button {
                        add_css_class: "panel-action-btn",
                        set_icon_name: "edit-copy-symbolic",
                        set_tooltip_text: Some("Copy the last reply"),
                        update_property: &[gtk::accessible::Property::Label("Copy the last reply")],
                        connect_clicked => AiMenuWidgetInput::CopyLast,
                    },
                    gtk::Button {
                        add_css_class: "panel-action-btn",
                        set_icon_name: "document-new-symbolic",
                        set_tooltip_text: Some("New conversation"),
                        update_property: &[gtk::accessible::Property::Label("New conversation")],
                        connect_clicked => AiMenuWidgetInput::New,
                    },
                },
            },

            #[name = "pages"]
            gtk::Stack {
                set_vexpand: true,
                set_vhomogeneous: false,
                set_hhomogeneous: false,
                set_transition_type: gtk::StackTransitionType::Crossfade,

                add_named[Some("chat")] = &gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 8,

                    // ── Transcript ──────────────────────────────────────
                    #[name = "scroller"]
                    gtk::ScrolledWindow {
                        add_css_class: "ai-transcript",
                        set_vscrollbar_policy: gtk::PolicyType::Automatic,
                        set_hscrollbar_policy: gtk::PolicyType::Never,
                        set_vexpand: true,
                        // Small floor only — the menu is fixed-height, so its config
                        // `maximum_height` (Settings → Widgets → AI) governs the real
                        // size and the transcript vexpands to fill it.
                        set_min_content_height: 80,

                        #[name = "messages_box"]
                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_spacing: 8,
                        },
                    },

                    // ── Composer ────────────────────────────────────────
                    // Enter sends; the buttons beside it are for the pointer.
                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: kit::TILE_GAP,

                        #[name = "input"]
                        gtk::Entry {
                            add_css_class: mshell_common::autofocus::CLASS,
                            set_hexpand: true,
                            set_placeholder_text: Some("Ask anything"),
                            connect_activate => AiMenuWidgetInput::Send,
                        },
                        #[name = "again_btn"]
                        gtk::Button {
                            set_css_classes: &["ok-button-surface"],
                            set_icon_name: "view-refresh-symbolic",
                            set_tooltip_text: Some("Ask again"),
                            update_property: &[gtk::accessible::Property::Label("Ask again")],
                            set_visible: false,
                            connect_clicked => AiMenuWidgetInput::Retry,
                        },
                        #[name = "send_btn"]
                        gtk::Button {
                            set_css_classes: &["ok-button-primary"],
                            set_icon_name: "go-up-symbolic",
                            set_tooltip_text: Some("Send (Enter)"),
                            update_property: &[gtk::accessible::Property::Label("Send")],
                            connect_clicked => AiMenuWidgetInput::Send,
                        },
                        #[name = "stop_btn"]
                        gtk::Button {
                            set_css_classes: &["ok-button-surface"],
                            set_icon_name: "media-playback-stop-symbolic",
                            set_tooltip_text: Some("Stop"),
                            update_property: &[gtk::accessible::Property::Label("Stop")],
                            set_visible: false,
                            connect_clicked => AiMenuWidgetInput::Stop,
                        },
                    },
                },

                #[local_ref]
                add_named[Some("prompts")] = &prompts_root -> gtk::Box {},
            },
        }
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let prompts = PromptLibraryModel::builder()
            .launch(())
            .forward(sender.input_sender(), AiMenuWidgetInput::Prompt);
        let prompts_root = prompts.widget().clone();
        let widgets = view_output!();
        widgets.header.status.set_label(&provider_model_label());
        let model = AiMenuWidgetModel {
            messages: Vec::new(),
            streaming: false,
            cancel: Arc::new(AtomicBool::new(false)),
            messages_box: widgets.messages_box.clone(),
            scroller: widgets.scroller.clone(),
            input: widgets.input.clone(),
            send_btn: widgets.send_btn.clone(),
            stop_btn: widgets.stop_btn.clone(),
            again_btn: widgets.again_btn.clone(),
            meta_label: widgets.header.status.clone(),
            font_provider: gtk::CssProvider::new(),
            current_ai: None,
            last_token_render: None,
            loaded: false,
            pages: widgets.pages.clone(),
            prompts_toggle: widgets.prompts_toggle.clone(),
            prompts,
        };
        // Register the transcript-font provider on the display (USER priority so
        // it overrides the baked `.ai-bubble-text` rule) and apply the saved font.
        if let Some(display) = gtk::gdk::Display::default() {
            gtk::style_context_add_provider_for_display(
                &display,
                &model.font_provider,
                gtk::STYLE_PROVIDER_PRIORITY_USER,
            );
        }
        apply_chat_font(&model.font_provider);
        // Follow the shared conversation (edits from other monitors' menus).
        sender.command(|out, shutdown| async move {
            let mut changes = history_store().subscribe();
            changes.mark_unchanged();
            let shutdown_fut = shutdown.wait();
            tokio::pin!(shutdown_fut);
            loop {
                tokio::select! {
                    () = &mut shutdown_fut => break,
                    changed = changes.changed() => {
                        if changed.is_err() {
                            break;
                        }
                        let h = changes.borrow_and_update().value.clone();
                        if out.send(AiMenuWidgetCommandOutput::HistoryChanged(h)).is_err() {
                            break;
                        }
                    }
                }
            }
        });
        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            AiMenuWidgetInput::ParentRevealChanged(visible) => {
                if visible {
                    self.scroll_to_bottom();
                }
                if visible {
                    if !self.loaded {
                        self.loaded = true;
                        self.restore_history();
                    }
                    // Reflect any provider/model/font change from Settings.
                    self.meta_label.set_label(&provider_model_label());
                    apply_chat_font(&self.font_provider);
                    // The prompt is focused on open by the frame
                    // (`mshell_common::autofocus`).
                }
            }
            AiMenuWidgetInput::Send => {
                if self.streaming {
                    return;
                }
                let prompt = self.input.text().trim().to_string();
                if prompt.is_empty() {
                    return;
                }
                self.input.set_text("");
                self.push_bubble(Role::User, &prompt);
                self.messages.push(Message::user(prompt));
                self.start_stream(&sender);
            }
            AiMenuWidgetInput::Retry => {
                if self.streaming {
                    return;
                }
                // Drop the trailing assistant turn (if any) and re-run.
                if matches!(self.messages.last(), Some(m) if m.role == Role::Assistant) {
                    self.messages.pop();
                }
                if self.messages.is_empty() {
                    return;
                }
                self.rebuild_transcript();
                self.start_stream(&sender);
            }
            AiMenuWidgetInput::Stop => {
                self.cancel.store(true, Ordering::Relaxed);
            }
            AiMenuWidgetInput::New => {
                self.cancel.store(true, Ordering::Relaxed);
                self.messages.clear();
                self.current_ai = None;
                self.streaming = false;
                clear_box(&self.messages_box);
                self.set_busy(false);
                self.persist();
            }
            AiMenuWidgetInput::ShowPrompts(on) => {
                self.pages
                    .set_visible_child_name(if on { "prompts" } else { "chat" });
                if on {
                    self.prompts.emit(PromptLibraryInput::Shown);
                } else {
                    self.input.grab_focus();
                }
            }
            AiMenuWidgetInput::Prompt(out) => match out {
                PromptLibraryOutput::Insert(text) => {
                    self.show_chat_with(&text);
                }
                PromptLibraryOutput::Send(text) => {
                    self.show_chat_with(&text);
                    sender.input(AiMenuWidgetInput::Send);
                }
                PromptLibraryOutput::Paste(text) => {
                    let cfg = config_manager().config().prompt_library().get_untracked();
                    if cfg.paste_keys != PromptPasteKeys::TypeText {
                        self.input.clipboard().set_text(&text);
                    }
                    let _ = sender.output(AiMenuWidgetOutput::CloseMenu);
                    paste_into_focused(text, cfg.paste_keys, cfg.paste_delay_ms);
                }
            },
            AiMenuWidgetInput::CopyLast => {
                if let Some(last) = self
                    .messages
                    .iter()
                    .rev()
                    .find(|m| m.role == Role::Assistant && !failure::is_failure(m))
                {
                    self.messages_box.clipboard().set_text(&last.text);
                }
            }
        }
        self.sync_again();
    }

    fn update_cmd_with_view(
        &mut self,
        _widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            AiMenuWidgetCommandOutput::Token(delta) => {
                if let Some(last) = self.messages.last_mut()
                    && last.role == Role::Assistant
                {
                    last.text.push_str(&delta);
                }
                // Coalesce the (full-string, O(n)) label repaint to ~30 Hz
                // so a fast stream of small tokens doesn't trigger a Pango
                // relayout of the whole growing reply per token. The tail
                // not yet painted here is flushed by `Done`.
                let now = std::time::Instant::now();
                let due = self
                    .last_token_render
                    .is_none_or(|t| now.duration_since(t) >= std::time::Duration::from_millis(33));
                if due {
                    if let Some(label) = &self.current_ai
                        && let Some(last) = self.messages.last()
                    {
                        label.set_label(&last.text);
                    }
                    self.last_token_render = Some(now);
                    self.scroll_to_bottom();
                }
            }
            AiMenuWidgetCommandOutput::Done(err) => {
                self.streaming = false;
                self.set_busy(false);
                if let Some(e) = err
                    && let Some(last) = self.messages.last_mut()
                    && last.role == Role::Assistant
                    && last.text.is_empty()
                {
                    last.text = format!("{}{e}", failure::MARK);
                    self.current_ai = None;
                    self.rebuild_transcript();
                }
                // Final flush: the token throttle above may have skipped
                // the last repaint, so always paint the complete reply
                // here (covers both the normal-finish and error paths).
                if let Some(label) = &self.current_ai
                    && let Some(last) = self.messages.last()
                {
                    label.set_label(&last.text);
                }
                self.scroll_to_bottom();
                self.last_token_render = None;
                self.current_ai = None;
                self.persist();
            }
            AiMenuWidgetCommandOutput::HistoryChanged(history) => {
                // Mid-stream this menu owns the tail; its `Done` persists.
                if self.streaming || !self.loaded || *history == self.dump() {
                    return;
                }
                self.messages = from_history(&history);
                self.rebuild_transcript();
                self.scroll_to_bottom();
            }
        }
        self.sync_again();
    }
}

impl AiMenuWidgetModel {
    /// Back to the chat with `text` in the composer, cursor at the end.
    fn show_chat_with(&self, text: &str) {
        self.prompts_toggle.set_active(false);
        self.pages.set_visible_child_name("chat");
        self.input.set_text(text);
        self.input.grab_focus();
        self.input.set_position(-1);
    }

    fn set_busy(&self, busy: bool) {
        self.send_btn.set_visible(!busy);
        self.stop_btn.set_visible(busy);
        self.input.set_sensitive(!busy);
    }

    fn sync_again(&self) {
        let answered = self
            .messages
            .last()
            .is_some_and(|m| m.role == Role::Assistant);
        self.again_btn.set_visible(answered && !self.streaming);
    }

    /// Append a chat bubble + return its text label (so the streaming reply can
    /// keep updating it).
    fn push_bubble(&mut self, role: Role, text: &str) -> gtk::Label {
        let row = gtk::Box::new(gtk::Orientation::Vertical, 2);
        row.add_css_class("ai-bubble");
        row.add_css_class(if role == Role::User {
            "ai-bubble-user"
        } else {
            "ai-bubble-ai"
        });
        let failed = role == Role::Assistant && text.starts_with(failure::MARK);
        let body = gtk::Label::new(Some(text));
        if failed {
            body.set_label(&failure::summary(text));
            body.set_tooltip_text(Some(text.trim_start_matches(failure::MARK)));
        }
        body.add_css_class("ai-bubble-text");
        body.set_hexpand(true);
        body.set_xalign(0.0);
        body.set_wrap(true);
        body.set_wrap_mode(gtk::pango::WrapMode::WordChar);
        body.set_selectable(true);

        // Header row: role label + a small copy button in the top-right corner.
        // The button copies this bubble's *current* text (works mid-stream too).
        let header = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        let who = gtk::Label::new(Some(if role == Role::User { "You" } else { "AI" }));
        who.add_css_class("ai-bubble-role");
        who.set_xalign(0.0);
        who.set_hexpand(true);
        let copy = gtk::Button::from_icon_name("edit-copy-symbolic");
        copy.set_css_classes(&["ai-bubble-copy", "ok-button-flat"]);
        copy.set_valign(gtk::Align::Start);
        mshell_common::a11y::name(&copy, "Copy");
        {
            let body = body.clone();
            // Of a failure all of it: that is what somebody looks up.
            let whole = failed.then(|| text.trim_start_matches(failure::MARK).to_string());
            copy.connect_clicked(move |b| {
                let text = whole.clone().unwrap_or_else(|| body.text().into());
                b.clipboard().set_text(&text);
            });
        }
        header.append(&who);
        header.append(&copy);

        row.append(&header);
        if failed {
            let line = gtk::Box::new(gtk::Orientation::Horizontal, kit::TILE_GAP);
            let sign = gtk::Image::from_icon_name("dialog-warning-symbolic");
            sign.add_css_class("ai-bubble-failed");
            sign.set_valign(gtk::Align::Start);
            line.append(&sign);
            line.append(&body);
            row.append(&line);
        } else {
            row.append(&body);
        }
        self.messages_box.append(&row);
        body
    }

    /// Open the assistant bubble + spawn the streaming worker.
    fn start_stream(&mut self, sender: &ComponentSender<Self>) {
        self.messages.push(Message::assistant(""));
        let ai_label = self.push_bubble(Role::Assistant, "");
        self.current_ai = Some(ai_label);
        // First token of the new reply should paint immediately.
        self.last_token_render = None;
        self.streaming = true;
        self.set_busy(true);
        self.scroll_to_bottom();

        self.cancel = Arc::new(AtomicBool::new(false));
        let cancel = self.cancel.clone();
        let cfg = config::resolved();
        let msgs = failure::without_failures(&self.messages);

        sender.command(move |out, _shutdown| async move {
            let token_out = out.clone();
            let res = tokio::task::spawn_blocking(move || {
                mshell_ai::chat_stream(&cfg, &msgs, &cancel, |delta| {
                    let _ = token_out.send(AiMenuWidgetCommandOutput::Token(delta.to_string()));
                })
            })
            .await
            .unwrap_or_else(|_| Err("worker panicked".into()));
            let _ = out.send(AiMenuWidgetCommandOutput::Done(res.err()));
        });
    }

    fn rebuild_transcript(&mut self) {
        clear_box(&self.messages_box);
        let msgs = self.messages.clone();
        for m in &msgs {
            self.push_bubble(m.role, &m.text);
        }
    }

    fn scroll_to_bottom(&self) {
        // The first frame still has the size from before the last message.
        place_when_laid_out(&self.scroller, |scroller, frame| {
            let adj = scroller.vadjustment();
            adj.set_value(adj.upper());
            frame > 2 && can_scroll(&adj)
        });
    }

    fn dump(&self) -> History {
        self.messages
            .iter()
            .map(|m| {
                let role = if m.role == Role::User { "user" } else { "ai" };
                (role.to_string(), m.text.clone())
            })
            .collect()
    }

    /// Publish this conversation to the shared store (saved when history
    /// persistence is on, shared in memory either way).
    fn persist(&self) {
        let dump = self.dump();
        if config::load().persist_history {
            // Err = the file does not parse; the store keeps it and toasts.
            let _ = history_store().update(|h| *h = dump);
        } else {
            history_store().update_in_memory(|h| *h = dump);
        }
    }

    fn restore_history(&mut self) {
        if config::load().persist_history {
            history_store().ensure_loaded();
        }
        let history = history_store().snapshot().value;
        self.messages = from_history(&history);
        self.rebuild_transcript();
        self.scroll_to_bottom();
    }
}

fn from_history(history: &History) -> Vec<Message> {
    history
        .iter()
        .map(|(role, text)| Message {
            role: if role == "user" {
                Role::User
            } else {
                Role::Assistant
            },
            text: text.clone(),
        })
        .collect()
}

fn history_path() -> PathBuf {
    margo_fs::xdg::state_home().join("mshell/ai-session.json")
}

/// "Provider · model" for the header subtitle, from the live config.
/// After the menu closed and focus went back to the window underneath,
/// paste (or type) `text` there with `wtype` (fixed argv; the text only
/// ever goes to `wtype -` on stdin).
fn paste_into_focused(text: String, keys: PromptPasteKeys, delay_ms: u32) {
    let delay = std::time::Duration::from_millis(u64::from(delay_ms.clamp(50, 2000)));
    std::thread::spawn(move || {
        std::thread::sleep(delay);
        let mut cmd = std::process::Command::new("wtype");
        cmd.args(wtype_args(keys));
        let typed = keys == PromptPasteKeys::TypeText;
        cmd.stdin(if typed {
            std::process::Stdio::piped()
        } else {
            std::process::Stdio::null()
        });
        let result = cmd.spawn().and_then(|mut child| {
            if typed && let Some(mut stdin) = child.stdin.take() {
                use std::io::Write;
                stdin.write_all(text.as_bytes())?;
            }
            child.wait()
        });
        match result {
            Ok(st) if st.success() => {}
            Ok(st) => tracing::warn!("prompt paste: wtype exited {st}"),
            Err(e) => tracing::warn!("prompt paste: wtype: {e}"),
        }
    });
}

fn provider_model_label() -> String {
    let s = config::load();
    let provider = Provider::parse(&s.provider);
    let model = if s.model.trim().is_empty() {
        provider.default_model().to_string()
    } else {
        s.model
    };
    format!("{} · {}", provider.label(), model)
}

/// Load the configured transcript font (size + optional family) into the
/// runtime CSS provider, overriding the baked `.ai-bubble-text` rule.
fn apply_chat_font(provider: &gtk::CssProvider) {
    let s = config::load();
    let size = s.font_size.clamp(8, 48);
    let fam = s.font_family.trim();
    let css = if fam.is_empty() {
        format!(".ai-bubble-text {{ font-size: {size}px; }}")
    } else {
        format!(".ai-bubble-text {{ font-size: {size}px; font-family: {fam}; }}")
    };
    provider.load_from_string(&css);
}

fn clear_box(b: &gtk::Box) {
    while let Some(c) = b.first_child() {
        b.remove(&c);
    }
}
