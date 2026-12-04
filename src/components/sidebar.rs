#![forbid(unsafe_code)]

use rune::tok::{motion, type_};
use rune::{Cx, El, col, el, row, text};

use crate::icons::render_icon;
use crate::model::{ComponentSpec, Edge, SidebarRow, SidebarSpec};
use crate::theme::VirtualTheme;

use super::SurfaceViewState;

pub fn view(spec: &SidebarSpec, t: &VirtualTheme, _cx: &mut Cx<SurfaceViewState>) -> El {
    view_static(spec, t)
}

pub fn view_static(spec: &SidebarSpec, t: &VirtualTheme) -> El {
    let toggle_icon = match (&spec.side, spec.collapsed) {
        (Edge::Right, true) | (Edge::Left, false) => "chevron-left",
        _ => "chevron-right",
    };

    let toggle_btn = el()
        .key("sidebar-toggle")
        .size(26.0, 26.0)
        .radius(6.0)
        .center()
        .fill(t.surface_elevated)
        .border(1.0, t.border)
        .hover(t.surface_hover)
        .on_press(|s: &mut SurfaceViewState| {
            if let ComponentSpec::Sidebar(ref mut sb) = s.spec.component {
                sb.collapsed = !sb.collapsed;
            }
            s.sync_to_store();
        })
        .child(render_icon(toggle_icon, 14.0, t.text_secondary));

    if spec.collapsed {
        return col()
            .key("sidebar-surface")
            .w_full()
            .h_full()
            .items_center()
            .py(12.0)
            .radius(14.0)
            .fill(t.surface)
            .border(1.0, t.border)
            .motion(motion::SNAPPY)
            .child(toggle_btn);
    }

    let mut panel = col()
        .key("sidebar-surface")
        .w_full()
        .h_full()
        .padding(14.0)
        .gap(14.0)
        .radius(14.0)
        .fill(t.surface)
        .border(1.0, t.border)
        .motion(motion::SNAPPY)
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .child(text(spec.title.clone()).font(type_::TITLE).color(t.text))
                .child(toggle_btn),
        );

    for section in &spec.sections {
        let mut sec = col().w_full().gap(6.0);
        if let Some(heading) = &section.heading {
            sec = sec.child(
                text(heading.to_uppercase())
                    .font(type_::LABEL)
                    .color(t.text_muted),
            );
        }

        for r in &section.rows {
            sec = sec.child(render_row(r, t));
        }
        panel = panel.child(sec);
    }

    panel
}

fn render_row(r: &SidebarRow, t: &VirtualTheme) -> El {
    match r {
        SidebarRow::KeyValue { label, value, badge } => {
            let mut line = row()
                .w_full()
                .items_center()
                .justify_between()
                .px(10.0)
                .py(7.0)
                .radius(8.0)
                .fill(t.surface_elevated)
                .border(1.0, t.border)
                .child(text(label.clone()).font(type_::LABEL).color(t.text_secondary));

            let mut right = row().items_center().gap(6.0).child(
                text(value.clone()).font(type_::LABEL).color(t.text),
            );
            if let Some(b) = badge {
                right = right.child(
                    el().px(6.0)
                        .py(2.0)
                        .radius(6.0)
                        .fill(t.accent_soft)
                        .child(text(b.clone()).font(type_::LABEL).color(t.accent)),
                );
            }
            line = line.child(right);
            line
        }
        SidebarRow::Progress { label, value } => {
            let pct = value.clamp(0.0, 1.0);
            col()
                .w_full()
                .px(10.0)
                .py(8.0)
                .gap(6.0)
                .radius(8.0)
                .fill(t.surface_elevated)
                .border(1.0, t.border)
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .child(text(label.clone()).font(type_::LABEL).color(t.text_secondary))
                        .child(text(format!("{:.0}%", pct * 100.0)).font(type_::LABEL.mono()).color(t.text)),
                )
                .child(
                    row()
                        .w_full()
                        .h(4.0)
                        .radius(2.0)
                        .fill(t.track)
                        .child(el().h_full().grow(pct.max(0.0001)).radius(2.0).fill(t.accent))
                        .child(el().grow((1.0 - pct).max(0.0))),
                )
        }
        SidebarRow::Action {
            id,
            label,
            icon,
            webhook,
        } => {
            let action_id = id.clone();
            let webhook = webhook.clone();
            let mut btn = row()
                .key(format!("sidebar-action-{id}"))
                .w_full()
                .items_center()
                .gap(8.0)
                .px(10.0)
                .py(8.0)
                .radius(8.0)
                .fill(t.surface_elevated)
                .border(1.0, t.border_strong)
                .hover(t.surface_hover)
                .on_press(move |s: &mut SurfaceViewState| {
                    s.trigger_action(&action_id, webhook.as_deref());
                });
            if let Some(ic) = icon {
                btn = btn.child(render_icon(ic, 14.0, t.accent));
            }
            btn.child(text(label.clone()).font(type_::LABEL).color(t.text))
        }
    }
}
