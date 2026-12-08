use crate::model::ShellState;

#[cfg(target_arch = "wasm32")]
mod browser {
    use crate::model::ShellState;
    use std::cell::Cell;
    use wasm_bindgen::{JsCast, prelude::*};

    thread_local! {
        static TAB_EXITS: Cell<(bool, bool)> = const { Cell::new((false, false)) };
        static ENTRY_REVERSE: Cell<bool> = const { Cell::new(false) };
    }

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = wbsReady)]
        fn host_ready();
        #[wasm_bindgen(js_name = wbsFailed)]
        fn host_failed(reason: &str);
    }

    pub(super) fn install() -> Result<(), String> {
        std::panic::set_hook(Box::new(|info| host_failed(&info.to_string())));
        let window = web_sys::window().ok_or("Browser window is unavailable")?;
        let listener =
            Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(|event: web_sys::KeyboardEvent| {
                if event.key() == "Tab" {
                    ENTRY_REVERSE.set(event.shift_key());
                }
                let is_canvas = event
                    .target()
                    .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
                    .is_some_and(|target| target.tag_name() == "CANVAS");
                if !is_canvas {
                    return;
                }

                let reserved = event.ctrl_key() || event.alt_key() || event.meta_key();
                let handled = matches!(
                    event.key().as_str(),
                    "Tab"
                        | "ArrowLeft"
                        | "ArrowRight"
                        | "ArrowUp"
                        | "ArrowDown"
                        | "Enter"
                        | " "
                        | "Escape"
                );
                let exits = event.key() == "Tab"
                    && TAB_EXITS.with(|policy| {
                        let (backward, forward) = policy.get();
                        if event.shift_key() { backward } else { forward }
                    });
                // Winit otherwise prevents every key's browser default, including Tab at boundaries.
                if reserved || !handled || exits {
                    event.stop_immediate_propagation();
                }
            });
        window
            .add_event_listener_with_callback_and_bool(
                "keydown",
                listener.as_ref().unchecked_ref(),
                true,
            )
            .map_err(|error| format!("Cannot install browser keyboard adapter: {error:?}"))?;
        listener.forget();
        Ok(())
    }

    pub(super) fn ready() {
        host_ready();
    }
    pub(super) fn failed(reason: &str) {
        host_failed(reason);
    }
    pub(super) fn entry_reverse() -> bool {
        ENTRY_REVERSE.get()
    }
    pub(super) fn sync_focus(state: ShellState) {
        TAB_EXITS.set((
            crate::app::tab_exits(state, true),
            crate::app::tab_exits(state, false),
        ));
    }
}

pub(crate) fn install() -> Result<(), String> {
    #[cfg(target_arch = "wasm32")]
    {
        browser::install()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Ok(())
    }
}

pub(crate) fn ready() {
    #[cfg(target_arch = "wasm32")]
    browser::ready();
}

pub(crate) fn failed(reason: &str) {
    #[cfg(target_arch = "wasm32")]
    browser::failed(reason);
    #[cfg(not(target_arch = "wasm32"))]
    eprintln!("WBS Builder: {reason}");
}

pub(crate) fn entry_reverse() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        browser::entry_reverse()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

pub(crate) fn sync_focus(state: ShellState) {
    #[cfg(target_arch = "wasm32")]
    browser::sync_focus(state);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = state;
}
