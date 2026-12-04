#![forbid(unsafe_code)]

use rune::{Env, Runtime};
use virtual_core::components::{SurfaceViewState, render_surface};
use virtual_core::model::*;
use virtual_core::store::SurfaceStore;

fn env_2x() -> Env {
    Env {
        system_dark: true,
        scale: 2.0,
    }
}

#[test]
fn notch_toggles_expanded_on_click_and_emits_action_event() {
    let store = SurfaceStore::new();
    let mut rx = store.subscribe();
    let spec = SurfaceSpec {
        component: ComponentSpec::Notch(NotchSpec {
            title: "Design Sync".into(),
            subtitle: Some("Room 4B · 15:00".into()),
            badge: Some("5m".into()),
            icon: Some("calendar".into()),
            expanded: false,
            actions: vec![NotchAction {
                id: "join".into(),
                label: "Join Call".into(),
                icon: Some("play".into()),
                webhook: None,
            }],
        }),
        placement: Placement::default(),
        visible: true,
        ttl_ms: None,
        theme: None,
    };

    let state = SurfaceViewState::new("meeting", spec, Some(store));
    let mut rt = Runtime::new(state, render_surface, (380.0, 148.0), env_2x());
    rt.frame(0.0);

    assert!(rt.find("notch-action-join").is_none());
    let (nx, ny) = rt.find("notch-pill").expect("notch pill should exist");
    rt.pointer_down(nx, ny);
    rt.pointer_up(nx, ny);
    rt.frame(1.0 / 60.0);

    let (ax, ay) = rt
        .find("notch-action-join")
        .expect("expanded notch action should appear");
    rt.pointer_down(ax, ay);
    rt.pointer_up(ax, ay);
    rt.frame(1.0 / 60.0);

    let ev_upsert = rx.try_recv().expect("sync_to_store should emit SurfaceUpserted");
    assert_eq!(
        ev_upsert,
        VirtualEvent::SurfaceUpserted {
            id: "meeting".into(),
            revision: 1,
        }
    );

    let ev = rx.try_recv().expect("action event should be emitted");
    assert_eq!(
        ev,
        VirtualEvent::ActionTriggered {
            surface_id: "meeting".into(),
            action_id: "join".into(),
        }
    );
}

#[test]
fn progress_bar_renders_fill_proportional_to_value() {
    let spec = SurfaceSpec {
        component: ComponentSpec::ProgressBar(ProgressBarSpec {
            value: Some(0.5),
            indeterminate: false,
            edge: Edge::Top,
            label: Some("Deploying v0.4.2".into()),
            color: None,
            full_span: true,
        }),
        placement: Placement::default(),
        visible: true,
        ttl_ms: None,
        theme: None,
    };
    let state = SurfaceViewState::new("deploy", spec, None);
    let mut rt = Runtime::new(state, render_surface, (400.0, 26.0), env_2x());
    rt.frame(0.0);

    let track = rt.presented("progress-track").expect("track should exist");
    let fill = rt.presented("progress-fill").expect("fill should exist");
    assert!((fill.0[2] / track.0[2] - 0.5).abs() < 0.02);
}

#[test]
fn top_bar_renders_slots_and_ticker_modes() {
    let slots_spec = SurfaceSpec {
        component: ComponentSpec::TopBar(TopBarSpec {
            mode: TopBarMode::Slots,
            items: vec![],
            left: Some("main".into()),
            center: Some("Build 412".into()),
            right: Some("99.9%".into()),
            active_index: 0,
        }),
        placement: Placement::default(),
        visible: true,
        ttl_ms: None,
        theme: None,
    };
    let mut rt = Runtime::new(
        SurfaceViewState::new("bar", slots_spec, None),
        render_surface,
        (720.0, 36.0),
        env_2x(),
    );
    rt.frame(0.0);
    assert!(rt.find("topbar-left").is_some());
    assert!(rt.find("topbar-center").is_some());
    assert!(rt.find("topbar-right").is_some());

    let ticker_spec = SurfaceSpec {
        component: ComponentSpec::TopBar(TopBarSpec {
            mode: TopBarMode::Ticker,
            items: vec![TickerItem {
                text: "Release v2.1 shipped".into(),
                tag: Some("PROD".into()),
                accent: None,
            }],
            left: None,
            center: None,
            right: None,
            active_index: 0,
        }),
        placement: Placement::default(),
        visible: true,
        ttl_ms: None,
        theme: None,
    };
    let mut rt2 = Runtime::new(
        SurfaceViewState::new("ticker", ticker_spec, None),
        render_surface,
        (720.0, 36.0),
        env_2x(),
    );
    rt2.frame(0.0);
    assert!(rt2.find("topbar-ticker-item").is_some());
}

