#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tokio::sync::broadcast;

use crate::model::{SurfacePatch, SurfaceSpec, SurfaceSummary, VirtualEvent};

#[derive(Clone, Debug)]
struct StoredSurface {
    spec: SurfaceSpec,
    revision: u64,
    expires_at: Option<Instant>,
}

struct Inner {
    surfaces: HashMap<String, StoredSurface>,
    next_rev: u64,
    events: broadcast::Sender<VirtualEvent>,
    on_change: Option<Arc<dyn Fn() + Send + Sync>>,
}

#[derive(Clone)]
pub struct SurfaceStore {
    inner: Arc<Mutex<Inner>>,
}

impl Default for SurfaceStore {
    fn default() -> Self {
        Self::new()
    }
}

impl SurfaceStore {
    pub fn new() -> Self {
        let (events, _) = broadcast::channel(256);
        Self {
            inner: Arc::new(Mutex::new(Inner {
                surfaces: HashMap::new(),
                next_rev: 0,
                events,
                on_change: None,
            })),
        }
    }

    pub fn set_on_change(&self, cb: Arc<dyn Fn() + Send + Sync>) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.on_change = Some(cb);
        }
    }

    fn notify_change(guard: &Inner) {
        if let Some(cb) = &guard.on_change {
            cb();
        }
    }

    pub fn upsert(&self, id: String, spec: SurfaceSpec) -> SurfaceSummary {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        guard.next_rev += 1;
        let revision = guard.next_rev;
        let expires_at = spec
            .ttl_ms
            .map(|ms| Instant::now() + Duration::from_millis(ms));
        guard.surfaces.insert(
            id.clone(),
            StoredSurface {
                spec: spec.clone(),
                revision,
                expires_at,
            },
        );
        let _ = guard.events.send(VirtualEvent::SurfaceUpserted {
            id: id.clone(),
            revision,
        });
        Self::notify_change(&guard);
        SurfaceSummary { id, spec, revision }
    }

    pub fn patch(&self, id: &str, patch: SurfacePatch) -> Option<SurfaceSummary> {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        Self::prune_expired(&mut guard);
        let existing = guard.surfaces.get(id)?.clone();
        let mut spec = existing.spec;
        if let Some(v) = patch.visible {
            spec.visible = v;
        }
        if let Some(ttl) = patch.ttl_ms {
            spec.ttl_ms = ttl;
        }
        if let Some(p) = patch.placement {
            spec.placement = p;
        }
        if let Some(c) = patch.component {
            spec.component = c;
        }
        guard.next_rev += 1;
        let revision = guard.next_rev;
        let expires_at = spec
            .ttl_ms
            .map(|ms| Instant::now() + Duration::from_millis(ms));
        guard.surfaces.insert(
            id.to_string(),
            StoredSurface {
                spec: spec.clone(),
                revision,
                expires_at,
            },
        );
        let _ = guard.events.send(VirtualEvent::SurfaceUpserted {
            id: id.to_string(),
            revision,
        });
        Self::notify_change(&guard);
        Some(SurfaceSummary {
            id: id.to_string(),
            spec,
            revision,
        })
    }

    pub fn get(&self, id: &str) -> Option<SurfaceSummary> {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        Self::prune_expired(&mut guard);
        guard.surfaces.get(id).map(|s| SurfaceSummary {
            id: id.to_string(),
            spec: s.spec.clone(),
            revision: s.revision,
        })
    }

    pub fn list(&self) -> Vec<SurfaceSummary> {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        Self::prune_expired(&mut guard);
        let mut items: Vec<SurfaceSummary> = guard
            .surfaces
            .iter()
            .map(|(id, s)| SurfaceSummary {
                id: id.clone(),
                spec: s.spec.clone(),
                revision: s.revision,
            })
            .collect();
        items.sort_by(|a, b| a.id.cmp(&b.id));
        items
    }

    pub fn remove(&self, id: &str) -> bool {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let removed = guard.surfaces.remove(id).is_some();
        if removed {
            let _ = guard.events.send(VirtualEvent::SurfaceRemoved {
                id: id.to_string(),
            });
            Self::notify_change(&guard);
        }
        removed
    }

    pub fn sweep_expired(&self) -> usize {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        Self::prune_expired(&mut guard)
    }

    fn prune_expired(guard: &mut Inner) -> usize {
        let now = Instant::now();
        let expired: Vec<String> = guard
            .surfaces
            .iter()
            .filter_map(|(id, s)| {
                s.expires_at
                    .filter(|exp| *exp <= now)
                    .map(|_| id.clone())
            })
            .collect();
        let count = expired.len();
        for id in expired {
            guard.surfaces.remove(&id);
            let _ = guard.events.send(VirtualEvent::SurfaceDismissed {
                id,
                reason: "ttl".to_string(),
            });
        }
        if count > 0 {
            Self::notify_change(guard);
        }
        count
    }

    pub fn emit_action(&self, surface_id: &str, action_id: &str) {
        if let Ok(guard) = self.inner.lock() {
            let _ = guard.events.send(VirtualEvent::ActionTriggered {
                surface_id: surface_id.to_string(),
                action_id: action_id.to_string(),
            });
        }
    }

    pub fn emit_dismissed(&self, surface_id: &str, reason: &str) {
        if let Ok(guard) = self.inner.lock() {
            let _ = guard.events.send(VirtualEvent::SurfaceDismissed {
                id: surface_id.to_string(),
                reason: reason.to_string(),
            });
        }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<VirtualEvent> {
        let guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        guard.events.subscribe()
    }
}
