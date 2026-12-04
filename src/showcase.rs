#![forbid(unsafe_code)]

use rune::tok::type_;
use rune::{AppSpec, Color, Cx, El, col, el, row, text};

use crate::components::{dock, flyout_menu, notch, progress_bar, sidebar, top_bar, SurfaceViewState};
use crate::model::*;
use crate::theme::VirtualTheme;

#[derive(Clone, Default)]
pub struct ShowcaseState {
    pub scene: ShowcaseScene,
    pub dummy: Option<SurfaceViewState>,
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

fn render_spec_preview(spec: &SurfaceSpec) -> El {
    let t = VirtualTheme::dark(spec.theme.as_ref());
    match &spec.component {
        ComponentSpec::TopBar(tb) => top_bar::view(tb, &t),
        ComponentSpec::ProgressBar(pb) => progress_bar::view(pb, &t),
        ComponentSpec::Notch(n) => {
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
                        .child(text(b.clone()).font(type_::LABEL.mono()).color(t.accent)),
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
        ComponentSpec::Sidebar(sb) => sidebar::view_static(sb, &t),
        ComponentSpec::Dock(d) => dock::view_static(d, &t),
        ComponentSpec::FlyoutMenu(fm) => flyout_menu::view_static(fm, &t),
    }
}

fn showcase_view(s: &ShowcaseState, _cx: &mut Cx<ShowcaseState>) -> El {
    let _ = (&notch::view, &sidebar::view, &dock::view, &flyout_menu::view);
    let bg = Color {
        r: 0.031,
        g: 0.035,
        b: 0.043,
        a: 1.0,
    };

    match s.scene {
        ShowcaseScene::All => col()
            .w_full()
            .h_full()
            .fill(bg)
            .padding(20.0)
            .gap(16.0)
            .child(el().w_full().h(26.0).child(render_spec_preview(&sample_progress())))
            .child(el().w_full().h(36.0).child(render_spec_preview(&sample_top_bar())))
            .child(
                row()
                    .w_full()
                    .grow(1.0)
                    .gap(20.0)
                    .child(el().w(260.0).h_full().child(render_spec_preview(&sample_sidebar())))
                    .child(
                        col()
                            .grow(1.0)
                            .h_full()
                            .justify_between()
                            .items_center()
                            .child(el().w(380.0).child(render_spec_preview(&sample_notch(true))))
                            .child(el().w(240.0).child(render_spec_preview(&sample_flyout())))
                            .child(render_spec_preview(&sample_dock())),
                    ),
            ),
        ShowcaseScene::NotchExpanded => col()
            .w_full()
            .h_full()
            .fill(bg)
            .center()
            .child(el().w(380.0).child(render_spec_preview(&sample_notch(true)))),
        ShowcaseScene::TopBarTicker => col()
            .w_full()
            .h_full()
            .fill(bg)
            .center()
            .padding(24.0)
            .child(el().w_full().h(36.0).child(render_spec_preview(&sample_top_bar()))),
        ShowcaseScene::Sidebar => col()
            .w_full()
            .h_full()
            .fill(bg)
            .center()
            .padding(20.0)
            .child(el().w(280.0).h_full().child(render_spec_preview(&sample_sidebar()))),
        ShowcaseScene::ProgressBar => col()
            .w_full()
            .h_full()
            .fill(bg)
            .center()
            .padding(20.0)
            .child(el().w_full().h(26.0).child(render_spec_preview(&sample_progress()))),
        ShowcaseScene::Dock => col()
            .w_full()
            .h_full()
            .fill(bg)
            .center()
            .child(render_spec_preview(&sample_dock())),
        ShowcaseScene::FlyoutMenu => col()
            .w_full()
            .h_full()
            .fill(bg)
            .center()
            .child(el().w(240.0).child(render_spec_preview(&sample_flyout()))),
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
