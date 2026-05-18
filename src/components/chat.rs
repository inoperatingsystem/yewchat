use serde::{Deserialize, Serialize};
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_agent::{Bridge, Bridged};

use crate::{User, services::websocket::WebsocketService};
use crate::services::event_bus::EventBus;

pub enum Msg {
    HandleMsg(String),
    SubmitMessage,
    ToggleProfile,
    ChangeAvatarStyle(String),
}

#[derive(Deserialize)]
struct MessageData {
    from: String,
    message: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MsgTypes {
    Users,
    Register,
    Message,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WebSocketMessage {
    message_type: MsgTypes,
    data_array: Option<Vec<String>>,
    data: Option<String>,
}

#[derive(Clone)]
struct UserProfile {
    name: String,
    avatar: String,
}

/// Random creative statuses for users
fn get_creative_status(name: &str) -> &'static str {
    let statuses = [
        "Browsing the cyber-webs...",
        "AFK: Petting a space cat 🐱",
        "Quantifying the universe...",
        "Compiling thoughts...",
        "Debugging reality...",
        "In a parallel thread...",
        "Streaming consciousness...",
        "Riding a photon beam 🌟",
        "Encrypting emotions...",
        "Refactoring life choices...",
    ];
    // Deterministic pick based on name length
    let idx = name.len() % statuses.len();
    statuses[idx]
}

/// Returns `None` for unknown commands.
/// Returns `Some(&'static str)` — no heap allocation per call.
fn process_slash_command(input: &str) -> Option<&'static str> {
    match input.trim() {
        "/shrug"     => Some("¯\\_(ツ)_/¯"),
        "/tableflip" => Some("(╯°□°)╯︵ ┻━┻"),
        "/unflip"    => Some("┬─┬ノ( º _ ºノ)"),
        "/lenny"     => Some("( ͡° ͜ʖ ͡°)"),
        "/dance"     => Some("https://media.giphy.com/media/l0MYt5jPR6QX5pnqM/giphy.gif"),
        "/party"     => Some("🎉🥳🎊 PARTY TIME! 🎊🥳🎉"),
        "/wave"      => Some("👋 *waves enthusiastically*"),
        "/rocket"    => Some("🚀🚀🚀 TO THE MOON! 🌙"),
        "/coffee"    => Some("☕ *sips coffee contemplatively*"),
        "/help"      => Some("Available commands: /shrug /tableflip /unflip /lenny /dance /party /wave /rocket /coffee"),
        _            => None,
    }
}

/// Static list of available avatar styles — no heap allocation per render.
const AVATAR_STYLES: &[(&str, &str)] = &[
    ("bottts",              "Robots"),
    ("adventurer-neutral", "Adventurer"),
    ("identicon",          "Identicon"),
    ("micah",              "Micah"),
    ("miniavs",            "Miniavs"),
    ("open-peeps",         "Open Peeps"),
];

pub struct Chat {
    users: Vec<UserProfile>,
    chat_input: NodeRef,
    wss: WebsocketService,
    messages: Vec<MessageData>,
    _producer: Box<dyn Bridge<EventBus>>,
    show_profile: bool,
    avatar_style: String,
    /// Cached at create() — username never changes after login.
    username: String,
}
impl Component for Chat {
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        let (user, _) = ctx
            .link()
            .context::<User>(Callback::noop())
            .expect("context to be set");
        let wss = WebsocketService::new();
        let username = user.username.borrow().clone();

        let message = WebSocketMessage {
            message_type: MsgTypes::Register,
            data: Some(username.to_string()),
            data_array: None,
        };

        if let Ok(_) = wss
            .tx
            .clone()
            .try_send(serde_json::to_string(&message).unwrap())
        {
            log::debug!("message sent successfully");
        }

