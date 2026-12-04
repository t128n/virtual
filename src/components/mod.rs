#![forbid(unsafe_code)]

pub mod dock;
pub mod flyout_menu;
pub mod notch;
pub mod progress_bar;
pub mod sidebar;
pub mod top_bar;

use std::sync::{Arc, Mutex, OnceLock};

use rune::{Cx, El, Waker, el};
use tokio::sync::mpsc;

use crate::model::{ComponentSpec, SurfaceSpec};
use crate::store::SurfaceStore;
use crate::theme::VirtualTheme;

struct WebhookJob {
    url: String,
    surface_id: String,
    action_id: String,
}

fn webhook_sender() -> &'static mpsc::UnboundedSender<WebhookJob> {
    static TX: OnceLock<mpsc::UnboundedSender<WebhookJob>> = OnceLock::new();
    TX.get_or_init(|| {
        let (tx, mut rx) = mpsc::unbounded_channel::<WebhookJob>();
        std::thread::spawn(move || {
            let Ok(rt) = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            else {
                return;
            };
            rt.block_on(async move {
                let client = reqwest::Client::new();
                while let Some(job) = rx.recv().await {
                    if let Err(err) = client
                        .post(&job.url)
                        .json(&serde_json::json!({
                            "event": "action-triggered",
                            "surface_id": job.surface_id,
                            "action_id": job.action_id,
                        }))
                        .send()
                        .await
                    {
                        eprintln!("virtual: webhook {} failed: {err}", job.url);
                    }
                }
            });
        });
        tx
    })
}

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

    /// Persists local UI state changes (e.g. notch expand / sidebar collapse)
    /// back into the store so the controller resizes/repositions the window.
    pub fn sync_to_store(&self) {
        if let Some(store) = &self.store {
            store.upsert(self.id.clone(), self.spec.clone());
        }
    }

    pub fn trigger_action(&self, action_id: &str, webhook: Option<&str>) {
        if let Some(store) = &self.store {
            store.emit_action(&self.id, action_id);
        }
        if let Some(url) = webhook {
            let _ = webhook_sender().send(WebhookJob {
                url: url.to_string(),
                surface_id: self.id.clone(),
                action_id: action_id.to_string(),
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
