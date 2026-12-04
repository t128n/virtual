#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use rune::tok::type_;
use rune::{
    AppSpec, Color, Cx, Display, El, Key, KeyEvent, MacWindowOptions, RunOptions, Tx, Waker,
    WindowHandle, WindowOptions, WindowSpec, col, el, row, text,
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
    waker: Arc<Mutex<Option<Waker>>>,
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

fn select_display<'a>(displays: &'a [DisplayRect], target: &MonitorTarget) -> DisplayRect {
    match target {
        MonitorTarget::Index(i) => displays.get(*i).copied().unwrap_or_else(|| displays[0]),
        MonitorTarget::Named(_) => displays[0],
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
            let _ = axum::serve(listener, router).await;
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
                vec![DisplayRect {
                    x: 0.0,
                    y: 0.0,
                    width: 1440.0,
                    height: 900.0,
                    scale: 2.0,
                }]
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

#[derive(Clone, Default)]
pub struct ShowcaseState {
    pub scene: ShowcaseScene,
}

#[derive(Clone, Copy, Default)]
pub enum ShowcaseScene {
    #[default]
    All,
    NotchExpanded,
    TopBarTicker,
    Sidebar,
    ProgressBar,
    Dock,
    FlyoutMenu,
}

fn sample_notch(expanded: bool) -> SurfaceSpec {
    SurfaceSpec {
        component: ComponentSpec::Notch(NotchSpec {
            title: "Design Review · Eng".into(),
            subtitle: Some("Google Meet · Starting in 5m".into()),
            badge: Some("5m".into()),
            icon: Some("calendar".into()),
            expanded,
            actions: vec![
                NotchAction {
                    id: "join".into(),
                    label: "Join Call".into(),
                    icon: Some("play".into()),
                    webhook: None,
                },
                NotchAction {
                    id: "snooze".into(),
                    label: "Snooze".into(),
                    icon: Some("clock".into()),
                    webhook: None,
                },
            ],
        }),
        placement: Placement::default(),
        visible: true,
        ttl_ms: None,
        theme: None,
    }
}

fn sample_top_bar() -> SurfaceSpec {
    SurfaceSpec {
        component: ComponentSpec::TopBar(TopBarSpec {
            mode: TopBarMode::Ticker,
            items: vec![
                TickerItem {
                    text: "virtual v0.1.0 · Linear/OpenCode-Rune HUD".into(),
                    tag: Some("LIVE".into()),
                    accent: Some("#5E6AD2".into()),
                },
                TickerItem {
                    text: "PR #142 merged to main".into(),
                    tag: Some("GIT".into()),
                    accent: Some("#42C287".into()),
                },
            ],
            left: None,
            center: None,
            right: None,
            active_index: 0,
        }),
        placement: Placement::default(),
        visible: true,
        ttl_ms: None,
        theme: None,
    }
}

fn sample_sidebar() -> SurfaceSpec {
    SurfaceSpec {
        component: ComponentSpec::Sidebar(SidebarSpec {
            title: "System HUD".into(),
            side: Edge::Left,
            collapsed: false,
            sections: vec![
                SidebarSection {
                    heading: Some("Deployments".into()),
                    rows: vec![
                        SidebarRow::KeyValue {
                            label: "Production".into(),
                            value: "v2.4.1".into(),
                            badge: Some("OK".into()),
                        },
                        SidebarRow::Progress {
                            label: "Rollout".into(),
                            value: 0.72,
                        },
                    ],
                },
                SidebarSection {
                    heading: Some("Controls".into()),
                    rows: vec![SidebarRow::Action {
                        id: "promote".into(),
                        label: "Promote Canary".into(),
                        icon: Some("sparkles".into()),
                        webhook: None,
                    }],
                },
            ],
        }),
        placement: Placement::default(),
        visible: true,
        ttl_ms: None,
        theme: None,
    }
}

fn sample_progress() -> SurfaceSpec {
    SurfaceSpec {
        component: ComponentSpec::ProgressBar(ProgressBarSpec {
            value: Some(0.68),
            indeterminate: false,
            edge: Edge::Top,
            label: Some("Compiling release artifacts".into()),
            color: Some("#5E6AD2".into()),
            full_span: true,
        }),
        placement: Placement::default(),
        visible: true,
        ttl_ms: None,
        theme: None,
    }
}

fn sample_dock() -> SurfaceSpec {
    SurfaceSpec {
        component: ComponentSpec::Dock(DockSpec {
            vertical: false,
            items: vec![
                DockItem {
                    id: "term".into(),
                    label: "Terminal".into(),
                    icon: Some("terminal".into()),
                    badge: None,
                    active: true,
                    webhook: None,
                },
                DockItem {
                    id: "git".into(),
                    label: "Branches".into(),
                    icon: Some("git-branch".into()),
                    badge: Some(3),
                    active: false,
                    webhook: None,
                },
                DockItem {
                    id: "bell".into(),
                    label: "Alerts".into(),
                    icon: Some("bell".into()),
                    badge: None,
                    active: false,
                    webhook: None,
                },
                DockItem {
                    id: "search".into(),
                    label: "Search".into(),
                    icon: Some("search".into()),
                    badge: None,
                    active: false,
                    webhook: None,
                },
            ],
        }),
        placement: Placement::default(),
        visible: true,
        ttl_ms: None,
        theme: None,
    }
}

fn sample_flyout() -> SurfaceSpec {
    SurfaceSpec {
        component: ComponentSpec::FlyoutMenu(FlyoutMenuSpec {
            title: Some("Workspace Actions".into()),
            items: vec![
                FlyoutItem::Item {
                    id: "run".into(),
                    label: "Run Build".into(),
                    icon: Some("play".into()),
                    shortcut: Some("⌘R".into()),
                    disabled: false,
                    webhook: None,
                },
                FlyoutItem::Item {
                    id: "branch".into(),
                    label: "Switch Branch".into(),
                    icon: Some("git-branch".into()),
                    shortcut: Some("⌘B".into()),
                    disabled: false,
                    webhook: None,
                },
                FlyoutItem::Separator,
                FlyoutItem::Item {
                    id: "deploy".into(),
                    label: "Deploy Prod".into(),
                    icon: Some("sparkles".into()),
                    shortcut: Some("⌘⇧D".into()),
                    disabled: true,
                    webhook: None,
                },
            ],
        }),
        placement: Placement::default(),
        visible: true,
        ttl_ms: None,
        theme: None,
    }
}

fn showcase_view(s: &ShowcaseState, cx: &mut Cx<ShowcaseState>) -> El {
    let _ = cx;
    let bg = Color {
        r: 0.031,
        g: 0.035,
        b: 0.043,
        a: 1.0,
    };

    let render_box = |spec: SurfaceSpec, w: f32, h: f32| {
        let mut st = SurfaceViewState::new("showcase", spec, None);
        // Render directly using a static view via showcase helper
        let _ = (w, h, &mut st);
        el()
    };
    let _ = render_box;

    let render_spec = |spec: SurfaceSpec| {
        let t = crate::theme::VirtualTheme::dark(spec.theme.as_ref());
        match &spec.component {
            ComponentSpec::Notch(n) => {
                // Static showcase mirror
                let mut hdr = row()
                    .w_full()
                    .items_center()
                    .gap(10.0)
                    .px(14.0)
                    .py(8.0)
                    .child(crate::icons::render_icon(
                        n.icon.as_deref().unwrap_or("calendar"),
                        14.0,
                        t.accent,
                    ))
                    .child(text(n.title.clone()).font(type_::LABEL).color(t.text).grow(1.0));
                if let Some(b) = &n.badge {
                    hdr = hdr.child(
                        el().px(8.0)
                            .py(2.0)
                            .radius(10.0)
                            .fill(t.accent_soft)
                            .border(1.0, t.accent.alpha(0.35))
                            .child(text(b.clone()).font(type_::LABEL).color(t.accent)),
                    );
                }
                let mut card = col()
                    .w_full()
                    .radius(20.0)
                    .fill(t.surface)
                    .border(1.0, t.border)
                    .child(hdr);
                if n.expanded {
                    let mut drawer = col().w_full().px(14.0).pb(12.0).gap(10.0);
                    if let Some(sub) = &n.subtitle {
                        drawer = drawer
                            .child(text(sub.clone()).font(type_::BODY).color(t.text_secondary));
                    }
                    let mut ar = row().w_full().gap(8.0);
                    for a in &n.actions {
                        ar = ar.child(
                            row()
                                .items_center()
                                .gap(6.0)
                                .px(10.0)
                                .py(6.0)
                                .radius(8.0)
                                .fill(t.surface_elevated)
                                .border(1.0, t.border_strong)
                                .child(text(a.label.clone()).font(type_::LABEL).color(t.text)),
                        );
                    }
                    card = card.child(drawer.child(ar));
                }
                card
            }
            ComponentSpec::TopBar(tb) => crate::components::top_bar::view(tb, &t),
            ComponentSpec::ProgressBar(pb) => crate::components::progress_bar::view(pb, &t),
            ComponentSpec::Sidebar(sb) => {
                let mut panel = col()
                    .w_full()
                    .h_full()
                    .padding(14.0)
                    .gap(12.0)
                    .radius(14.0)
                    .fill(t.surface)
                    .border(1.0, t.border)
                    .child(text(sb.title.clone()).font(type_::TITLE).color(t.text));
                for sec in &sb.sections {
                    if let Some(h) = &sec.heading {
                        panel = panel.child(
                            text(h.to_uppercase())
                                .font(type_::LABEL)
                                .color(t.text_muted),
                        );
                    }
                    for r in &sec.rows {
                        if let SidebarRow::KeyValue { label, value, badge } = r {
                            panel = panel.child(
                                row()
                                    .w_full()
                                    .justify_between()
                                    .px(10.0)
                                    .py(7.0)
                                    .radius(8.0)
                                    .fill(t.surface_elevated)
                                    .border(1.0, t.border)
                                    .child(text(label.clone()).font(type_::LABEL).color(t.text_secondary))
                                    .child(text(badge.clone().unwrap_or_else(|| value.clone())).font(type_::LABEL).color(t.accent)),
                            );
                        } else if let SidebarRow::Progress { label, value } = r {
                            panel = panel.child(
                                col()
                                    .w_full()
                                    .px(10.0)
                                    .py(8.0)
                                    .gap(6.0)
                                    .radius(8.0)
                                    .fill(t.surface_elevated)
                                    .border(1.0, t.border)
                                    .child(text(label.clone()).font(type_::LABEL).color(t.text_secondary))
                                    .child(
                                        row()
                                            .w_full()
                                            .h(4.0)
                                            .radius(2.0)
                                            .fill(t.track)
                                            .child(el().h_full().grow(*value).radius(2.0).fill(t.accent))
                                            .child(el().grow(1.0 - *value)),
                                    ),
                            );
                        } else if let SidebarRow::Action { label, .. } = r {
                            panel = panel.child(
                                row()
                                    .w_full()
                                    .px(10.0)
                                    .py(8.0)
                                    .radius(8.0)
                                    .fill(t.surface_elevated)
                                    .border(1.0, t.border_strong)
                                    .child(text(label.clone()).font(type_::LABEL).color(t.text)),
                            );
                        }
                    }
                }
                panel
            }
            ComponentSpec::Dock(d) => {
                let mut bar = row()
                    .center()
                    .gap(8.0)
                    .px(10.0)
                    .py(8.0)
                    .radius(16.0)
                    .fill(t.surface)
                    .border(1.0, t.border);
                for item in &d.items {
                    bar = bar.child(
                        col()
                            .size(38.0, 38.0)
                            .center()
                            .radius(10.0)
                            .fill(if item.active { t.accent_soft } else { t.surface_elevated })
                            .border(1.0, if item.active { t.accent.alpha(0.45) } else { t.border })
                            .child(crate::icons::render_icon(
                                item.icon.as_deref().unwrap_or(&item.label),
                                16.0,
                                if item.active { t.accent } else { t.text },
                            )),
                    );
                }
                bar
            }
            ComponentSpec::FlyoutMenu(fm) => {
                let mut m = col()
                    .w_full()
                    .padding(8.0)
                    .gap(3.0)
                    .radius(12.0)
                    .fill(t.surface)
                    .border(1.0, t.border_strong);
                if let Some(title) = &fm.title {
                    m = m.child(
                        el().px(8.0)
                            .py(4.0)
                            .child(text(title.clone()).font(type_::LABEL).color(t.text_muted)),
                    );
                }
                for it in &fm.items {
                    match it {
                        FlyoutItem::Separator => {
                            m = m.child(el().w_full().h(1.0).my(3.0).fill(t.border));
                        }
                        FlyoutItem::Item {
                            label,
                            shortcut,
                            disabled,
                            ..
                        } => {
                            let c = if *disabled { t.text_muted } else { t.text };
                            let mut r = row()
                                .w_full()
                                .justify_between()
                                .px(8.0)
                                .py(6.0)
                                .radius(7.0)
                                .child(text(label.clone()).font(type_::LABEL).color(c));
                            if let Some(sc) = shortcut {
                                r = r.child(text(sc.clone()).font(type_::LABEL).color(t.text_muted));
                            }
                            m = m.child(r);
                        }
                    }
                }
                m
            }
        }
    };

    match s.scene {
        ShowcaseScene::All => col()
            .w_full()
            .h_full()
            .fill(bg)
            .padding(20.0)
            .gap(16.0)
            .child(el().w_full().h(26.0).child(render_spec(sample_progress())))
            .child(el().w_full().h(36.0).child(render_spec(sample_top_bar())))
            .child(
                row()
                    .w_full()
                    .grow(1.0)
                    .gap(20.0)
                    .child(el().w(260.0).h_full().child(render_spec(sample_sidebar())))
                    .child(
                        col()
                            .grow(1.0)
                            .h_full()
                            .justify_between()
                            .items_center()
                            .child(el().w(380.0).child(render_spec(sample_notch(true))))
                            .child(el().w(240.0).child(render_spec(sample_flyout())))
                            .child(render_spec(sample_dock())),
                    ),
            ),
        ShowcaseScene::NotchExpanded => col()
            .w_full()
            .h_full()
            .fill(bg)
            .center()
            .child(el().w(380.0).child(render_spec(sample_notch(true)))),
        ShowcaseScene::TopBarTicker => col()
            .w_full()
            .h_full()
            .fill(bg)
            .center()
            .padding(24.0)
            .child(el().w_full().h(36.0).child(render_spec(sample_top_bar()))),
        ShowcaseScene::Sidebar => col()
            .w_full()
            .h_full()
            .fill(bg)
            .center()
            .padding(20.0)
            .child(el().w(280.0).h_full().child(render_spec(sample_sidebar()))),
        ShowcaseScene::ProgressBar => col()
            .w_full()
            .h_full()
            .fill(bg)
            .center()
            .padding(20.0)
            .child(el().w_full().h(26.0).child(render_spec(sample_progress()))),
        ShowcaseScene::Dock => col()
            .w_full()
            .h_full()
            .fill(bg)
            .center()
            .child(render_spec(sample_dock())),
        ShowcaseScene::FlyoutMenu => col()
            .w_full()
            .h_full()
            .fill(bg)
            .center()
            .child(el().w(240.0).child(render_spec(sample_flyout()))),
    }
}

pub fn run_showcase() {
    rune::run(AppSpec::<ShowcaseState> {
        scenes: &[
            ("all", |s| s.scene = ShowcaseScene::All),
            ("notch", |s| s.scene = ShowcaseScene::NotchExpanded),
            ("top-bar", |s| s.scene = ShowcaseScene::TopBarTicker),
            ("sidebar", |s| s.scene = ShowcaseScene::Sidebar),
            ("progress-bar", |s| s.scene = ShowcaseScene::ProgressBar),
            ("dock", |s| s.scene = ShowcaseScene::Dock),
            ("flyout-menu", |s| s.scene = ShowcaseScene::FlyoutMenu),
        ],
        ..AppSpec::new("virtual-showcase", (1024.0, 640.0), ShowcaseState::default, showcase_view)
    });
}
