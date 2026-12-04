#![forbid(unsafe_code)]

use rune::tok::{motion, type_};
use rune::{Cx, El, col, el, row, text};

use crate::icons::render_icon;
use crate::model::{ComponentSpec, NotchSpec};
use crate::theme::VirtualTheme;

use super::SurfaceViewState;

pub fn view(spec: &NotchSpec, t: &VirtualTheme, _cx: &mut Cx<SurfaceViewState>) -> El {
    let mut header = row()
        .key("notch-pill")
        .w_full()
        .items_center()
        .gap(10.0)
        .px(14.0)
        .py(8.0)
        .radius(18.0)
        .hover(t.surface_hover)
        .on_press(|s: &mut SurfaceViewState| {
            if let ComponentSpec::Notch(ref mut n) = s.spec.component {
                n.expanded = !n.expanded;
            }
            s.sync_to_store();
        });

    if let Some(icon_name) = &spec.icon {
        header = header.child(render_icon(icon_name, 14.0, t.accent));
    }

    header = header.child(
        text(spec.title.clone())
            .font(type_::LABEL)
            .color(t.text)
            .grow(1.0),
    );

    if let Some(badge) = &spec.badge {
        header = header.child(
            el().px(8.0)
                .py(2.0)
                .radius(10.0)
                .fill(t.accent_soft)
                .border(1.0, t.accent.alpha(0.35))
                .child(text(badge.clone()).font(type_::LABEL.mono()).color(t.accent)),
        );
    }

    let mut card = col()
        .key("notch-surface")
        .w_full()
        .radius(20.0)
        .fill(t.surface)
        .border(1.0, t.border)
        .motion(motion::SNAPPY)
        .child(header);

    if spec.expanded {
        let mut drawer = col().w_full().px(14.0).pb(12.0).gap(10.0);

        if let Some(sub) = &spec.subtitle {
            drawer = drawer.child(text(sub.clone()).font(type_::BODY).color(t.text_secondary));
        }

        if !spec.actions.is_empty() {
            let mut actions_row = row().w_full().gap(8.0);
            for action in &spec.actions {
                let action_id = action.id.clone();
                let webhook = action.webhook.clone();
                let mut btn = row()
                    .key(format!("notch-action-{}", action.id))
                    .items_center()
                    .gap(6.0)
                    .px(10.0)
                    .py(6.0)
                    .radius(8.0)
                    .fill(t.surface_elevated)
                    .border(1.0, t.border_strong)
                    .hover(t.surface_hover)
                    .on_press(move |s: &mut SurfaceViewState| {
                        s.trigger_action(&action_id, webhook.as_deref());
                    });
                if let Some(ic) = &action.icon {
                    btn = btn.child(render_icon(ic, 12.0, t.text));
                }
                btn = btn.child(text(action.label.clone()).font(type_::LABEL).color(t.text));
                actions_row = actions_row.child(btn);
            }
            drawer = drawer.child(actions_row);
        }

        card = card.child(drawer);
    }

    col().w_full().h_full().items_center().child(card)
}
