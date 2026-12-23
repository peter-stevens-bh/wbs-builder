//! Adapts application startup, focus, undo, and file picking to each platform.

use crate::ui::ShellState;

#[cfg(target_arch = "wasm32")]
mod browser {
    use std::path::Path;

    use crate::app::workspace::native_file::SelectedFile;
    use crate::ui::ShellState;
    use iced::futures::channel::mpsc;
    use std::cell::Cell;
    use wasm_bindgen::{JsCast, prelude::*};
    use wbs_builder_core::persistence::{NativeFileError, NativeFileFormat};

    type ImportResult = (u64, Result<Vec<u8>, String>);
    type NativeFileResult = (u64, Result<SelectedFile, NativeFileError>);

    thread_local! {
        static TAB_EXITS: Cell<(bool, bool)> = const { Cell::new((false, false)) };
        static ENTRY_REVERSE: Cell<bool> = const { Cell::new(false) };
        static ATTRIBUTE_EDITOR_OPEN: Cell<bool> = const { Cell::new(false) };
        static UNDO_SENDER: std::cell::RefCell<Option<mpsc::UnboundedSender<()>>> =
            const { std::cell::RefCell::new(None) };
        static PENDING_UNDO: std::cell::RefCell<Vec<()>> = const { std::cell::RefCell::new(Vec::new()) };
        static IMPORT_RESULT: std::cell::RefCell<Option<ImportResult>> =
            const { std::cell::RefCell::new(None) };
        static IMPORT_CALLBACKS: std::cell::RefCell<Option<ImportCallbacks>> =
            const { std::cell::RefCell::new(None) };
        static NATIVE_FILE_RESULT: std::cell::RefCell<Option<NativeFileResult>> =
            const { std::cell::RefCell::new(None) };
        static NATIVE_FILE_CALLBACKS: std::cell::RefCell<Option<NativeFileCallbacks>> =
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
        );
        let exits = event.key() == "Tab"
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
            },
        );
        let on_cancel = Closure::<dyn FnMut()>::new(move || {
            NATIVE_FILE_RESULT.with(|slot| {
                *slot.borrow_mut() = Some((request, Err(NativeFileError::Cancelled)));
            });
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

/// Updates platform handling for an open or closed editor.
pub(crate) fn sync_attribute_editor(open: bool) {
    #[cfg(target_arch = "wasm32")]
    browser::sync_attribute_editor(open);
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
    use super::read_native_file;
    use std::path::Path;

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
}
