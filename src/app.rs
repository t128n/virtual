#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::sync::Arc;

use rune::{
    AppSpec, Display, Key, KeyEvent, MacWindowOptions, RunOptions, Tx, Waker, WindowHandle,
    WindowOptions, WindowSpec, el,
};

use crate::api;
use crate::components::{SurfaceViewState, render_surface};
use crate::geometry::{DisplayRect, resolve_geometry};
use crate::model::*;
use crate::store::SurfaceStore;

pub fn is_rune_tooling_invocation() -> bool {
    std::env::args().any(|a| {
        matches!(
            a.as_str(),
            "--snap"
                | "--tree"
                | "--frames"
                | "--strip"
                | "--first-pixels"
                | "--list-scenes"
                | "--list-windows"
                | "--help"
        )
    })
}

struct ActiveWindow {
    handle: WindowHandle,
    revision: u64,
    waker: Arc<std::sync::Mutex<Option<Waker>>>,
}

struct ControllerState {
    store: SurfaceStore,
    displays: Vec<DisplayRect>,
    windows: HashMap<String, ActiveWindow>,
    listen: String,
    token: Option<String>,
}

fn display_to_rect(d: &Display) -> DisplayRect {
    let scale = (d.scale as f32).max(1.0);
    DisplayRect {
        x: d.position.0 as f32 / scale,
        y: d.position.1 as f32 / scale,
        width: d.size.0 as f32 / scale,
        height: d.size.1 as f32 / scale,
        scale,
    }
}

fn default_display_rect() -> DisplayRect {
    DisplayRect {
        x: 0.0,
        y: 0.0,
        width: 1440.0,
        height: 900.0,
        scale: 2.0,
    }
}

fn select_display(displays: &[DisplayRect], target: &MonitorTarget) -> DisplayRect {
    match target {
        MonitorTarget::Index(i) => displays
            .get(*i)
            .or_else(|| displays.first())
            .copied()
            .unwrap_or_else(default_display_rect),
        MonitorTarget::Named(_) => displays
            .first()
            .copied()
            .unwrap_or_else(default_display_rect),
    }
}

fn surface_default_state() -> SurfaceViewState {
    SurfaceViewState::new(
        "default",
        SurfaceSpec {
            component: ComponentSpec::ProgressBar(ProgressBarSpec {
                value: Some(0.0),
                indeterminate: false,
                edge: Edge::Top,
                label: None,
                color: None,
                full_span: true,
            }),
            placement: Placement::default(),
            visible: false,
            ttl_ms: None,
            theme: None,
        },
        None,
    )
}

fn surface_setup(s: &mut SurfaceViewState, waker: Waker) {
    if let Ok(mut guard) = s.waker.lock() {
        *guard = Some(waker);
    }
}

fn surface_poll(s: &mut SurfaceViewState, _t: f64, _tx: &mut Tx) -> bool {
    if let Some(store) = &s.store
        && let Some(latest) = store.get(&s.id)
        && latest.spec != s.spec
    {
        s.spec = latest.spec;
        return true;
    }
    false
}

fn surface_on_key(s: &mut SurfaceViewState, ev: &KeyEvent, _tx: &mut Tx) -> bool {
    if matches!(s.spec.component, ComponentSpec::FlyoutMenu(_))
        && matches!(ev.key, Key::Escape)
    {
        s.dismissed = true;
        if let Some(store) = &s.store {
            store.emit_dismissed(&s.id, "escape");
            store.remove(&s.id);
        }
        return true;
    }
    false
}

fn controller_default_state() -> ControllerState {
    ControllerState {
        store: SurfaceStore::new(),
        displays: Vec::new(),
        windows: HashMap::new(),
        listen: "127.0.0.1:7777".to_string(),
        token: None,
    }
}

fn controller_setup(s: &mut ControllerState, waker: Waker) {
    let wake_cb: Arc<dyn Fn() + Send + Sync> = Arc::new(move || waker());
    s.store.set_on_change(wake_cb);

    let store_srv = s.store.clone();
    let listen = s.listen.clone();
    let token = s.token.clone();
    std::thread::spawn(move || {
        let Ok(rt) = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
        else {
            eprintln!("virtual: failed to build tokio runtime");
            return;
        };
        rt.block_on(async move {
            let sweep_store = store_srv.clone();
            tokio::spawn(async move {
                let mut interval =
                    tokio::time::interval(std::time::Duration::from_millis(250));
                loop {
                    interval.tick().await;
                    sweep_store.sweep_expired();
                }
            });

            let router = api::router(store_srv, token);
            let Ok(listener) = tokio::net::TcpListener::bind(&listen).await else {
                eprintln!("virtual: failed to bind HTTP server on {listen}");
                return;
            };
            eprintln!("virtual: listening on http://{listen}");
            if let Err(err) = axum::serve(listener, router).await {
                eprintln!("virtual: HTTP server exited with error: {err}");
            }
        });
    });
}

