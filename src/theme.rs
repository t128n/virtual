#![forbid(unsafe_code)]

use rune::Color;

use crate::model::ThemeOverride;

#[derive(Clone, Copy, Debug)]
pub struct VirtualTheme {
    pub surface: Color,
    pub surface_elevated: Color,
    pub surface_hover: Color,
    pub border: Color,
    pub border_strong: Color,
    pub text: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub accent: Color,
    pub accent_soft: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
    pub track: Color,
}

impl VirtualTheme {
    pub fn dark(override_cfg: Option<&ThemeOverride>) -> Self {
        let opacity = override_cfg
            .and_then(|o| o.opacity)
            .unwrap_or(0.92)
            .clamp(0.2, 1.0);
        let accent = override_cfg
            .and_then(|o| o.accent.as_deref())
            .and_then(parse_hex_color)
            .unwrap_or(Color {
                r: 0.369,
                g: 0.420,
                b: 0.949,
                a: 1.0,
            }); // Linear indigo #5E6AD2

        Self {
            surface: Color {
                r: 0.055,
                g: 0.059,
                b: 0.071,
                a: opacity,
            },
            surface_elevated: Color {
                r: 0.086,
                g: 0.092,
                b: 0.110,
                a: (opacity + 0.04).min(1.0),
            },
            surface_hover: Color {
                r: 1.0,
                g: 1.0,
                b: 1.0,
                a: 0.07,
            },
            border: Color {
                r: 1.0,
                g: 1.0,
                b: 1.0,
                a: 0.09,
            },
            border_strong: Color {
                r: 1.0,
                g: 1.0,
                b: 1.0,
                a: 0.16,
            },
            text: Color {
                r: 0.945,
                g: 0.953,
                b: 0.969,
                a: 1.0,
            },
            text_secondary: Color {
                r: 0.620,
                g: 0.647,
                b: 0.706,
                a: 1.0,
            },
            text_muted: Color {
                r: 0.431,
                g: 0.459,
                b: 0.518,
                a: 1.0,
            },
            accent,
            accent_soft: accent.alpha(0.18),
            success: Color {
                r: 0.259,
                g: 0.761,
                b: 0.529,
                a: 1.0,
            },
            warning: Color {
                r: 0.918,
                g: 0.702,
                b: 0.247,
                a: 1.0,
            },
            danger: Color {
                r: 0.898,
                g: 0.345,
                b: 0.345,
                a: 1.0,
            },
            track: Color {
                r: 1.0,
                g: 1.0,
                b: 1.0,
                a: 0.08,
            },
        }
    }
}

pub fn parse_hex_color(raw: &str) -> Option<Color> {
    let hex = raw.trim().strip_prefix('#').unwrap_or(raw.trim());
    match hex {
        "indigo" | "accent" => Some(Color { r: 0.369, g: 0.420, b: 0.949, a: 1.0 }),
        "green" | "success" => Some(Color { r: 0.259, g: 0.761, b: 0.529, a: 1.0 }),
        "amber" | "warning" => Some(Color { r: 0.918, g: 0.702, b: 0.247, a: 1.0 }),
        "red" | "danger" => Some(Color { r: 0.898, g: 0.345, b: 0.345, a: 1.0 }),
        _ if hex.len() == 6 => {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()? as f32 / 255.0;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()? as f32 / 255.0;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()? as f32 / 255.0;
            Some(Color { r, g, b, a: 1.0 })
        }
        _ => None,
    }
}
