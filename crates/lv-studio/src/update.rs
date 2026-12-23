//! Background check for a newer LV Studio release on GitHub.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use eframe::egui;

/// Where the update badge links when the API response carries no usable release page.
pub const RELEASES_URL: &str = "https://github.com/georgewoodall82/lv-studio/releases/latest";
#[cfg(not(target_arch = "wasm32"))]
const LATEST_API: &str = "https://api.github.com/repos/georgewoodall82/lv-studio/releases/latest";

#[derive(Clone, Debug)]
pub struct UpdateInfo {
    /// Version without the leading `v`, e.g. `0.7.1`.
    pub version: String,
    pub url: String,
}

#[derive(Clone, Default)]
pub struct UpdateCheck {
    info: Arc<Mutex<Option<UpdateInfo>>>,
    started: Arc<AtomicBool>,
}

impl UpdateCheck {
    /// Start the once-per-launch check in the background (no-op on wasm for now).
    /// `LVS_FAKE_UPDATE=0.7.1` shows a fake badge without touching the network.
    pub fn start(&self, ctx: &egui::Context) {
        if self.started.swap(true, Ordering::SeqCst) {
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Ok(raw) = std::env::var("LVS_FAKE_UPDATE") {
                let version = raw.trim().trim_start_matches(['v', 'V']).to_string();
                if !version.is_empty() && lvs_core::is_newer_version(env!("CARGO_PKG_VERSION"), &version) {
                    if let Ok(mut slot) = self.info.lock() {
                        *slot = Some(UpdateInfo { version, url: RELEASES_URL.into() });
                    }
                    return;
                }
            }
            let info = self.info.clone();
            let ctx = ctx.clone();
            let _ = std::thread::Builder::new().name("update-check".into()).spawn(move || {
                if let Some(found) = fetch_latest(env!("CARGO_PKG_VERSION")) {
                    if let Ok(mut slot) = info.lock() {
                        *slot = Some(found);
                    }
                    ctx.request_repaint();
                }
            });
        }
        #[cfg(target_arch = "wasm32")]
        let _ = ctx;
    }

    pub fn info(&self) -> Option<UpdateInfo> {
        self.info.lock().ok().and_then(|slot| slot.clone())
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn fetch_latest(current: &str) -> Option<UpdateInfo> {
    use std::time::Duration;

    let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(5)).build();
    let resp = agent
        .get(LATEST_API)
        .set("User-Agent", concat!("lv-studio/", env!("CARGO_PKG_VERSION")))
        .set("Accept", "application/vnd.github+json")
        .call()
        .ok()?;
    if !(200..300).contains(&resp.status()) {
        return None;
    }
    let body = resp.into_string().ok()?;
    let v: serde_json::Value = serde_json::from_str(&body).ok()?;
    if v.get("draft").and_then(|x| x.as_bool()).unwrap_or(false) || v.get("prerelease").and_then(|x| x.as_bool()).unwrap_or(false) {
        return None;
    }
    let tag = v.get("tag_name")?.as_str()?.trim();
    if tag.is_empty() || !lvs_core::is_newer_version(current, tag) {
        return None;
    }
    let version = tag.trim_start_matches(['v', 'V']).to_string();
    let url = v
        .get("html_url")
        .and_then(|x| x.as_str())
        .filter(|u| u.starts_with("https://"))
        .unwrap_or(RELEASES_URL)
        .to_string();
    Some(UpdateInfo { version, url })
}
