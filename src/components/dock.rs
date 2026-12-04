#![forbid(unsafe_code)]

use rune::tok::{motion, type_};
use rune::{Cx, El, col, el, row, text};

use crate::icons::render_icon;
use crate::model::{DockItem, DockSpec};
use crate::theme::VirtualTheme;

use super::SurfaceViewState;

pub fn view(spec: &DockSpec, t: &VirtualTheme, _cx: &mut Cx<SurfaceViewState>) -> El {
    view_static(spec, t)
}

pub fn view_static(spec: &DockSpec, t: &VirtualTheme) -> El {
    let mut container = if spec.vertical {
        col().key("dock-surface")
    } else {
        row().key("dock-surface")
    };

    container = container
        .w_full()
        .h_full()
        .center()
        .gap(8.0)
        .px(10.0)
        .py(8.0)
        .radius(16.0)
        .fill(t.surface)
        .border(1.0, t.border)
        .motion(motion::SNAPPY);

    for item in &spec.items {
        container = container.child(render_item(item, t));
    }

    container
}

fn render_item(item: &DockItem, t: &VirtualTheme) -> El {
    let action_id = item.id.clone();
    let webhook = item.webhook.clone();
    let glyph = item.icon.as_deref().unwrap_or(&item.label);

    let mut tile = col()
        .key(format!("dock-item-{}", item.id))
        .size(38.0, 38.0)
        .center()
        .gap(3.0)
        .radius(10.0)
        .fill(if item.active {
            t.accent_soft
        } else {
            t.surface_elevated
        })
        .border(1.0, if item.active { t.accent.alpha(0.45) } else { t.border })
        .hover(t.surface_hover)
        .on_press(move |s: &mut SurfaceViewState| {
            s.trigger_action(&action_id, webhook.as_deref());
        })
        .child(render_icon(glyph, 16.0, if item.active { t.accent } else { t.text }));

    if item.active {
        tile = tile.child(el().size(4.0, 4.0).radius(2.0).fill(t.accent));
    }

    if let Some(badge) = item.badge.filter(|b| *b > 0) {
        tile = tile.child(
            el().absolute(22.0, -2.0)
                .px(4.0)
                .py(1.0)
                .radius(6.0)
                .fill(t.danger)
                .child(text(badge.to_string()).font(type_::LABEL).color(t.text)),
        );
    }

    tile
}
