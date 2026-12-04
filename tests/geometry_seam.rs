#![forbid(unsafe_code)]

use virtual_core::geometry::{DisplayRect, resolve_geometry};
use virtual_core::model::*;

fn display_1440p() -> DisplayRect {
    DisplayRect {
        x: 0.0,
        y: 0.0,
        width: 1440.0,
        height: 900.0,
        scale: 2.0,
    }
}

#[test]
fn notch_anchors_top_center_and_expands_downward() {
    let spec = SurfaceSpec {
        component: ComponentSpec::Notch(NotchSpec {
            title: "Standup".into(),
            subtitle: None,
            badge: Some("5m".into()),
            icon: None,
            expanded: false,
            actions: vec![],
        }),
        placement: Placement::default(),
        visible: true,
        ttl_ms: None,
        theme: None,
    };

    let collapsed = resolve_geometry(&spec, display_1440p(), [0.0, 0.0]);
    assert!((collapsed.x + collapsed.width / 2.0 - 720.0).abs() < 0.01);
    assert_eq!(collapsed.y, 8.0);
    assert!(!collapsed.click_through);
    assert!(collapsed.always_on_top);

    let mut expanded_spec = spec;
    if let ComponentSpec::Notch(ref mut n) = expanded_spec.component {
        n.expanded = true;
    }
    let expanded = resolve_geometry(&expanded_spec, display_1440p(), [0.0, 0.0]);
    assert!(expanded.width > collapsed.width);
    assert!(expanded.height > collapsed.height);
    assert!((expanded.x + expanded.width / 2.0 - 720.0).abs() < 0.01);
}

#[test]
fn progress_bar_spans_full_left_edge_and_is_click_through() {
    let spec = SurfaceSpec {
        component: ComponentSpec::ProgressBar(ProgressBarSpec {
            value: Some(0.5),
            indeterminate: false,
            edge: Edge::Left,
            label: None,
            color: None,
            full_span: true,
        }),
        placement: Placement::default(),
        visible: true,
        ttl_ms: None,
        theme: None,
    };

    let g = resolve_geometry(&spec, display_1440p(), [0.0, 0.0]);
    assert_eq!(g.x, 0.0);
    assert_eq!(g.y, 0.0);
    assert_eq!(g.height, 900.0);
    assert!(g.width <= 8.0);
    assert!(g.click_through);
}

#[test]
fn flyout_menu_at_cursor_clamps_inside_display_bounds() {
    let spec = SurfaceSpec {
        component: ComponentSpec::FlyoutMenu(FlyoutMenuSpec {
            title: Some("Actions".into()),
            items: vec![
                FlyoutItem::Item {
                    id: "a".into(),
                    label: "A".into(),
                    icon: None,
                    shortcut: None,
                    disabled: false,
                    webhook: None,
                },
                FlyoutItem::Item {
                    id: "b".into(),
                    label: "B".into(),
                    icon: None,
                    shortcut: None,
                    disabled: false,
                    webhook: None,
                },
            ],
        }),
        placement: Placement::default(),
        visible: true,
        ttl_ms: None,
        theme: None,
    };

    let g = resolve_geometry(&spec, display_1440p(), [1430.0, 890.0]);
    assert!(g.x + g.width <= 1440.0);
    assert!(g.y + g.height <= 900.0);
    assert!(g.x >= 0.0 && g.y >= 0.0);
    assert!(!g.click_through);
}