#[test]
fn sidebar_toggles_collapse_and_triggers_action_row() {
    let store = SurfaceStore::new();
    let mut rx = store.subscribe();
    let spec = SurfaceSpec {
        component: ComponentSpec::Sidebar(SidebarSpec {
            title: "Cluster".into(),
            side: Edge::Left,
            collapsed: false,
            sections: vec![SidebarSection {
                heading: Some("Nodes".into()),
                rows: vec![
                    SidebarRow::KeyValue {
                        label: "CPU".into(),
                        value: "34%".into(),
                        badge: Some("OK".into()),
                    },
                    SidebarRow::Progress {
                        label: "Memory".into(),
                        value: 0.65,
                    },
                    SidebarRow::Action {
                        id: "restart".into(),
                        label: "Restart Worker".into(),
                        icon: Some("zap".into()),
                        webhook: None,
                    },
                ],
            }],
        }),
        placement: Placement::default(),
        visible: true,
        ttl_ms: None,
        theme: None,
    };

    let mut rt = Runtime::new(
        SurfaceViewState::new("side", spec, Some(store)),
        render_surface,
        (280.0, 600.0),
        env_2x(),
    );
    rt.frame(0.0);

    let (ax, ay) = rt
        .find("sidebar-action-restart")
        .expect("sidebar action row should exist");
    rt.pointer_down(ax, ay);
    rt.pointer_up(ax, ay);
    rt.frame(1.0 / 60.0);
    assert_eq!(
        rx.try_recv().unwrap(),
        VirtualEvent::ActionTriggered {
            surface_id: "side".into(),
            action_id: "restart".into(),
        }
    );

    let (tx, ty) = rt
        .find("sidebar-toggle")
        .expect("sidebar toggle should exist");
    rt.pointer_down(tx, ty);
    rt.pointer_up(tx, ty);
    rt.frame(1.0 / 60.0);
    assert!(rt.find("sidebar-action-restart").is_none());
}

#[test]
fn dock_item_click_emits_action_event() {
    let store = SurfaceStore::new();
    let mut rx = store.subscribe();
    let spec = SurfaceSpec {
        component: ComponentSpec::Dock(DockSpec {
            vertical: false,
            items: vec![
                DockItem {
                    id: "term".into(),
                    label: "Terminal".into(),
                    icon: Some("terminal".into()),
                    badge: Some(2),
                    active: true,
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
    };

    let mut rt = Runtime::new(
        SurfaceViewState::new("dock", spec, Some(store)),
        render_surface,
        (200.0, 56.0),
        env_2x(),
    );
    rt.frame(0.0);

    let (dx, dy) = rt.find("dock-item-term").expect("dock item should exist");
    rt.pointer_down(dx, dy);
    rt.pointer_up(dx, dy);
    rt.frame(1.0 / 60.0);
    assert_eq!(
        rx.try_recv().unwrap(),
        VirtualEvent::ActionTriggered {
            surface_id: "dock".into(),
            action_id: "term".into(),
        }
    );
}

#[test]
fn flyout_menu_emits_and_dismisses_on_enabled_item_click() {
    let store = SurfaceStore::new();
    let mut rx = store.subscribe();
    let spec = SurfaceSpec {
        component: ComponentSpec::FlyoutMenu(FlyoutMenuSpec {
            title: Some("Quick Actions".into()),
            items: vec![
                FlyoutItem::Item {
                    id: "deploy".into(),
                    label: "Deploy Now".into(),
                    icon: Some("sparkles".into()),
                    shortcut: Some("⌘D".into()),
                    disabled: false,
                    webhook: None,
                },
                FlyoutItem::Separator,
                FlyoutItem::Item {
                    id: "locked".into(),
                    label: "Locked".into(),
                    icon: None,
                    shortcut: None,
                    disabled: true,
                    webhook: None,
                },
            ],
        }),
        placement: Placement::default(),
        visible: true,
        ttl_ms: None,
        theme: None,
    };

    let mut rt = Runtime::new(
        SurfaceViewState::new("menu", spec, Some(store)),
        render_surface,
        (240.0, 140.0),
        env_2x(),
    );
    rt.frame(0.0);

    let (lx, ly) = rt.find("flyout-item-locked").expect("locked item");
    rt.pointer_down(lx, ly);
    rt.pointer_up(lx, ly);
    rt.frame(1.0 / 60.0);
    assert!(!rt.state.dismissed);
    assert!(rx.try_recv().is_err());

    let (dx, dy) = rt.find("flyout-item-deploy").expect("deploy item");
    rt.pointer_down(dx, dy);
    rt.pointer_up(dx, dy);
    rt.frame(1.0 / 60.0);
    assert!(rt.state.dismissed);
    assert_eq!(
        rx.try_recv().unwrap(),
        VirtualEvent::ActionTriggered {
            surface_id: "menu".into(),
            action_id: "deploy".into(),
        }
    );
}
