#![forbid(unsafe_code)]

pub mod dock;
pub mod flyout_menu;
pub mod notch;
pub mod progress_bar;
pub mod sidebar;
pub mod top_bar;

use std::sync::{Arc, Mutex};

use rune::{Cx, El, Waker, el};

use crate::model::{ComponentSpec, SurfaceSpec};
use crate::store::SurfaceStore;
use crate::theme::VirtualTheme;

#[derive(Clone)]
pub struct SurfaceViewState {
    pub id: String,
    pub spec: SurfaceSpec,
    pub store: Option<SurfaceStore>,
    pub dismissed: bool,
    pub waker: Arc<Mutex<Option<Waker>>>,
}

impl SurfaceViewState {
    pub fn new(id: impl Into<String>, spec: SurfaceSpec, store: Option<SurfaceStore>) -> Self {
        Self {
            id: id.into(),
            spec,
            store,
            dismissed: false,
            waker: Arc::new(Mutex::new(None)),
        }
    }

    pub fn trigger_action(&self, action_id: &str, webhook: Option<&str>) {
        if let Some(store) = &self.store {
            store.emit_action(&self.id, action_id);
        }
        if let Some(url) = webhook {
            let url = url.to_string();
            let surface_id = self.id.clone();
            let action_id = action_id.to_string();
            std::thread::spawn(move || {
                let Ok(rt) = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                else {
                    return;
                };
                rt.block_on(async move {
                    let client = reqwest::Client::new();
                    let _ = client
                        .post(&url)
                        .json(&serde_json::json!({
                            "event": "action-triggered",
                            "surface_id": surface_id,
                            "action_id": action_id,
                        }))
                        .send()
                        .await;
                });
            });
        }
    }
}

pub fn render_surface(state: &SurfaceViewState, cx: &mut Cx<SurfaceViewState>) -> El {
    if !state.spec.visible || state.dismissed {
        return el().w_full().h_full();
    }
    let t = VirtualTheme::dark(state.spec.theme.as_ref());
    match &state.spec.component {
        ComponentSpec::Notch(n) => notch::view(n, &t, cx),
        ComponentSpec::TopBar(tb) => top_bar::view(tb, &t),
        ComponentSpec::Sidebar(sb) => sidebar::view(sb, &t, cx),
        ComponentSpec::ProgressBar(pb) => progress_bar::view(pb, &t),
        ComponentSpec::Dock(d) => dock::view(d, &t, cx),
        ComponentSpec::FlyoutMenu(fm) => flyout_menu::view(fm, &t, cx),
    }
}
