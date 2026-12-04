#![forbid(unsafe_code)]

use crate::model::{Anchor, ComponentSpec, Edge, SurfaceSpec};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DisplayRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub scale: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolvedGeometry {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub click_through: bool,
    pub always_on_top: bool,
}

impl ResolvedGeometry {
    pub fn physical_position(&self, scale: f32) -> (i32, i32) {
        ((self.x * scale).round() as i32, (self.y * scale).round() as i32)
    }

    pub fn physical_size(&self, scale: f32) -> (u32, u32) {
        (
            (self.width * scale).round().max(1.0) as u32,
            (self.height * scale).round().max(1.0) as u32,
        )
    }
}

pub fn resolve_geometry(
    spec: &SurfaceSpec,
    display: DisplayRect,
    cursor: [f32; 2],
) -> ResolvedGeometry {
    let (default_w, default_h, default_anchor, default_margin, click_through) =
        component_defaults(&spec.component, display);

    let width = spec.placement.width.unwrap_or(default_w).max(1.0);
    let height = spec.placement.height.unwrap_or(default_h).max(1.0);
    let anchor = spec.placement.anchor.as_ref().unwrap_or(&default_anchor);

    let (raw_x, raw_y) = match anchor {
        Anchor::TopCenter => (
            display.x + (display.width - width) / 2.0,
            display.y + default_margin,
        ),
        Anchor::TopLeft => (display.x + default_margin, display.y + default_margin),
        Anchor::TopRight => (
            display.x + display.width - width - default_margin,
            display.y + default_margin,
        ),
        Anchor::BottomCenter => (
            display.x + (display.width - width) / 2.0,
            display.y + display.height - height - default_margin,
        ),
        Anchor::BottomLeft => (
            display.x + default_margin,
            display.y + display.height - height - default_margin,
        ),
        Anchor::BottomRight => (
            display.x + display.width - width - default_margin,
            display.y + display.height - height - default_margin,
        ),
        Anchor::LeftEdge => (
            display.x + default_margin,
            display.y + (display.height - height) / 2.0,
        ),
        Anchor::RightEdge => (
            display.x + display.width - width - default_margin,
            display.y + (display.height - height) / 2.0,
        ),
        Anchor::Center => (
            display.x + (display.width - width) / 2.0,
            display.y + (display.height - height) / 2.0,
        ),
        Anchor::Cursor => (cursor[0] + 6.0, cursor[1] + 6.0),
    };

    let mut x = raw_x + spec.placement.offset[0];
    let mut y = raw_y + spec.placement.offset[1];

    let max_x = (display.x + display.width - width).max(display.x);
    let max_y = (display.y + display.height - height).max(display.y);
    x = x.clamp(display.x, max_x);
    y = y.clamp(display.y, max_y);

    ResolvedGeometry {
        x,
        y,
        width,
        height,
        click_through,
        always_on_top: true,
    }
}

fn component_defaults(
    component: &ComponentSpec,
    display: DisplayRect,
) -> (f32, f32, Anchor, f32, bool) {
    match component {
        ComponentSpec::Notch(n) => {
            if n.expanded {
                (380.0, 148.0, Anchor::TopCenter, 8.0, false)
            } else {
                (260.0, 38.0, Anchor::TopCenter, 8.0, false)
            }
        }
        ComponentSpec::TopBar(_) => (
            (display.width - 32.0).clamp(320.0, 960.0),
            36.0,
            Anchor::TopCenter,
            10.0,
            true,
        ),
        ComponentSpec::Sidebar(s) => {
            let anchor = match s.side {
                Edge::Right => Anchor::RightEdge,
                _ => Anchor::LeftEdge,
            };
            let w = if s.collapsed { 44.0 } else { 280.0 };
            let h = (display.height - 32.0).max(160.0);
            (w, h, anchor, 12.0, false)
        }
        ComponentSpec::ProgressBar(p) => {
            let thickness = if p.label.is_some() { 26.0 } else { 4.0 };
            let cap = 480.0_f32;
            match p.edge {
                Edge::Top => {
                    let w = if p.full_span { display.width } else { cap.min(display.width) };
                    (w, thickness, Anchor::TopCenter, 0.0, true)
                }
                Edge::Bottom => {
                    let w = if p.full_span { display.width } else { cap.min(display.width) };
                    (w, thickness, Anchor::BottomCenter, 0.0, true)
                }
                Edge::Left => {
                    let h = if p.full_span { display.height } else { cap.min(display.height) };
                    (thickness, h, Anchor::LeftEdge, 0.0, true)
                }
                Edge::Right => {
                    let h = if p.full_span { display.height } else { cap.min(display.height) };
                    (thickness, h, Anchor::RightEdge, 0.0, true)
                }
            }
        }
        ComponentSpec::Dock(d) => {
            let count = d.items.len().max(1) as f32;
            let main_len = (count * 46.0 + 20.0).min(display.width - 32.0);
            if d.vertical {
                (56.0, main_len.min(display.height - 32.0), Anchor::LeftEdge, 14.0, false)
            } else {
                (main_len, 56.0, Anchor::BottomCenter, 14.0, false)
            }
        }
        ComponentSpec::FlyoutMenu(m) => {
            let title_h = if m.title.is_some() { 28.0 } else { 0.0 };
            let rows_h: f32 = m
                .items
                .iter()
                .map(|it| match it {
                    crate::model::FlyoutItem::Item { .. } => 32.0,
                    crate::model::FlyoutItem::Separator => 9.0,
                })
                .sum();
            let h = (rows_h + title_h + 16.0).clamp(48.0, (display.height - 32.0).max(48.0));
            (240.0, h, Anchor::Cursor, 12.0, false)
        }
    }
}