        Self {
            users: vec![],
            messages: vec![],
            chat_input: NodeRef::default(),
            wss,
            _producer: EventBus::bridge(ctx.link().callback(Msg::HandleMsg)),
            show_profile: false,
            avatar_style: "bottts".to_string(),
            username,
        }
    }

    fn update(&mut self, _ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::HandleMsg(s) => {
                let msg: WebSocketMessage = match serde_json::from_str(&s) {
                    Ok(m) => m,
                    Err(e) => {
                        log::error!("Failed to parse WebSocket message: {:?}", e);
                        return false;
                    }
                };
                match msg.message_type {
                    MsgTypes::Users => {
                        let users_from_message = msg.data_array.unwrap_or_default();
                        self.users = users_from_message
                            .iter()
                            .map(|u| UserProfile {
                                name: u.into(),
                                avatar: format!(
                                    "https://api.dicebear.com/9.x/{}/svg?seed={}",
                                    self.avatar_style, u
                                )
                                .into(),
                            })
                            .collect();
                        return true;
                    }
                    MsgTypes::Message => {
                        let message_data: MessageData = match serde_json::from_str(&msg.data.unwrap_or_default()) {
                            Ok(d) => d,
                            Err(e) => {
                                log::error!("Failed to parse message data: {:?}", e);
                                return false;
                            }
                        };
                        self.messages.push(message_data);
                        return true;
                    }
                    _ => {
                        return false;
                    }
                }
            }
            Msg::SubmitMessage => {
                let input = self.chat_input.cast::<HtmlInputElement>();
                if let Some(input) = input {
                    let raw_value = input.value();
                    // process_slash_command returns &'static str — no allocation
                    let final_value = match process_slash_command(&raw_value) {
                        Some(replacement) => replacement.to_string(),
                        None => raw_value,
                    };

                    let message = WebSocketMessage {
                        message_type: MsgTypes::Message,
                        data: Some(final_value),
                        data_array: None,
                    };
                    if let Err(e) = self
                        .wss
                        .tx
                        .clone()
                        .try_send(serde_json::to_string(&message).unwrap())
                    {
                        log::debug!("error sending to channel: {:?}", e);
                    }
                    input.set_value("");
                };
                false
            }
            Msg::ToggleProfile => {
                self.show_profile = !self.show_profile;
                true
            }
            Msg::ChangeAvatarStyle(style) => {
                self.avatar_style = style.clone();
                // Re-generate avatar URLs for all current users
                for u in self.users.iter_mut() {
                    u.avatar = format!(
                        "https://api.dicebear.com/9.x/{}/svg?seed={}",
                        style, u.name
                    );
                }
                true
            }
        }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let submit = ctx.link().callback(|_| Msg::SubmitMessage);
        let toggle_profile = ctx.link().callback(|_| Msg::ToggleProfile);
        let close_profile = ctx.link().callback(|_| Msg::ToggleProfile);

        // Username is cached in self — no context lookup or allocation per render.
        let username = &self.username;

        // Empty state message
        let empty_state = if self.messages.is_empty() {
            html! {
                <div class="flex flex-col items-center justify-center h-full opacity-50 fade-in">
                    <svg width="64" height="64" viewBox="0 0 24 24" fill="none" class="mb-4 opacity-40">
                        <path d="M12 2C6.48 2 2 5.58 2 10c0 2.24 1.12 4.27 2.93 5.72L4 22l4.73-2.73C9.77 19.73 10.86 20 12 20c5.52 0 10-3.58 10-8S17.52 2 12 2z" fill="rgba(139,92,246,0.3)"/>
                        <circle cx="8" cy="10" r="1" fill="rgba(255,255,255,0.3)"/>
                        <circle cx="12" cy="10" r="1" fill="rgba(255,255,255,0.3)"/>
                        <circle cx="16" cy="10" r="1" fill="rgba(255,255,255,0.3)"/>
                    </svg>
                    <p class="text-gray-500 text-sm text-center px-4" style="font-family:'Outfit',sans-serif;">
                        {"The void is quiet... send a message to start the echo! 🌌"}
                    </p>
                    <p class="text-gray-600 text-xs mt-2" style="font-family:'Outfit',sans-serif;">
                        {"Try /help to see available slash commands"}
                    </p>
                </div>
            }
        } else {
            html! {}
        };

        // Profile panel overlay (rendered inside chat, no route change)
        let profile_panel = if self.show_profile {
            // AVATAR_STYLES is a const — no Vec allocation
            let current_avatar_url = format!(
                "https://api.dicebear.com/9.x/{}/svg?seed={}",
                self.avatar_style, username
            );
            let current_style = self.avatar_style.clone();
            let status = get_creative_status(username);

            html! {
                // Backdrop overlay
                <div class="fixed inset-0 flex items-center justify-center" style="z-index:50; background:rgba(0,0,0,0.5); backdrop-filter:blur(4px); -webkit-backdrop-filter:blur(4px);">
                    <div class="fade-in glass rounded-3xl p-8 w-full mx-4 flex flex-col gap-6" style="max-width:580px; max-height:85vh; overflow-y:auto;">

                        // Header
                        <div class="flex items-center justify-between">
                            <div class="flex items-center gap-3">
                                <svg width="24" height="24" viewBox="0 0 24 24" fill="none">
                                    <path d="M20 21v-2a4 4 0 00-4-4H8a4 4 0 00-4 4v2" stroke="#c084fc" stroke-width="2" stroke-linecap="round"/>
                                    <circle cx="12" cy="7" r="4" stroke="#c084fc" stroke-width="2"/>
                                </svg>
                                <h2 class="text-2xl font-bold shimmer-text" style="font-family:'Outfit',sans-serif;">
                                    {"Cosmic Profile"}
                                </h2>
                            </div>
                            <button onclick={close_profile} class="btn-glow rounded-xl px-3 py-2 text-sm text-white flex items-center gap-2"
                                style="background:rgba(139,92,246,0.2); border:1px solid rgba(139,92,246,0.3); font-family:'Outfit',sans-serif;">
                                <svg width="16" height="16" viewBox="0 0 24 24" fill="none">
                                    <path d="M18 6L6 18M6 6l12 12" stroke="white" stroke-width="2" stroke-linecap="round"/>
                                </svg>
                                {"Close"}
                            </button>
                        </div>

                        // Avatar preview
                        <div class="flex flex-col items-center gap-3">
                            <div class="relative">
                                <img class="w-24 h-24 rounded-full"
                                    style="border:3px solid rgba(139,92,246,0.5); box-shadow:0 0 30px rgba(139,92,246,0.3);"
                                    src={current_avatar_url} alt="Your avatar"/>
                                <div class="pulse-dot absolute" style="bottom:2px; right:2px; width:14px; height:14px;"></div>
                            </div>
                            <div class="text-center">
                                <h3 class="text-xl font-semibold text-white" style="font-family:'Outfit',sans-serif;">
                                    {username.clone()}
                                </h3>
                                <p class="text-sm mt-1" style="color:#94a3b8; font-family:'Outfit',sans-serif;">
                                    {status}
                                </p>
                            </div>
                        </div>

                        // Avatar Style Picker
                        <div class="glass-light rounded-2xl p-5">
                            <div class="flex items-center gap-2 mb-4">
                                <svg width="18" height="18" viewBox="0 0 24 24" fill="none">
                                    <rect x="3" y="3" width="7" height="7" rx="1" stroke="#a78bfa" stroke-width="2"/>
                                    <rect x="14" y="3" width="7" height="7" rx="1" stroke="#a78bfa" stroke-width="2"/>
                                    <rect x="3" y="14" width="7" height="7" rx="1" stroke="#a78bfa" stroke-width="2"/>
                                    <rect x="14" y="14" width="7" height="7" rx="1" stroke="#a78bfa" stroke-width="2"/>
                                </svg>
                                <h4 class="text-base font-semibold" style="color:#e2e8f0; font-family:'Outfit',sans-serif;">
                                    {"Avatar Sets"}
                                </h4>
                            </div>
                            <div class="grid grid-cols-3 gap-4">
                                {
                                    AVATAR_STYLES.iter().map(|(style, label)| {
                                        let style_str = style.to_string();
                                        let is_selected = current_style == style_str;
                                        let preview_url = format!(
                                            "https://api.dicebear.com/9.x/{}/svg?seed={}",
                                            style_str, username
                                        );
                                        let on_select = ctx.link().callback(move |_| {
                                            Msg::ChangeAvatarStyle(style_str.clone())
                                        });
                                        let border_style = if is_selected {
                                            "border:3px solid #8b5cf6; box-shadow:0 0 16px rgba(139,92,246,0.5); border-radius:50%;"
                                        } else {
                                            "border:3px solid transparent; border-radius:50%;"
                                        };
                                        let label_color = if is_selected {
                                            "color:#c084fc; font-family:'Outfit',sans-serif; font-weight:600;"
                                        } else {
                                            "color:#94a3b8; font-family:'Outfit',sans-serif;"
                                        };
                                        html! {
                                            <div onclick={on_select} class="flex flex-col items-center gap-2 cursor-pointer">
                                                <img class="avatar-option w-14 h-14"
                                                    style={border_style}
                                                    src={preview_url} alt={label.to_string()}/>
                                                <span class="text-xs" style={label_color}>
                                                    {label}
                                                </span>
                                            </div>
                                        }
                                    }).collect::<Html>()
                                }
                            </div>
                        </div>

                        // Slash commands cheat sheet
                        <div class="glass-light rounded-2xl p-5">
                            <div class="flex items-center gap-2 mb-4">
                                <svg width="18" height="18" viewBox="0 0 24 24" fill="none">
                                    <polyline points="16 18 22 12 16 6" stroke="#a78bfa" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
                                    <polyline points="8 6 2 12 8 18" stroke="#a78bfa" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
                                </svg>
                                <h4 class="text-base font-semibold" style="color:#e2e8f0; font-family:'Outfit',sans-serif;">
                                    {"Slash Commands"}
                                </h4>
                            </div>
                            <div class="grid grid-cols-2 gap-2">
                                {
                                    vec![
                                        ("/shrug", "¯\\_(ツ)_/¯"),
                                        ("/tableflip", "(╯°□°)╯︵ ┻━┻"),
                                        ("/unflip", "┬─┬ノ( º _ ºノ)"),
                                        ("/lenny", "( ͡° ͜ʖ ͡°)"),
                                        ("/dance", "Sends a dance GIF 💃"),
                                        ("/party", "🎉 Party time!"),
                                        ("/wave", "👋 Wave hello"),
                                        ("/rocket", "🚀 To the moon!"),
                                        ("/coffee", "☕ Coffee break"),
                                        ("/help", "Show all commands"),
                                    ].iter().map(|(cmd, desc)| {
                                        html! {
                                            <div class="flex items-center gap-2 px-3 py-2 rounded-lg" style="background:rgba(255,255,255,0.03);">
                                                <code class="text-xs font-mono px-1.5 py-0.5 rounded" style="background:rgba(139,92,246,0.2); color:#c084fc;">{cmd}</code>
                                                <span class="text-xs" style="color:#94a3b8; font-family:'Outfit',sans-serif;">{desc}</span>
                                            </div>
                                        }
                                    }).collect::<Html>()
                                }
                            </div>
                        </div>

                        // Footer
                        <div class="text-center">
                            <p class="text-xs" style="color:#64748b; font-family:'Outfit',sans-serif;">
                                {"Crafted with 💜 in Rust + WASM • YewChat v1.0"}
                            </p>
                        </div>
                    </div>
                </div>
            }
        } else {
            html! {}
        };

        html! {
            <div class="flex w-screen h-screen text-white" style="z-index:1; position:relative;">
                // Profile panel overlay (stays inside Chat, no route change)
                {profile_panel}

                // ===== SIDEBAR =====
                <div class="glass flex-none w-64 h-screen flex flex-col" style="border-right: 1px solid rgba(255,255,255,0.08);">
                    // Sidebar header
                    <div class="p-4 flex items-center gap-3" style="border-bottom: 1px solid rgba(255,255,255,0.08);">
                        // Users icon
                        <svg width="20" height="20" viewBox="0 0 24 24" fill="none">
                            <path d="M17 21v-2a4 4 0 00-4-4H5a4 4 0 00-4 4v2" stroke="#a78bfa" stroke-width="2" stroke-linecap="round"/>
                            <circle cx="9" cy="7" r="4" stroke="#a78bfa" stroke-width="2"/>
                            <path d="M23 21v-2a4 4 0 00-3-3.87M16 3.13a4 4 0 010 7.75" stroke="#c084fc" stroke-width="2" stroke-linecap="round"/>
                        </svg>
                        <span class="text-lg font-semibold" style="font-family:'Outfit',sans-serif; color:#e2e8f0;">{"Travelers"}</span>
                        <span class="ml-auto text-xs px-2 py-0.5 rounded-full" style="background: rgba(139,92,246,0.2); color: #c084fc; font-family:'Outfit',sans-serif;">
                            {self.users.len()}
                        </span>
                    </div>

                    // User list
                    <div class="flex-1 overflow-y-auto p-3 flex flex-col gap-2">
                        {
                            self.users.iter().map(|u| {
                                let status = get_creative_status(&u.name);
                                html!{
                                    <div class="glass-card rounded-xl p-3 flex items-center gap-3">
                                        <div class="relative">
                                            <img class="w-10 h-10 rounded-full" style="border: 2px solid rgba(139,92,246,0.3);" src={u.avatar.clone()} alt="avatar"/>
                                            <div class="pulse-dot absolute" style="bottom: 0; right: 0;"></div>
                                        </div>
                                        <div class="min-w-0 flex-1">
                                            <div class="text-sm font-medium truncate" style="color:#e2e8f0; font-family:'Outfit',sans-serif;">
                                                {u.name.clone()}
                                            </div>
                                            <div class="text-xs truncate" style="color:#94a3b8; font-family:'Outfit',sans-serif;">
                                                {status}
                                            </div>
                                        </div>
                                    </div>
                                }
                            }).collect::<Html>()
                        }
                    </div>

                    // Sidebar footer — opens profile panel (no navigation)
                    <div class="p-3" style="border-top: 1px solid rgba(255,255,255,0.08);">
                        <div onclick={toggle_profile} class="glass-card rounded-xl p-3 flex items-center gap-3 cursor-pointer" style="text-decoration:none; color:inherit;">
                            <svg width="18" height="18" viewBox="0 0 24 24" fill="none">
                                <circle cx="12" cy="12" r="3" stroke="#a78bfa" stroke-width="2"/>
                                <path d="M19.4 15a1.65 1.65 0 00.33 1.82l.06.06a2 2 0 010 2.83 2 2 0 01-2.83 0l-.06-.06a1.65 1.65 0 00-1.82-.33 1.65 1.65 0 00-1 1.51V21a2 2 0 01-4 0v-.09A1.65 1.65 0 009 19.4a1.65 1.65 0 00-1.82.33l-.06.06a2 2 0 01-2.83-2.83l.06-.06A1.65 1.65 0 004.68 15a1.65 1.65 0 00-1.51-1H3a2 2 0 010-4h.09A1.65 1.65 0 004.6 9a1.65 1.65 0 00-.33-1.82l-.06-.06a2 2 0 012.83-2.83l.06.06A1.65 1.65 0 009 4.68a1.65 1.65 0 001-1.51V3a2 2 0 014 0v.09a1.65 1.65 0 001 1.51 1.65 1.65 0 001.82-.33l.06-.06a2 2 0 012.83 2.83l-.06.06A1.65 1.65 0 0019.32 9a1.65 1.65 0 001.51 1H21a2 2 0 010 4h-.09a1.65 1.65 0 00-1.51 1z" stroke="#a78bfa" stroke-width="2"/>
                            </svg>
                            <span class="text-sm" style="color:#94a3b8; font-family:'Outfit',sans-serif;">{"Cosmic Profile"}</span>
                        </div>
                    </div>
                </div>

                // ===== MAIN CHAT AREA =====
                <div class="grow h-screen flex flex-col">
                    // Chat header
                    <div class="glass-light h-16 flex items-center px-5 gap-3" style="border-bottom: 1px solid rgba(255,255,255,0.08);">
                        <svg width="22" height="22" viewBox="0 0 24 24" fill="none">
                            <path d="M21 15a2 2 0 01-2 2H7l-4 4V5a2 2 0 012-2h14a2 2 0 012 2z" stroke="#c084fc" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
                        </svg>
                        <span class="text-xl font-semibold shimmer-text" style="font-family:'Outfit',sans-serif;">
                            {"💬 The Nexus"}
                        </span>
                        <div class="ml-auto flex items-center gap-2">
                            <div class="pulse-dot"></div>
                            <span class="text-xs" style="color:#94a3b8; font-family:'Outfit',sans-serif;">{"Connected"}</span>
                        </div>
                    </div>

                    // Messages area
                    <div class="w-full grow overflow-y-auto p-4" style="border-bottom: 1px solid rgba(255,255,255,0.08);">
                        {empty_state}
                        {
                            self.messages.iter().map(|m| {
                                let user = self.users.iter().find(|u| u.name == m.from);
                                let avatar_url = match user {
                                    Some(u) => u.avatar.clone(),
                                    None => format!("https://api.dicebear.com/9.x/{}/svg?seed={}", self.avatar_style, m.from),
                                };
                                html!{
                                    <div class="msg-appear flex items-end max-w-lg mb-4">
                                        <img class="w-8 h-8 rounded-full mr-3 flex-shrink-0" style="border: 1px solid rgba(139,92,246,0.3);" src={avatar_url} alt="avatar"/>
                                        <div class="glass-card rounded-tl-xl rounded-tr-xl rounded-br-xl px-4 py-3 max-w-md">
                                            <div class="text-xs font-medium mb-1" style="color:#c084fc; font-family:'Outfit',sans-serif;">
                                                {m.from.clone()}
                                            </div>
                                            <div class="text-sm" style="color:#e2e8f0; font-family:'Outfit',sans-serif;">
                                                if m.message.ends_with(".gif") {
                                                    <img class="mt-2 rounded-lg max-w-xs" src={m.message.clone()} style="max-height: 200px;"/>
                                                } else {
                                                    {m.message.clone()}
                                                }
                                            </div>
                                        </div>
                                    </div>
                                }
                            }).collect::<Html>()
                        }
                    </div>

                    // Input area
                    <div class="h-16 flex px-4 items-center gap-3">
                        <input
                            ref={self.chat_input.clone()}
                            type="text"
                            placeholder="Type a message or try /help ..."
                            class="input-glow flex-1 rounded-xl px-5 py-2.5 text-white text-sm placeholder-gray-500"
                            style="font-family:'Outfit',sans-serif;"
                            name="message"
                            required=true
                        />
                        <button onclick={submit} class="send-btn w-10 h-10 rounded-full flex justify-center items-center flex-shrink-0" title="Send message">
                            <svg width="18" height="18" viewBox="0 0 24 24" fill="none">
                                <path d="M22 2L11 13M22 2l-7 20-4-9-9-4 20-7z" stroke="white" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
                            </svg>
                        </button>
                    </div>
                </div>
            </div>
        }
    }
}