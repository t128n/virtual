#![forbid(unsafe_code)]

use rune::tok::{motion, type_};
use rune::{El, col, el, row, text};

use crate::model::{Edge, ProgressBarSpec};
use crate::theme::{VirtualTheme, parse_hex_color};

pub fn view(spec: &ProgressBarSpec, t: &VirtualTheme) -> El {
    let fill_color = spec
        .color
        .as_deref()
        .and_then(parse_hex_color)
        .unwrap_or(t.accent);

    let pct = if spec.indeterminate {
        0.35
    } else {
        spec.value.unwrap_or(0.0).clamp(0.0, 1.0)
    };

    let vertical = matches!(spec.edge, Edge::Left | Edge::Right);

    let fill = if vertical {
        el().key("progress-fill")
            .w_full()
            .grow(pct.max(0.0001))
            .fill(fill_color)
            .motion(motion::SNAPPY)
    } else {
        el().key("progress-fill")
            .h_full()
            .grow(pct.max(0.0001))
            .fill(fill_color)
            .motion(motion::SNAPPY)
    };

    let spacer = el().grow((1.0 - pct).max(0.0));

    let track = if vertical {
        col()
            .key("progress-track")
            .w(4.0)
            .h_full()
            .fill(t.track)
            .child(fill)
            .child(spacer)
    } else {
        row()
            .key("progress-track")
            .w_full()
            .h(4.0)
            .fill(t.track)
            .child(fill)
            .child(spacer)
    };

    match (&spec.label, vertical) {
        (Some(label), false) => col()
            .key("progress-surface")
            .w_full()
            .h_full()
            .fill(t.surface)
            .border(1.0, t.border)
            .child(track)
            .child(
                row()
                    .w_full()
                    .px(10.0)
                    .py(4.0)
                    .items_center()
                    .justify_between()
                    .child(text(label.clone()).font(type_::LABEL).color(t.text_secondary))
                    .child(
                        text(if spec.indeterminate {
                            "•••".to_string()
                        } else {
                            format!("{:.0}%", pct * 100.0)
                        })
                        .font(type_::LABEL.mono())
                        .color(t.text),
                    ),
            ),
        (Some(label), true) => row()
            .key("progress-surface")
            .w_full()
            .h_full()
            .fill(t.surface)
            .border(1.0, t.border)
            .child(track)
            .child(
                col()
                    .h_full()
                    .px(4.0)
                    .py(8.0)
                    .justify_between()
                    .child(text(label.chars().take(3).collect::<String>()).font(type_::LABEL).color(t.text_secondary)),
            ),
        (None, _) => el().key("progress-surface").w_full().h_full().child(track),
    }
}