fn controller_poll(s: &mut ControllerState, _t: f64, _tx: &mut Tx) -> bool {
    let current = s.store.list();
    let mut seen = std::collections::HashSet::new();

    for summary in current {
        seen.insert(summary.id.clone());
        if let Some(existing) = s.windows.get_mut(&summary.id) {
            if existing.revision != summary.revision {
                let disp = select_display(&s.displays, &summary.spec.placement.monitor);
                let geom = resolve_geometry(
                    &summary.spec,
                    disp,
                    [disp.width / 2.0, disp.height / 2.0],
                );
                existing.handle.set_visible(summary.spec.visible);
                let _ = existing.handle.set_click_through(geom.click_through);
                existing
                    .handle
                    .set_position(geom.physical_position(disp.scale));
                existing.handle.resize((geom.width, geom.height));
                existing.revision = summary.revision;
                if let Ok(guard) = existing.waker.lock()
                    && let Some(w) = &*guard
                {
                    w();
                }
            }
        } else {
            let win = spawn_surface_window(&summary.id, &summary, &s.store, &s.displays);
            s.windows.insert(summary.id, win);
        }
    }

    let to_remove: Vec<String> = s
        .windows
        .keys()
        .filter(|id| !seen.contains(*id))
        .cloned()
        .collect();
    for id in to_remove {
        if let Some(win) = s.windows.remove(&id) {
            win.handle.close();
        }
    }

    false
}

fn spawn_surface_window(
    id: &str,
    summary: &SurfaceSummary,
    store: &SurfaceStore,
    displays: &[DisplayRect],
) -> ActiveWindow {
    let disp = select_display(displays, &summary.spec.placement.monitor);
    let geom = resolve_geometry(&summary.spec, disp, [disp.width / 2.0, disp.height / 2.0]);
    let initial_state = SurfaceViewState::new(id, summary.spec.clone(), Some(store.clone()));
    let child_waker = initial_state.waker.clone();

    let spec = AppSpec {
        setup: Some(surface_setup),
        poll: Some(surface_poll),
        on_key: Some(surface_on_key),
        ..AppSpec::new(
            "virtual-surface",
            (geom.width, geom.height),
            surface_default_state,
            render_surface,
        )
    };

    let win_opts = WindowOptions {
        transparent: true,
        borderless: true,
        click_through: geom.click_through,
        always_on_top: geom.always_on_top,
        visible: summary.spec.visible,
        position: Some(geom.physical_position(disp.scale)),
        min_size: Some((0.0, 0.0)),
        max_size: None,
        resizable: false,
        ..Default::default()
    }
    .macos(MacWindowOptions::default().nonactivating_panel(true));

    let handle = rune::open_window(
        WindowSpec::new(format!("surface-{id}"), spec)
            .state(initial_state)
            .configured_options(win_opts),
    );

    ActiveWindow {
        handle,
        revision: summary.revision,
        waker: child_waker,
    }
}

pub fn run_daemon(listen: String, token: Option<String>, store: SurfaceStore) {
    rune::run_windows_with_args(
        RunOptions { accessory: true },
        std::iter::empty::<String>(),
        move |displays| {
            let rects: Vec<DisplayRect> = if displays.is_empty() {
                vec![default_display_rect()]
            } else {
                displays.iter().map(display_to_rect).collect()
            };

            let controller = ControllerState {
                store,
                displays: rects,
                windows: HashMap::new(),
                listen,
                token,
            };

            let spec = AppSpec {
                setup: Some(controller_setup),
                poll: Some(controller_poll),
                ..AppSpec::new(
                    "virtual-controller",
                    (1.0, 1.0),
                    controller_default_state,
                    |_, _| el(),
                )
            };

            let opts = WindowOptions {
                visible: false,
                borderless: true,
                transparent: true,
                min_size: Some((0.0, 0.0)),
                resizable: false,
                ..Default::default()
            };

            vec![
                WindowSpec::new("controller", spec)
                    .state(controller)
                    .options(opts),
            ]
        },
    );
}
