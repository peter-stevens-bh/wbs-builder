//! Adapts application startup, focus, undo, and file picking to each platform.

use crate::ui::ShellState;

#[cfg(any(target_arch = "wasm32", test))]
fn context_menu_shortcut(key: &str, shift: bool, reserved: bool) -> bool {
    !reserved && (key == "ContextMenu" || (key == "F10" && shift))
}

/// Identifies the browser file workflow with a completion ready to consume.
#[cfg(any(target_arch = "wasm32", test))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BrowserFileEvent {
    Import,
    NativeFile,
}

#[cfg(any(target_arch = "wasm32", test))]
#[derive(Default)]
struct FileNotifications {
    sender: Option<iced::futures::channel::mpsc::UnboundedSender<BrowserFileEvent>>,
    pending: Vec<BrowserFileEvent>,
}

#[cfg(any(target_arch = "wasm32", test))]
impl FileNotifications {
    fn notify(
        &mut self,
        event: BrowserFileEvent,
    ) -> Result<(), iced::futures::channel::mpsc::TrySendError<BrowserFileEvent>> {
        if let Some(sender) = &self.sender {
            sender.unbounded_send(event)
        } else {
            self.pending.push(event);
            Ok(())
        }
    }

    fn subscribe(&mut self) -> iced::futures::channel::mpsc::UnboundedReceiver<BrowserFileEvent> {
        let (sender, receiver) = iced::futures::channel::mpsc::unbounded();
        for event in self.pending.drain(..) {
            sender
                .unbounded_send(event)
                .expect("new browser file receiver is open");
        }
        self.sender = Some(sender);
        receiver
    }
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use std::path::Path;

    use crate::app::workspace::native_file::{FileAssociation, SaveCompletion, SelectedFile};
    use crate::model::AttributeId;
    use crate::startup::{BrowserFileEvent, FileNotifications};
    use crate::ui::ShellState;
    use iced::futures::channel::mpsc;
    use std::cell::Cell;
    use wasm_bindgen::{JsCast, prelude::*};
    use wbs_builder_core::persistence::{NativeFileError, NativeFileFormat};

    type ImportResult = (u64, Result<Vec<u8>, String>);
    type NativeFileResult = (u64, Result<SelectedFile, NativeFileError>);
    type NativeSaveResult = (u64, SaveCompletion);

    thread_local! {
        static TAB_EXITS: Cell<(bool, bool)> = const { Cell::new((false, false)) };
        static ENTRY_REVERSE: Cell<bool> = const { Cell::new(false) };
        static ATTRIBUTE_EDITOR_OPEN: Cell<bool> = const { Cell::new(false) };
        static CONTEXT_MENU_OPEN: Cell<bool> = const { Cell::new(false) };
        static HYPERLINK_SESSION: Cell<Option<AttributeId>> = const { Cell::new(None) };
        static CLIPBOARD_SENDER: std::cell::RefCell<Option<mpsc::UnboundedSender<(AttributeId, Option<String>)>>> =
            const { std::cell::RefCell::new(None) };
        static PENDING_CLIPBOARD: std::cell::RefCell<Vec<(AttributeId, Option<String>)>> =
            const { std::cell::RefCell::new(Vec::new()) };
        static UNDO_SENDER: std::cell::RefCell<Option<mpsc::UnboundedSender<()>>> =
            const { std::cell::RefCell::new(None) };
        static PENDING_UNDO: std::cell::RefCell<Vec<()>> = const { std::cell::RefCell::new(Vec::new()) };
        static FILE_NOTIFICATIONS: std::cell::RefCell<FileNotifications> =
            std::cell::RefCell::new(FileNotifications::default());
        static IMPORT_RESULT: std::cell::RefCell<Option<ImportResult>> =
            const { std::cell::RefCell::new(None) };
        static IMPORT_CALLBACKS: std::cell::RefCell<Option<ImportCallbacks>> =
            const { std::cell::RefCell::new(None) };
        static NATIVE_FILE_RESULT: std::cell::RefCell<Option<NativeFileResult>> =
            const { std::cell::RefCell::new(None) };
        static NATIVE_FILE_CALLBACKS: std::cell::RefCell<Option<NativeFileCallbacks>> =
            const { std::cell::RefCell::new(None) };
        static NATIVE_SAVE_RESULT: std::cell::RefCell<Option<NativeSaveResult>> =
            const { std::cell::RefCell::new(None) };
        static NATIVE_SAVE_CALLBACKS: std::cell::RefCell<Option<NativeSaveCallbacks>> =
            const { std::cell::RefCell::new(None) };
    }

    struct ImportCallbacks {
        on_bytes: Closure<dyn FnMut(js_sys::Uint8Array)>,
        on_error: Closure<dyn FnMut(wasm_bindgen::JsValue)>,
    }

    struct NativeFileCallbacks {
        on_bytes: Closure<dyn FnMut(js_sys::Uint8Array, String)>,
        on_cancel: Closure<dyn FnMut()>,
        on_error: Closure<dyn FnMut(wasm_bindgen::JsValue)>,
    }

