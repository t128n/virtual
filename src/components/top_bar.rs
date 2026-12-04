#![forbid(unsafe_code)]

use rune::tok::type_;
use rune::{El, el, row, text};

use crate::model::{TopBarMode, TopBarSpec};
use crate::theme::{VirtualTheme, parse_hex_color};

pub fn view(spec: &TopBarSpec, t: &VirtualTheme) -> El {
    let mut bar = row()
        .key("topbar-surface")
        .w_full()
        .h_full()
        .items_center()
        .px(14.0)
        .gap(12.0)
        .radius(12.0)
        .fill(t.surface)
        .border(1.0, t.border);

    match spec.mode {
        TopBarMode::Slots => {
            let left = text(spec.left.clone().unwrap_or_default())
                .key("topbar-left")
                .font(type_::LABEL)
                .color(t.text_secondary);
            let center = text(spec.center.clone().unwrap_or_default())
                .key("topbar-center")
                .font(type_::LABEL)
                .color(t.text);
            let right = text(spec.right.clone().unwrap_or_default())
                .key("topbar-right")
                .font(type_::LABEL)
                .color(t.accent);

            bar = bar
                .justify_between()
                .child(left)
                .child(center)
                .child(right);
        }
        TopBarMode::Ticker => {
            if spec.items.is_empty() {
                bar = bar.child(
                    text("No ticker items")
                        .font(type_::LABEL)
                        .color(t.text_muted),
                );
            } else {
                let mut feed = row().key("topbar-ticker-feed").items_center().gap(14.0);
                for (idx, item) in spec.items.iter().enumerate() {
                    let accent = item
                        .accent
                        .as_deref()
                        .and_then(parse_hex_color)
                        .unwrap_or(t.accent);
                    let mut pill = row()
                        .key(if idx == 0 {
                            "topbar-ticker-item".to_string()
                        } else {
                            format!("topbar-ticker-item-{idx}")
                        })
                        .items_center()
                        .gap(8.0);
                    if let Some(tag) = &item.tag {
                        pill = pill.child(
                            el().px(6.0)
                                .py(2.0)
                                .radius(6.0)
                                .fill(accent.alpha(0.16))
                                .border(1.0, accent.alpha(0.35))
                                .child(text(tag.clone()).font(type_::LABEL).color(accent)),
                        );
                    }
                    pill = pill.child(
                        text(item.text.clone())
                            .font(type_::LABEL)
                            .color(if idx == spec.active_index {
                                t.text
                            } else {
                                t.text_secondary
                            }),
                    );
                    feed = feed.child(pill);
                }
                bar = bar.child(feed);
            }
        }
    }

    bar
}
