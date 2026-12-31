use std::{
    borrow::Cow,
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui_kit::{
    AnyView, App, AppContext as _, Application, ApplicationHandle, IntoElement, Render,
    TaskExt as _, Window, WindowOptions,
    component::theme::{Theme, ThemeMode},
    web::{CanvasFontFallback, WebBackendPreference, WebPlatform},
};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = window, js_name = __gpuiOnReady, catch)]
    fn notify_host_ready() -> Result<(), JsValue>;
}

mod demos;

struct DemoHost(AnyView);

impl Render for DemoHost {
    fn render(&mut self, _: &mut Window, _: &mut gpui_kit::Context<Self>) -> impl IntoElement {
        self.0.clone()
    }
}

gpui_kit::assets::icon_assets!(
    Icons,
    [
        ChevronDown,
        ChevronRight,
        Ellipsis,
        CircleCheck,
        CircleX,
        Ban,
        Square,
        ArrowUp,
        Loader,
        LoaderCircle,
        Copy,
        Check,
        Undo2,
        Close,
    ]
);

thread_local! {
    static APPLICATION: RefCell<Option<ApplicationHandle>> = const { RefCell::new(None) };
    static READY: Cell<bool> = const { Cell::new(false) };
    static PENDING_THEME: Cell<Option<ThemeMode>> = const { Cell::new(None) };
}

fn apply_theme(mode: ThemeMode, cx: &mut App) {
    Theme::change(mode, None, cx);
    Theme::update(cx, |theme| {
        theme.font_family = "Inter Variable".into();
        theme.mono_font_family = "JetBrains Mono".into();
    });
}

#[wasm_bindgen]
pub fn set_theme(dark: bool) {
    let mode = if dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    if !READY.with(Cell::get) {
        PENDING_THEME.with(|pending| pending.set(Some(mode)));
        return;
    }
    APPLICATION.with(|application| {
        if let Some(handle) = application.borrow().as_ref() {
            // `ApplicationHandle::update` borrows `App` directly without flushing
            // pending effects; `AsyncApp::update` runs `App::update` so
            // `Effect::RefreshWindows` wakes static web windows immediately.
            handle.to_async().update(|cx| apply_theme(mode, cx));
        }
    });
}

#[wasm_bindgen]
pub fn run(demo: &str, dark: bool) {
    gpui_kit::platform::web_init();
    READY.with(|ready| ready.set(false));
    PENDING_THEME.with(|pending| pending.set(None));

    let demo_id = demo.to_owned();
    let initial_mode = if dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    let platform = Rc::new(WebPlatform::new_with_backend_and_font_fallback(
        false,
        WebBackendPreference::Auto,
        CanvasFontFallback::EmojiAndCjk,
    ));
    let handle = Application::with_platform(platform)
        .with_assets(Icons)
        .run_embedded(move |cx| {
            gpui_kit::init(cx);

            // Register subsetted OFL fonts (IBM Plex Sans backs GPUI's `.SystemUIFont` alias).
            cx.text_system()
                .add_fonts(vec![
                    Cow::Borrowed(include_bytes!("../fonts/Inter-Regular.ttf").as_slice()),
                    Cow::Borrowed(include_bytes!("../fonts/JetBrainsMono-Regular.ttf").as_slice()),
                    Cow::Borrowed(include_bytes!("../fonts/IBMPlexSans-Regular.ttf").as_slice()),
                ])
                .expect("failed to load bundled fonts");

            let mode = PENDING_THEME
                .with(|pending| pending.take())
                .unwrap_or(initial_mode);
            apply_theme(mode, cx);

            gpui_kit::open_window(WindowOptions::default(), cx, move |window, cx| {
                let view = demos::build(&demo_id, window, cx);
                cx.new(|_| DemoHost(view))
            })
            .detach_and_log_err(cx);
            cx.activate(true);

            READY.with(|ready| ready.set(true));
            let _ = notify_host_ready();
        });

    APPLICATION.with(|application| {
        *application.borrow_mut() = Some(handle);
    });
}