    struct NativeSaveCallbacks {
        on_verified: Closure<dyn FnMut(String, String, String)>,
        on_handed_off: Closure<dyn FnMut()>,
        on_cancel: Closure<dyn FnMut()>,
        on_error: Closure<dyn FnMut(wasm_bindgen::JsValue)>,
    }

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = wbsReady)]
        fn host_ready();
        #[wasm_bindgen(js_name = wbsFailed)]
        fn host_failed(reason: &str);
        #[wasm_bindgen(js_name = wbsSelectFile)]
        fn select_file(on_bytes: &wasm_bindgen::JsValue, on_error: &wasm_bindgen::JsValue);
        #[wasm_bindgen(js_name = wbsSelectNativeFile)]
        fn select_native_file(
            on_bytes: &wasm_bindgen::JsValue,
            on_cancel: &wasm_bindgen::JsValue,
            on_error: &wasm_bindgen::JsValue,
        );
        #[wasm_bindgen(js_name = wbsSupportsFileSystemAccess)]
        fn supports_file_system_access() -> bool;
        #[wasm_bindgen(js_name = wbsSaveNativeFile)]
        fn save_native_file_bridge(
            token: &str,
            bytes: &js_sys::Uint8Array,
            name: &str,
            format: &str,
            on_verified: &wasm_bindgen::JsValue,
            on_cancel: &wasm_bindgen::JsValue,
            on_error: &wasm_bindgen::JsValue,
        );
        #[wasm_bindgen(js_name = wbsSaveNativeFileAs)]
        fn save_native_file_as_bridge(
            json: &js_sys::Uint8Array,
            xml: &js_sys::Uint8Array,
            yaml: &js_sys::Uint8Array,
            suggested_name: &str,
            on_verified: &wasm_bindgen::JsValue,
            on_cancel: &wasm_bindgen::JsValue,
            on_error: &wasm_bindgen::JsValue,
        );
        #[wasm_bindgen(js_name = wbsHandoffNativeFile)]
        fn handoff_native_file_bridge(
            bytes: &js_sys::Uint8Array,
            name: &str,
            format: &str,
            on_handed_off: &wasm_bindgen::JsValue,
            on_error: &wasm_bindgen::JsValue,
        );
        #[wasm_bindgen(js_name = wbsDownloadMarkdown)]
        fn download_markdown_bridge(bytes: &js_sys::Uint8Array, name: &str) -> bool;
        #[wasm_bindgen(js_name = wbsOpenLink)]
        fn open_link_bridge(url: &str) -> String;
        #[wasm_bindgen(js_name = wbsReadClipboard)]
        fn read_clipboard_bridge(callback: &wasm_bindgen::JsValue);
    }

    pub(super) fn open_link(url: &str) -> Result<(), String> {
        let error = open_link_bridge(url);
        if error.is_empty() { Ok(()) } else { Err(error) }
    }

    /// Installs the browser panic hook and keyboard integration.
    pub(super) fn install() -> Result<(), String> {
        std::panic::set_hook(Box::new(|info| host_failed(&info.to_string())));
        let window = web_sys::window().ok_or("Browser window is unavailable")?;
        let listener = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(handle_keydown);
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

    fn handle_keydown(event: web_sys::KeyboardEvent) {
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
        if event.ctrl_key()
            && !event.alt_key()
            && !event.meta_key()
            && !event.shift_key()
            && event.key().eq_ignore_ascii_case("k")
            && let Some(session) = HYPERLINK_SESSION.get()
        {
            event.prevent_default();
            event.stop_immediate_propagation();
            if !event.repeat() {
                let callback = Closure::once_into_js(move |value: wasm_bindgen::JsValue| {
                    if HYPERLINK_SESSION.get() != Some(session) {
                        return;
                    }
                    let result = (session, value.as_string());
                    CLIPBOARD_SENDER.with(|slot| {
                        if let Some(sender) = slot.borrow().as_ref() {
                            if sender.unbounded_send(result).is_err() {
                                host_failed("The clipboard listener stopped unexpectedly.");
                            }
                        } else {
                            PENDING_CLIPBOARD.with(|pending| pending.borrow_mut().push(result));
                        }
                    });
                });
                read_clipboard_bridge(&callback);
            }
            return;
        }
        if event.ctrl_key()
            && !event.alt_key()
            && !event.meta_key()
            && !event.shift_key()
            && event.key().eq_ignore_ascii_case("z")
        {
            request_undo();
            event.prevent_default();
            event.stop_immediate_propagation();
            return;
        }
        if ATTRIBUTE_EDITOR_OPEN.get() {
            return;
        }
        if browser_handles_key(&event) {
            // Winit otherwise prevents every key's browser default, including Tab at boundaries.
            event.stop_immediate_propagation();
        }
    }

    fn browser_handles_key(event: &web_sys::KeyboardEvent) -> bool {
        let reserved = event.ctrl_key() || event.alt_key() || event.meta_key();
        let handled = matches!(
            event.key().as_str(),
            "Tab" | "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown" | "Enter" | " " | "Escape"
        ) || super::context_menu_shortcut(&event.key(), event.shift_key(), reserved);
        let exits = event.key() == "Tab"
            && !CONTEXT_MENU_OPEN.get()
            && TAB_EXITS.with(|policy| {
                let (backward, forward) = policy.get();
                if event.shift_key() { backward } else { forward }
            });
        reserved || !handled || exits
    }

    /// Notifies the browser host that the application is ready.
    pub(super) fn ready() {
        host_ready();
    }
    /// Reports a startup failure to the browser host.
    pub(super) fn failed(reason: &str) {
        host_failed(reason);
    }
    /// Returns whether browser focus entered in the reverse direction.
    pub(super) fn entry_reverse() -> bool {
        ENTRY_REVERSE.get()
    }
    /// Tracks whether an attribute editor is open in the browser.
    pub(super) fn sync_attribute_editor(open: bool) {
        ATTRIBUTE_EDITOR_OPEN.set(open);
    }
    pub(super) fn sync_context_menu(open: bool) {
        CONTEXT_MENU_OPEN.set(open);
    }
    pub(super) fn sync_hyperlink_session(session: Option<AttributeId>) {
        HYPERLINK_SESSION.set(session);
    }

    pub(super) fn clipboard_stream() -> mpsc::UnboundedReceiver<(AttributeId, Option<String>)> {
        let (sender, receiver) = mpsc::unbounded();
        PENDING_CLIPBOARD.with(|pending| {
            for result in pending.borrow_mut().drain(..) {
                if sender.unbounded_send(result).is_err() {
                    host_failed("The clipboard listener stopped unexpectedly.");
                }
            }
        });
        CLIPBOARD_SENDER.with(|slot| *slot.borrow_mut() = Some(sender));
        receiver
    }
    /// Synchronizes browser tab-exit behavior with the current shell state.
    pub(super) fn sync_focus(state: ShellState) {
        TAB_EXITS.set((
            crate::app::tab_exits(state, true),
            crate::app::tab_exits(state, false),
        ));
    }

    /// Starts the browser workbook picker and stores its callback result.
    pub(super) fn open_file_picker(request: u64) {
        let on_bytes =
            Closure::<dyn FnMut(js_sys::Uint8Array)>::new(move |bytes: js_sys::Uint8Array| {
                IMPORT_RESULT.with(|result| {
                    *result.borrow_mut() = Some((request, Ok(bytes.to_vec())));
                });
                notify_file_event(BrowserFileEvent::Import);
            });
        let on_error = Closure::<dyn FnMut(wasm_bindgen::JsValue)>::new(
            move |error: wasm_bindgen::JsValue| {
                IMPORT_RESULT.with(|result| {
                    *result.borrow_mut() = Some((
                        request,
                        Err(error
                            .as_string()
                            .unwrap_or_else(|| "The selected file could not be read.".to_owned())),
                    ));
                });
                notify_file_event(BrowserFileEvent::Import);
            },
        );
        IMPORT_CALLBACKS.with(|slot| {
            *slot.borrow_mut() = Some(ImportCallbacks { on_bytes, on_error });
            let callbacks = slot.borrow();
            let callbacks = callbacks.as_ref().expect("import callbacks were stored");
            select_file(callbacks.on_bytes.as_ref(), callbacks.on_error.as_ref());
        });
    }

    /// Takes the pending browser picker result, if one is available.
    pub(super) fn take_import_result() -> Option<ImportResult> {
        let result = IMPORT_RESULT.with(|result| result.borrow_mut().take());
        if result.is_some() {
            IMPORT_CALLBACKS.with(|callbacks| *callbacks.borrow_mut() = None);
        }
        result
    }

    pub(super) fn open_native_file_picker(request: u64) {
        let on_bytes = Closure::<dyn FnMut(js_sys::Uint8Array, String)>::new(
            move |bytes: js_sys::Uint8Array, name: String| {
                let result = NativeFileFormat::from_path(Path::new(&name))
                    .ok_or_else(|| {
                        NativeFileError::Format(format!(
                            "Unsupported file '{}'. Select JSON, XML, YAML, or YML.",
                            name
                        ))
                    })
                    .map(|format| {
                        SelectedFile::new(bytes.to_vec(), std::path::PathBuf::from(name), format)
                    });
                NATIVE_FILE_RESULT.with(|slot| {
                    *slot.borrow_mut() = Some((request, result));
                });
                notify_file_event(BrowserFileEvent::NativeFile);
            },
        );
        let on_cancel = Closure::<dyn FnMut()>::new(move || {
            NATIVE_FILE_RESULT.with(|slot| {
                *slot.borrow_mut() = Some((request, Err(NativeFileError::Cancelled)));
            });
            notify_file_event(BrowserFileEvent::NativeFile);
        });
        let on_error = Closure::<dyn FnMut(wasm_bindgen::JsValue)>::new(
            move |error: wasm_bindgen::JsValue| {
                NATIVE_FILE_RESULT.with(|slot| {
                    *slot.borrow_mut() = Some((
                        request,
                        Err(NativeFileError::Io(error.as_string().unwrap_or_else(
                            || "The selected file could not be read.".to_owned(),
                        ))),
                    ));
                });
                notify_file_event(BrowserFileEvent::NativeFile);
            },
        );
        NATIVE_FILE_CALLBACKS.with(|slot| {
            *slot.borrow_mut() = Some(NativeFileCallbacks {
                on_bytes,
                on_cancel,
                on_error,
            });
            let callbacks = slot.borrow();
            let callbacks = callbacks.as_ref().expect("native callbacks were stored");
            select_native_file(
                callbacks.on_bytes.as_ref(),
                callbacks.on_cancel.as_ref(),
                callbacks.on_error.as_ref(),
            );
        });
    }

    pub(super) fn take_native_file_result() -> Option<NativeFileResult> {
        let result = NATIVE_FILE_RESULT.with(|result| result.borrow_mut().take());
        if result.is_some() {
            NATIVE_FILE_CALLBACKS.with(|callbacks| *callbacks.borrow_mut() = None);
        }
        result
    }

    pub(super) fn browser_supports_file_system_access() -> bool {
        supports_file_system_access()
    }

    fn format_name(format: NativeFileFormat) -> &'static str {
        match format {
            NativeFileFormat::Json => "json",
            NativeFileFormat::Xml => "xml",
            NativeFileFormat::Yaml => "yaml",
        }
    }

    fn parse_format(format: &str) -> Result<NativeFileFormat, NativeFileError> {
        match format {
            "json" => Ok(NativeFileFormat::Json),
            "xml" => Ok(NativeFileFormat::Xml),
            "yaml" => Ok(NativeFileFormat::Yaml),
            _ => Err(NativeFileError::Format(format!(
                "The browser returned unsupported format '{format}'."
            ))),
        }
    }

    fn save_callbacks(request: u64) -> NativeSaveCallbacks {
        let on_verified = Closure::<dyn FnMut(String, String, String)>::new(
            move |token: String, name: String, format: String| {
                let completion = parse_format(&format)
                    .map(|format| {
                        SaveCompletion::Verified(FileAssociation::browser(token, name, format))
                    })
                    .unwrap_or_else(SaveCompletion::Failed);
                NATIVE_SAVE_RESULT.with(|slot| {
                    *slot.borrow_mut() = Some((request, completion));
                });
                notify_file_event(BrowserFileEvent::NativeFile);
            },
        );
        let on_handed_off = Closure::<dyn FnMut()>::new(move || {
            NATIVE_SAVE_RESULT.with(|slot| {
                *slot.borrow_mut() = Some((request, SaveCompletion::HandedOff));
            });
            notify_file_event(BrowserFileEvent::NativeFile);
        });
        let on_cancel = Closure::<dyn FnMut()>::new(move || {
            NATIVE_SAVE_RESULT.with(|slot| {
                *slot.borrow_mut() = Some((request, SaveCompletion::Cancelled));
            });
            notify_file_event(BrowserFileEvent::NativeFile);
        });
        let on_error = Closure::<dyn FnMut(wasm_bindgen::JsValue)>::new(
            move |error: wasm_bindgen::JsValue| {
                NATIVE_SAVE_RESULT.with(|slot| {
                    *slot.borrow_mut() = Some((
                        request,
                        SaveCompletion::Failed(NativeFileError::Io(
                            error.as_string().unwrap_or_else(|| {
                                "The selected browser file could not be written.".to_owned()
                            }),
                        )),
                    ));
                });
                notify_file_event(BrowserFileEvent::NativeFile);
            },
        );
        NativeSaveCallbacks {
            on_verified,
            on_handed_off,
            on_cancel,
            on_error,
        }
    }

    pub(super) fn save_native_file(request: u64, association: FileAssociation, bytes: Vec<u8>) {
        let token = association
            .browser_token()
            .expect("browser save uses a browser handle")
            .to_owned();
        let name = association.display_name();
        let format = format_name(association.format());
        let bytes = js_sys::Uint8Array::from(bytes.as_slice());
        NATIVE_SAVE_CALLBACKS.with(|slot| {
            *slot.borrow_mut() = Some(save_callbacks(request));
            let callbacks = slot.borrow();
            let callbacks = callbacks.as_ref().expect("save callbacks were stored");
            save_native_file_bridge(
                &token,
                &bytes,
                &name,
                format,
                callbacks.on_verified.as_ref(),
                callbacks.on_cancel.as_ref(),
                callbacks.on_error.as_ref(),
            );
        });
    }

    pub(super) fn pick_save_native_file(
        request: u64,
        json: Vec<u8>,
        xml: Vec<u8>,
        yaml: Vec<u8>,
        suggested_name: String,
    ) {
        let json = js_sys::Uint8Array::from(json.as_slice());
        let xml = js_sys::Uint8Array::from(xml.as_slice());
        let yaml = js_sys::Uint8Array::from(yaml.as_slice());
        NATIVE_SAVE_CALLBACKS.with(|slot| {
            *slot.borrow_mut() = Some(save_callbacks(request));
            let callbacks = slot.borrow();
            let callbacks = callbacks.as_ref().expect("save callbacks were stored");
            save_native_file_as_bridge(
                &json,
                &xml,
                &yaml,
                &suggested_name,
                callbacks.on_verified.as_ref(),
                callbacks.on_cancel.as_ref(),
                callbacks.on_error.as_ref(),
            );
        });
    }

    pub(super) fn handoff_native_file(
        request: u64,
        bytes: Vec<u8>,
        name: String,
        format: NativeFileFormat,
    ) {
        let bytes = js_sys::Uint8Array::from(bytes.as_slice());
        NATIVE_SAVE_CALLBACKS.with(|slot| {
            *slot.borrow_mut() = Some(save_callbacks(request));
            let callbacks = slot.borrow();
            let callbacks = callbacks.as_ref().expect("save callbacks were stored");
            handoff_native_file_bridge(
                &bytes,
                &name,
                format_name(format),
                callbacks.on_handed_off.as_ref(),
                callbacks.on_error.as_ref(),
            );
        });
    }

    pub(super) fn download_markdown(markdown: String, name: String) -> bool {
        let bytes = js_sys::Uint8Array::from(markdown.as_bytes());
        download_markdown_bridge(&bytes, &name)
    }

    pub(super) fn take_native_save_result() -> Option<NativeSaveResult> {
        let result = NATIVE_SAVE_RESULT.with(|result| result.borrow_mut().take());
        if result.is_some() {
            NATIVE_SAVE_CALLBACKS.with(|callbacks| *callbacks.borrow_mut() = None);
        }
        result
    }

    fn request_undo() {
        UNDO_SENDER.with(|sender| {
            if let Some(sender) = sender.borrow().as_ref() {
                if sender.unbounded_send(()).is_err() {
                    host_failed("The undo shortcut listener stopped unexpectedly.");
                }
            } else {
                PENDING_UNDO.with(|pending| pending.borrow_mut().push(()));
            }
        });
    }

    /// Creates the browser undo stream and forwards pending undo requests.
    pub(super) fn undo_stream() -> mpsc::UnboundedReceiver<()> {
        let (sender, receiver) = mpsc::unbounded();
        PENDING_UNDO.with(|pending| {
            for () in pending.borrow_mut().drain(..) {
                if sender.unbounded_send(()).is_err() {
                    host_failed("The undo shortcut listener stopped unexpectedly.");
                }
            }
        });
        UNDO_SENDER.with(|slot| *slot.borrow_mut() = Some(sender));
        receiver
    }

    fn notify_file_event(event: BrowserFileEvent) {
        FILE_NOTIFICATIONS.with(|notifications| {
            if notifications.borrow_mut().notify(event).is_err() {
                host_failed("The browser file completion listener stopped unexpectedly.");
            }
        });
    }

    pub(super) fn file_stream() -> mpsc::UnboundedReceiver<BrowserFileEvent> {
        FILE_NOTIFICATIONS.with(|notifications| notifications.borrow_mut().subscribe())
    }
}

