#![forbid(unsafe_code)]

use rune::tok::{motion, type_};
use rune::{Cx, El, col, el, row, text};

use crate::icons::render_icon;
use crate::model::{FlyoutItem, FlyoutMenuSpec};
use crate::theme::VirtualTheme;

use super::SurfaceViewState;

pub fn view(spec: &FlyoutMenuSpec, t: &VirtualTheme, _cx: &mut Cx<SurfaceViewState>) -> El {
    view_static(spec, t)
}

pub fn view_static(spec: &FlyoutMenuSpec, t: &VirtualTheme) -> El {
    let mut menu = col()
        .key("flyout-surface")
        .w_full()
        .h_full()
        .padding(8.0)
        .gap(3.0)
        .radius(12.0)
        .fill(t.surface)
        .border(1.0, t.border_strong)
        .motion(motion::SNAPPY);

    if let Some(title) = &spec.title {
        menu = menu.child(
            el().w_full()
                .px(8.0)
                .py(4.0)
                .child(text(title.clone()).font(type_::LABEL).color(t.text_muted)),
        );
    }

    for item in &spec.items {
        match item {
            FlyoutItem::Separator => {
                menu = menu.child(el().w_full().h(1.0).my(3.0).fill(t.border));
            }
            FlyoutItem::Item {
                id,
                label,
                icon,
                shortcut,
                disabled,
                webhook,
            } => {
                let mut row_el = row()
                    .key(format!("flyout-item-{id}"))
                    .w_full()
                    .items_center()
                    .gap(8.0)
                    .px(8.0)
                    .py(6.0)
                    .radius(7.0);

                let text_color = if *disabled { t.text_muted } else { t.text };

                if let Some(ic) = icon {
                    row_el = row_el.child(render_icon(ic, 14.0, text_color));
                }

                row_el = row_el.child(
                    text(label.clone())
                        .font(type_::LABEL)
                        .color(text_color)
                        .grow(1.0),
                );

                if let Some(sc) = shortcut {
                    row_el = row_el.child(
                        text(sc.clone())
                            .font(type_::LABEL.mono())
                            .color(t.text_muted),
                    );
                }

                if !*disabled {
                    let action_id = id.clone();
                    let webhook = webhook.clone();
                    row_el = row_el.hover(t.surface_hover).on_press(move |s: &mut SurfaceViewState| {
                        s.trigger_action(&action_id, webhook.as_deref());
                        s.dismissed = true;
                        if let Some(store) = &s.store {
                            store.emit_dismissed(&s.id, "selected");
                            store.remove(&s.id);
                        }
                    });
                }

                menu = menu.child(row_el);
            }
        }
    }

    menu
}
