//! The browser build's platform layer: start-up, file pickers, downloads and local storage.
//!
//! The editor itself is the same egui code as on the desktop. Where the desktop opens a native dialog or writes a
//! file, the browser build asks for a file with a hidden `<input type=file>`, or hands the user a download. Picked
//! files arrive asynchronously, so they are queued here and the app collects them at the start of every frame.

use std::cell::RefCell;

use eframe::egui;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

/// What the user asked for when the file picker was opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    /// A project file (`.lvstudio`, `.json` or a `.zip` bundle).
    Project,
    /// Images and fonts for the Assets tab.
    Assets,
    /// One file that replaces an asset.
    Replacement,
    /// A theme bundle (`.lvtheme`).
    Theme,
    /// A component bundle (`.lvcomp`).
    Component,
}

pub struct Picked {
    pub what: Pick,
    pub name: String,
    pub bytes: Vec<u8>,
}

thread_local! {
    static QUEUE: RefCell<Vec<Picked>> = const { RefCell::new(Vec::new()) };
    static CTX: RefCell<Option<egui::Context>> = const { RefCell::new(None) };
    static DIRTY: RefCell<bool> = const { RefCell::new(false) };
}

fn window() -> web_sys::Window {
    web_sys::window().expect("no window")
}

fn repaint() {
    CTX.with(|c| {
        if let Some(c) = c.borrow().as_ref() {
            c.request_repaint();
        }
    });
}

/// Remember the egui context so a finished file read can wake the UI.
pub fn set_context(ctx: &egui::Context) {
    CTX.with(|c| *c.borrow_mut() = Some(ctx.clone()));
}

/// Files the user picked since the last call.
pub fn take_picked() -> Vec<Picked> {
    QUEUE.with(|q| std::mem::take(&mut *q.borrow_mut()))
}

/// Open the browser's file chooser. `accept` is an `<input accept>` list such as `.png,.ttf`.
pub fn pick(what: Pick, accept: &str, multiple: bool) {
    let doc = window().document().expect("no document");
    let input: web_sys::HtmlInputElement = doc.create_element("input").unwrap().dyn_into().unwrap();
    input.set_type("file");
    input.set_accept(accept);
    input.set_multiple(multiple);
    let on_change = {
        let input = input.clone();
        Closure::<dyn FnMut()>::new(move || {
            let Some(files) = input.files() else { return };
            for i in 0..files.length() {
                let Some(file) = files.get(i) else { continue };
                let name = file.name();
                wasm_bindgen_futures::spawn_local(async move {
                    let promise = file.array_buffer();
                    if let Ok(buf) = wasm_bindgen_futures::JsFuture::from(promise).await {
                        let bytes = js_sys::Uint8Array::new(&buf).to_vec();
                        QUEUE.with(|q| q.borrow_mut().push(Picked { what, name, bytes }));
                        repaint();
                    }
                });
            }
        })
    };
    input.set_onchange(Some(on_change.as_ref().unchecked_ref()));
    on_change.forget();
    input.click();
}

/// Queue a file the page already has (a drop, or a script): bundle files open/import what they are for,
/// `.lvstudio`/`.json`/`.zip` open the project, everything else is imported as an asset.
pub fn queue_file(name: &str, bytes: Vec<u8>) {
    let lower = name.to_lowercase();
    let what = if lower.ends_with(".lvtheme") {
        Pick::Theme
    } else if lower.ends_with(".lvcomp") {
        Pick::Component
    } else if lower.ends_with(".lvstudio") || lower.ends_with(".json") || lower.ends_with(".zip") {
        Pick::Project
    } else {
        Pick::Assets
    };
    QUEUE.with(|q| q.borrow_mut().push(Picked { what, name: name.to_string(), bytes }));
    repaint();
}

/// For scripts and tests: `lvs_open_file(name, bytes)` from JavaScript behaves like picking the file.
#[wasm_bindgen]
pub fn lvs_open_file(name: &str, bytes: &[u8]) {
    queue_file(name, bytes.to_vec());
}

/// Hand `bytes` to the user as a downloaded file.
pub fn download(name: &str, bytes: &[u8], mime: &str) {
    let arr = js_sys::Uint8Array::from(bytes);
    let parts = js_sys::Array::new();
    parts.push(&arr);
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type(mime);
    let Ok(blob) = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &opts) else { return };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else { return };
    let doc = window().document().expect("no document");
    if let Ok(a) = doc.create_element("a") {
        let a: web_sys::HtmlAnchorElement = a.dyn_into().unwrap();
        a.set_href(&url);
        a.set_download(name);
        a.click();
    }
    let _ = web_sys::Url::revoke_object_url(&url);
}

fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

pub fn local_get(key: &str) -> Option<String> {
    storage()?.get_item(key).ok().flatten()
}

pub fn local_set(key: &str, value: &str) {
    if let Some(s) = storage() {
        let _ = s.set_item(key, value);
    }
}

pub fn local_remove(key: &str) {
    if let Some(s) = storage() {
        let _ = s.remove_item(key);
    }
}

/// Ask the browser to confirm before the tab is closed while there are unsaved changes.
pub fn set_unsaved(dirty: bool) {
    DIRTY.with(|d| *d.borrow_mut() = dirty);
}

fn install_unload_guard() {
    let guard = Closure::<dyn FnMut(web_sys::BeforeUnloadEvent)>::new(|e: web_sys::BeforeUnloadEvent| {
        if DIRTY.with(|d| *d.borrow()) {
            e.prevent_default();
            e.set_return_value("");
        }
    });
    let _ = window().add_event_listener_with_callback("beforeunload", guard.as_ref().unchecked_ref());
    guard.forget();
}

/// Start the editor in the page's `<canvas id="lvs-canvas">`.
pub fn start() {
    console_error_panic_hook::set_once();
    install_unload_guard();
    wasm_bindgen_futures::spawn_local(async {
        let doc = window().document().expect("no document");
        let canvas: web_sys::HtmlCanvasElement = doc.get_element_by_id("lvs-canvas").expect("no #lvs-canvas").dyn_into().unwrap();
        let result = eframe::WebRunner::new()
            .start(canvas, eframe::WebOptions::default(), Box::new(|cc| Ok(Box::new(crate::app::App::new(cc, None)))))
            .await;
        if let Some(loading) = doc.get_element_by_id("loading") {
            match result {
                Ok(_) => {
                    let _ = loading.set_attribute("hidden", "");
                }
                Err(e) => loading.set_inner_html(&format!("LV Studio could not start: {e:?}")),
            }
        }
    });
}