/// Installs platform integration before starting the application.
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

/// Notifies the host that the first application frame is ready.
pub(crate) fn ready() {
    #[cfg(target_arch = "wasm32")]
    browser::ready();
}

/// Reports a startup failure to the host or standard error.
pub(crate) fn failed(reason: &str) {
    #[cfg(target_arch = "wasm32")]
    browser::failed(reason);
    #[cfg(not(target_arch = "wasm32"))]
    eprintln!("WBS Builder: {reason}");
}

/// Subscribes to browser file completions without relying on periodic timers.
#[cfg(target_arch = "wasm32")]
pub(crate) fn file_subscription() -> iced::Subscription<BrowserFileEvent> {
    iced::Subscription::run(browser::file_stream)
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn clipboard_subscription()
-> iced::Subscription<(crate::model::AttributeId, Option<String>)> {
    iced::Subscription::run(browser::clipboard_stream)
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn sync_hyperlink_session(session: Option<crate::model::AttributeId>) {
    browser::sync_hyperlink_session(session);
}

/// Returns whether focus entered the application in reverse order.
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

/// Updates platform focus handling for the current shell state.
pub(crate) fn sync_focus(state: ShellState) {
    #[cfg(target_arch = "wasm32")]
    browser::sync_focus(state);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = state;
}

#[cfg(target_arch = "wasm32")]
/// Starts the browser file picker for a workbook.
pub(crate) fn open_file_picker(request: u64) {
    browser::open_file_picker(request);
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn open_native_file_picker(request: u64) {
    browser::open_native_file_picker(request);
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn browser_supports_file_system_access() -> bool {
    browser::browser_supports_file_system_access()
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn save_browser_file(
    request: u64,
    association: crate::app::workspace::native_file::FileAssociation,
    bytes: Vec<u8>,
) {
    browser::save_native_file(request, association, bytes);
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn pick_browser_save_file(
    request: u64,
    json: Vec<u8>,
    xml: Vec<u8>,
    yaml: Vec<u8>,
    suggested_name: String,
) {
    browser::pick_save_native_file(request, json, xml, yaml, suggested_name);
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn handoff_browser_file(
    request: u64,
    bytes: Vec<u8>,
    name: String,
    format: wbs_builder_core::persistence::NativeFileFormat,
) {
    browser::handoff_native_file(request, bytes, name, format);
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn download_markdown(markdown: String, name: String) -> bool {
    browser::download_markdown(markdown, name)
}

#[cfg(not(target_arch = "wasm32"))]
/// Picks and reads a workbook off the async executor's worker thread.
pub(crate) async fn pick_workbook() -> Result<Vec<u8>, String> {
    tokio::task::spawn_blocking(|| {
        let path = rfd::FileDialog::new()
            .set_title("Import work breakdown")
            .add_filter("Excel workbooks", &["xls", "xlsx"])
            .pick_file()
            .ok_or_else(|| "No workbook was selected.".to_owned())?;
        std::fs::read(&path).map_err(|error| {
            format!(
                "The selected workbook '{}' could not be read: {error}",
                path.display()
            )
        })
    })
    .await
    .map_err(|error| format!("The import dialog could not complete: {error}"))?
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) async fn pick_native_file() -> Result<
    crate::app::workspace::native_file::SelectedFile,
    wbs_builder_core::persistence::NativeFileError,
> {
    tokio::task::spawn_blocking(|| {
        let path = rfd::FileDialog::new()
            .set_title("Open WBS file")
            .add_filter("Native WBS files", &["json", "xml", "yaml", "yml"])
            .pick_file()
            .ok_or(wbs_builder_core::persistence::NativeFileError::Cancelled)?;
        read_native_file(&path)
    })
    .await
    .map_err(|error| {
        wbs_builder_core::persistence::NativeFileError::Io(format!(
            "The Open dialog could not complete: {error}"
        ))
    })?
}

#[cfg(not(target_arch = "wasm32"))]
fn read_native_file(
    path: &std::path::Path,
) -> Result<
    crate::app::workspace::native_file::SelectedFile,
    wbs_builder_core::persistence::NativeFileError,
> {
    let format =
        wbs_builder_core::persistence::NativeFileFormat::from_path(path).ok_or_else(|| {
            wbs_builder_core::persistence::NativeFileError::Format(format!(
                "Unsupported file '{}'. Select JSON, XML, YAML, or YML.",
                path.display()
            ))
        })?;
    let bytes = std::fs::read(path).map_err(|error| {
        wbs_builder_core::persistence::NativeFileError::Io(format!(
            "The selected file '{}' could not be read: {error}",
            path.display()
        ))
    })?;
    Ok(crate::app::workspace::native_file::SelectedFile::new(
        bytes,
        path.to_path_buf(),
        format,
    ))
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) async fn save_native_file(
    association: crate::app::workspace::native_file::FileAssociation,
    document: wbs_builder_core::persistence::NativeDocument,
) -> Result<(), wbs_builder_core::persistence::NativeFileError> {
    let format = association.format();
    tokio::task::spawn_blocking(move || {
        let path = association.path().ok_or_else(|| {
            wbs_builder_core::persistence::NativeFileError::Io(
                "The current file association is not writable on this platform.".to_owned(),
            )
        })?;
        write_native_file(path, format, &document).map(|_| ())
    })
    .await
    .map_err(|error| {
        wbs_builder_core::persistence::NativeFileError::Io(format!(
            "The Save operation could not complete: {error}"
        ))
    })?
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) async fn pick_and_save_native_file(
    document: wbs_builder_core::persistence::NativeDocument,
    suggested_format: wbs_builder_core::persistence::NativeFileFormat,
    suggested_name: String,
) -> Result<
    crate::app::workspace::native_file::FileAssociation,
    wbs_builder_core::persistence::NativeFileError,
> {
    tokio::task::spawn_blocking(move || {
        let normalized_name = crate::app::workspace::native_file::normalize_filename(
            &suggested_name,
            suggested_format,
        )
        .map_err(wbs_builder_core::persistence::NativeFileError::Format)?;
        let selected = rfd::FileDialog::new()
            .set_title("Save WBS file")
            .set_file_name(&normalized_name)
            .add_filter("JSON WBS", &["json"])
            .add_filter("XML WBS", &["xml"])
            .add_filter("YAML WBS", &["yaml", "yml"])
            .save_file()
            .ok_or(wbs_builder_core::persistence::NativeFileError::Cancelled)?;
        let (path, format) = native_save_destination(&selected)?;
        write_native_file(&path, format, &document)?;
        Ok(crate::app::workspace::native_file::FileAssociation::native(
            path, format,
        ))
    })
    .await
    .map_err(|error| {
        wbs_builder_core::persistence::NativeFileError::Io(format!(
            "The Save As dialog could not complete: {error}"
        ))
    })?
}

#[cfg(not(target_arch = "wasm32"))]
fn native_save_destination(
    selected: &std::path::Path,
) -> Result<
    (
        std::path::PathBuf,
        wbs_builder_core::persistence::NativeFileFormat,
    ),
    wbs_builder_core::persistence::NativeFileError,
> {
    let format =
        wbs_builder_core::persistence::NativeFileFormat::from_path(selected).ok_or_else(|| {
            wbs_builder_core::persistence::NativeFileError::Format(
                "Choose a file name ending in .json, .xml, .yaml, or .yml.".to_owned(),
            )
        })?;
    Ok((selected.to_owned(), format))
}

#[cfg(not(target_arch = "wasm32"))]
fn write_native_file(
    path: &std::path::Path,
    format: wbs_builder_core::persistence::NativeFileFormat,
    document: &wbs_builder_core::persistence::NativeDocument,
) -> Result<Vec<u8>, wbs_builder_core::persistence::NativeFileError> {
    let bytes = wbs_builder_core::persistence::encode(format, document)?;
    let parent = path.parent().unwrap_or_else(|| std::path::Path::new("."));
    let file_name = path.file_name().unwrap_or_default().to_string_lossy();
    let mut temp_path = None;
    for attempt in 0..100_u32 {
        let candidate = parent.join(format!(
            ".{file_name}.wbs-builder-{}-{attempt}.tmp",
            std::process::id()
        ));
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(file) => {
                temp_path = Some((candidate, file));
                break;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => {
                return Err(wbs_builder_core::persistence::NativeFileError::Io(format!(
                    "A temporary file for '{}' could not be created: {error}",
                    path.display()
                )));
            }
        }
    }
    let (temp, mut file) = temp_path.ok_or_else(|| {
        wbs_builder_core::persistence::NativeFileError::Io(format!(
            "A temporary file for '{}' could not be allocated.",
            path.display()
        ))
    })?;
    use std::io::Write;
    if let Err(error) = file.write_all(&bytes).and_then(|_| file.sync_all()) {
        drop(file);
        let _ = std::fs::remove_file(&temp);
        return Err(wbs_builder_core::persistence::NativeFileError::Io(format!(
            "The temporary file for '{}' could not be written: {error}",
            path.display()
        )));
    }
    drop(file);
    let verified = match std::fs::read(&temp) {
        Ok(verified) => verified,
        Err(error) => {
            let _ = std::fs::remove_file(&temp);
            return Err(wbs_builder_core::persistence::NativeFileError::Io(format!(
                "The temporary file for '{}' could not be verified: {error}",
                path.display()
            )));
        }
    };
    if verified != bytes {
        let _ = std::fs::remove_file(&temp);
        return Err(wbs_builder_core::persistence::NativeFileError::Io(format!(
            "The file '{}' did not match the saved document after writing.",
            path.display()
        )));
    }
    if let Err(error) = replace_native_file(&temp, path) {
        let _ = std::fs::remove_file(&temp);
        return Err(wbs_builder_core::persistence::NativeFileError::Io(format!(
            "The verified file for '{}' could not replace the destination: {error}",
            path.display()
        )));
    }
    Ok(bytes)
}

#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
fn replace_native_file(
    temporary: &std::path::Path,
    destination: &std::path::Path,
) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
    };

    let temporary = temporary
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect::<Vec<_>>();
    let destination = destination
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect::<Vec<_>>();
    // SAFETY: both pointers address NUL-terminated UTF-16 buffers for the call.
    let succeeded = unsafe {
        MoveFileExW(
            temporary.as_ptr(),
            destination.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    };
    if succeeded == 0 {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(())
    }
}

#[cfg(all(not(target_arch = "wasm32"), not(target_os = "windows")))]
fn replace_native_file(
    temporary: &std::path::Path,
    destination: &std::path::Path,
) -> std::io::Result<()> {
    std::fs::rename(temporary, destination)
}

/// Validates and hands an HTTPS URL to the platform's browser.
pub(crate) fn open_hyperlink(url: &str) -> Result<(), String> {
    open_hyperlink_with(url, platform_open_hyperlink)
}

fn open_hyperlink_with(
    url: &str,
    open: impl FnOnce(&str) -> Result<(), String>,
) -> Result<(), String> {
    if url.is_empty() {
        return Err("No URL is set.".into());
    }
    crate::model::validate_hyperlink_url(url)?;
    open(url)
}

#[cfg(target_arch = "wasm32")]
fn platform_open_hyperlink(url: &str) -> Result<(), String> {
    browser::open_link(url)
}

#[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
fn platform_open_hyperlink(url: &str) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let url = std::ffi::OsStr::new(url)
        .encode_wide()
        .chain(Some(0))
        .collect::<Vec<_>>();
    // SAFETY: the URL is NUL-terminated and the other pointers are null.
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            std::ptr::null(),
            url.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    } as isize;
    if result <= 32 {
        Err(format!("The browser could not be opened (error {result})."))
    } else {
        Ok(())
    }
}

#[cfg(all(not(target_arch = "wasm32"), not(target_os = "windows")))]
fn platform_open_hyperlink(_url: &str) -> Result<(), String> {
    Err("Opening links is not supported on this platform.".into())
}

/// Updates platform handling for an open or closed editor.
pub(crate) fn sync_attribute_editor(open: bool) {
    #[cfg(target_arch = "wasm32")]
    browser::sync_attribute_editor(open);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = open;
}

pub(crate) fn sync_context_menu(open: bool) {
    #[cfg(target_arch = "wasm32")]
    browser::sync_context_menu(open);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = open;
}

/// Takes a completed browser import result, if available.
pub(crate) fn take_import_result() -> Option<(u64, Result<Vec<u8>, String>)> {
    #[cfg(target_arch = "wasm32")]
    {
        browser::take_import_result()
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

pub(crate) fn take_native_file_result() -> Option<(
    u64,
    Result<
        crate::app::workspace::native_file::SelectedFile,
        wbs_builder_core::persistence::NativeFileError,
    >,
)> {
    #[cfg(target_arch = "wasm32")]
    {
        browser::take_native_file_result()
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

pub(crate) fn take_native_save_result()
-> Option<(u64, crate::app::workspace::native_file::SaveCompletion)> {
    #[cfg(target_arch = "wasm32")]
    {
        browser::take_native_save_result()
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

/// Subscribes to platform undo requests where supported.
pub(crate) fn undo_subscription() -> iced::Subscription<()> {
    #[cfg(target_arch = "wasm32")]
    {
        iced::Subscription::run(browser::undo_stream)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        iced::Subscription::none()
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::{
        BrowserFileEvent, FileNotifications, native_save_destination, read_native_file,
        write_native_file,
    };
    use std::path::Path;
    use wbs_builder_core::persistence::{
        CURRENT_SCHEMA_VERSION, NativeDocument, NativeFileFormat, decode,
    };

    #[test]
    fn browser_context_shortcuts_do_not_capture_other_shortcuts() {
        assert!(super::context_menu_shortcut("ContextMenu", false, false));
        assert!(super::context_menu_shortcut("F10", true, false));
        assert!(!super::context_menu_shortcut("F10", false, false));
        assert!(!super::context_menu_shortcut("F10", true, true));
        assert!(!super::context_menu_shortcut("ContextMenu", false, true));
    }

    #[test]
    fn link_opening_rejects_empty_and_invalid_urls_before_platform_handoff() {
        let open = |_: &str| panic!("invalid URL reached the platform");
        assert_eq!(
            super::open_hyperlink_with("", open).unwrap_err(),
            "No URL is set."
        );
        assert!(super::open_hyperlink_with("http://example.com", open).is_err());
        assert!(super::open_hyperlink_with("https://", open).is_err());
        super::open_hyperlink_with("https://example.com", |url| {
            assert_eq!(url, "https://example.com");
            Ok(())
        })
        .unwrap();
        assert_eq!(
            super::open_hyperlink_with("https://example.com", |_| Err("blocked".into()))
                .unwrap_err(),
            "blocked"
        );
    }

    #[test]
    fn browser_file_notifications_deliver_buffered_and_live_completions() {
        let mut notifications = FileNotifications::default();
        notifications.notify(BrowserFileEvent::Import).unwrap();
        notifications.notify(BrowserFileEvent::NativeFile).unwrap();

        let mut receiver = notifications.subscribe();
        assert_eq!(receiver.try_recv().unwrap(), BrowserFileEvent::Import);
        assert_eq!(receiver.try_recv().unwrap(), BrowserFileEvent::NativeFile);
        assert!(receiver.try_recv().is_err());

        notifications.notify(BrowserFileEvent::NativeFile).unwrap();
        assert_eq!(receiver.try_recv().unwrap(), BrowserFileEvent::NativeFile);
        drop(receiver);
        assert!(notifications.notify(BrowserFileEvent::Import).is_err());
    }

    #[test]
    fn native_save_destination_rejects_unknown_extensions_without_redirecting() {
        assert_eq!(
            native_save_destination(Path::new("report.txt")).unwrap_err(),
            wbs_builder_core::persistence::NativeFileError::Format(
                "Choose a file name ending in .json, .xml, .yaml, or .yml.".to_owned(),
            )
        );
        assert!(native_save_destination(Path::new("report")).is_err());
        assert_eq!(
            native_save_destination(Path::new("report.YAML")).unwrap(),
            (Path::new("report.YAML").to_owned(), NativeFileFormat::Yaml)
        );
    }

    #[test]
    fn native_file_helper_reads_exact_selected_bytes_and_rejects_unknown_extension() {
        let directory =
            std::env::temp_dir().join(format!("wbs-builder-native-open-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("candidate.JSON");
        let bytes = br#"{"schema_version":1}"#;
        std::fs::write(&path, bytes).unwrap();

        let selected = read_native_file(&path).unwrap();
        assert_eq!(selected.path, path);
        assert_eq!(selected.bytes, bytes);
        assert_eq!(
            selected.format,
            wbs_builder_core::persistence::NativeFileFormat::Json
        );
        assert!(read_native_file(Path::new("candidate.xlsx")).is_err());

        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn native_file_helper_writes_and_verifies_exact_bytes_and_reports_io_failure() {
        let directory =
            std::env::temp_dir().join(format!("wbs-builder-native-save-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("saved.json");
        let document = NativeDocument {
            schema_version: CURRENT_SCHEMA_VERSION,
            attribute_definitions: vec![],
            work_packages: vec![],
        };

        std::fs::write(&path, b"previous").unwrap();
        let bytes = write_native_file(&path, NativeFileFormat::Json, &document).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert_eq!(decode(NativeFileFormat::Json, &bytes).unwrap(), document);
        assert!(std::fs::read_dir(&directory).unwrap().all(|entry| {
            !entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .ends_with(".tmp")
        }));

        let impossible = directory.join("missing").join("saved.json");
        assert!(write_native_file(&impossible, NativeFileFormat::Json, &document).is_err());

        std::fs::remove_dir_all(directory).unwrap();
    }
}
