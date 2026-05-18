#![recursion_limit = "512"]

mod components;
use components::login::Login;
use components::chat::Chat;
use wasm_bindgen::prelude::*;
use yew::functional::*;
use yew::prelude::*;
use yew_router::prelude::*;

use std::cell::RefCell;
use std::rc::Rc;

pub type User = Rc<UserInner>;

#[derive(Debug, PartialEq)]
pub struct UserInner {
    pub username: RefCell<String>,
}

pub mod services;

// When the `wee_alloc` feature is enabled, this uses `wee_alloc` as the global
// allocator.
//
// If you don't want to use `wee_alloc`, you can safely delete this.
#[cfg(feature = "wee_alloc")]
#[global_allocator]
static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;


#[derive(Debug, Clone, Copy, PartialEq, Routable)]
pub enum Route {
    #[at("/")]
    Login,
    #[at("/chat")]
    Chat,
    #[not_found]
    #[at("/404")]
    NotFound,
}

fn switch(selected_route: &Route) -> Html {
    match selected_route {
        Route::Login => html! {<Login />},
        Route::Chat => html! {<Chat/>},
        Route::NotFound => html! {
            <div class="nebula-bg flex w-screen h-screen items-center justify-center" style="z-index:1;">
                <div class="fade-in glass rounded-3xl p-10 flex flex-col items-center max-w-md w-full mx-4 text-center">
                    <div class="text-6xl mb-4" style="font-family:'Outfit',sans-serif;">{"🌑"}</div>
                    <h1 class="text-3xl font-bold shimmer-text mb-3" style="font-family:'Outfit',sans-serif;">{"Lost in Space"}</h1>
                    <p class="text-sm mb-6" style="color:#94a3b8; font-family:'Outfit',sans-serif;">
                        {"The coordinates you entered don't match any known nebula. Error 404."}
                    </p>
                    <Link<Route> to={Route::Login}>
                        <button class="btn-glow rounded-xl px-6 py-3 text-white font-semibold"
                            style="background: linear-gradient(135deg, #8b5cf6, #6366f1); font-family:'Outfit',sans-serif;">
                            {"Return to Base 🏠"}
                        </button>
                    </Link<Route>>
                </div>
            </div>
        },
    }
}


#[function_component(Main)]
fn main() -> Html {
    let ctx = use_state(|| {
        Rc::new(UserInner {
            username: RefCell::new("initial".into()),
        })
    });
    
    html! {
        <ContextProvider<User> context={(*ctx).clone()}>
        <BrowserRouter>
            <div class="flex w-screen h-screen">
                <Switch<Route> render={Switch::render(switch)}/>
            </div>
        </BrowserRouter>
        </ContextProvider<User>>
    }
}


#[wasm_bindgen]
pub fn run_app() -> Result<(), JsValue> {
    wasm_logger::init(wasm_logger::Config::default());
    yew::start_app::<Main>();
    Ok(())
}
