use web_sys::HtmlInputElement;
use yew::functional::*;
use yew::prelude::*;
use yew_router::prelude::*;

use crate::Route;
use crate::User;

#[function_component(Login)]
pub fn login() -> Html {
    let username = use_state(|| String::new());
    let user = use_context::<User>().expect("No context found.");

    let oninput = {
        let current_username = username.clone();

        Callback::from(move |e: InputEvent| {
            let input: HtmlInputElement = e.target_unchecked_into();
            current_username.set(input.value());
        })
    };

    let onclick = {
        let username = username.clone();
        let user = user.clone();
        Callback::from(move |_| *user.username.borrow_mut() = (*username).clone())
    };

    html! {
        <div class="nebula-bg flex w-screen h-screen items-center justify-center relative" style="z-index:1;">
            // Main login card
            <div class="fade-in glass rounded-3xl p-10 flex flex-col items-center max-w-md w-full mx-4" style="animation-delay:0.1s;">

                // Logo / Icon
                <div class="mb-6 flex flex-col items-center">
                    // Chat bubble SVG icon
                    <div class="mb-4" style="filter: drop-shadow(0 0 20px rgba(139, 92, 246, 0.4));">
                        <svg width="72" height="72" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
                            <path d="M12 2C6.48 2 2 5.58 2 10c0 2.24 1.12 4.27 2.93 5.72L4 22l4.73-2.73C9.77 19.73 10.86 20 12 20c5.52 0 10-3.58 10-8S17.52 2 12 2z" fill="url(#paint0_linear)"/>
                            <circle cx="8" cy="10" r="1.2" fill="white" opacity="0.9"/>
                            <circle cx="12" cy="10" r="1.2" fill="white" opacity="0.9"/>
                            <circle cx="16" cy="10" r="1.2" fill="white" opacity="0.9"/>
                            <defs>
                                <linearGradient id="paint0_linear" x1="2" y1="2" x2="22" y2="22" gradientUnits="userSpaceOnUse">
                                    <stop stop-color="#8B5CF6"/>
                                    <stop offset="1" stop-color="#E879F9"/>
                                </linearGradient>
                            </defs>
                        </svg>
                    </div>

                    // App name
                    <h1 class="text-4xl font-bold shimmer-text mb-2">{"YewChat"}</h1>
                    <p class="text-gray-400 text-sm text-center" style="max-width: 280px;">
                        {"What shall we call you, traveler? ✨"}
                    </p>
                </div>

                // Input form
                <form class="w-full flex flex-col items-center gap-4 mt-2">
                    <input
                        {oninput}
                        class="input-glow w-full rounded-xl px-5 py-3 text-white placeholder-gray-500 text-base"
                        placeholder="Enter your codename..."
                        style="font-family: 'Outfit', sans-serif;"
                    />
                    <Link<Route> to={Route::Chat}>
                        <button
                            {onclick}
                            disabled={username.len()<1}
                            class="btn-glow w-full rounded-xl px-8 py-3 font-semibold text-white text-base tracking-wide disabled:opacity-30 disabled:cursor-not-allowed disabled:transform-none"
                            style="background: linear-gradient(135deg, #8b5cf6, #6366f1); font-family: 'Outfit', sans-serif;"
                        >
                            {"Enter the Nexus 🚀"}
                        </button>
                    </Link<Route>>
                </form>

                // Footer tagline
                <div class="mt-8 text-gray-500 text-xs text-center">
                    {"Powered by Rust 🦀 + WebAssembly — blazing fast, everywhere."}
                </div>
            </div>
        </div>
    }
}