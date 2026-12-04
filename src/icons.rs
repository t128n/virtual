#![forbid(unsafe_code)]

use rune::tok::type_;
use rune::{Color, El, Icon, el, icon, text};

macro_rules! lucide_icon {
    ($name:expr, $body:expr) => {
        Icon {
            name: $name,
            view: 24.0,
            body: $body,
        }
    };
}

static CALENDAR: Icon = lucide_icon!(
    "calendar",
    r#"<rect x="3" y="4" width="18" height="18" rx="2" fill="none" stroke="currentColor" stroke-width="2"/><line x1="16" y1="2" x2="16" y2="6" stroke="currentColor" stroke-width="2" stroke-linecap="round"/><line x1="8" y1="2" x2="8" y2="6" stroke="currentColor" stroke-width="2" stroke-linecap="round"/><line x1="3" y1="10" x2="21" y2="10" stroke="currentColor" stroke-width="2"/>"#
);

static TERMINAL: Icon = lucide_icon!(
    "terminal",
    r#"<polyline points="4 17 10 11 4 5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><line x1="12" y1="19" x2="20" y2="19" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#
);

static BELL: Icon = lucide_icon!(
    "bell",
    r#"<path d="M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M13.73 21a2 2 0 0 1-3.46 0" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#
);

static GIT_BRANCH: Icon = lucide_icon!(
    "git-branch",
    r#"<line x1="6" y1="3" x2="6" y2="15" stroke="currentColor" stroke-width="2" stroke-linecap="round"/><circle cx="18" cy="6" r="3" fill="none" stroke="currentColor" stroke-width="2"/><circle cx="6" cy="18" r="3" fill="none" stroke="currentColor" stroke-width="2"/><path d="M18 9a9 9 0 0 1-9 9" fill="none" stroke="currentColor" stroke-width="2"/>"#
);

static CHECK: Icon = lucide_icon!(
    "check",
    r#"<polyline points="20 6 9 17 4 12" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>"#
);

static SPARKLES: Icon = lucide_icon!(
    "sparkles",
    r#"<path d="M12 3l1.8 4.2L18 9l-4.2 1.8L12 15l-1.8-4.2L6 9l4.2-1.8L12 3z" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/>"#
);

static PLAY: Icon = lucide_icon!(
    "play",
    r#"<polygon points="6 4 20 12 6 20 6 4" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/>"#
);

static PAUSE: Icon = lucide_icon!(
    "pause",
    r#"<rect x="6" y="4" width="4" height="16" fill="none" stroke="currentColor" stroke-width="2"/><rect x="14" y="4" width="4" height="16" fill="none" stroke="currentColor" stroke-width="2"/>"#
);

static SEARCH: Icon = lucide_icon!(
    "search",
    r#"<circle cx="11" cy="11" r="7" fill="none" stroke="currentColor" stroke-width="2"/><line x1="21" y1="21" x2="16.65" y2="16.65" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#
);

static FOLDER: Icon = lucide_icon!(
    "folder",
    r#"<path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/>"#
);

static ZAP: Icon = lucide_icon!(
    "zap",
    r#"<polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/>"#
);

static CLOCK: Icon = lucide_icon!(
    "clock",
    r#"<circle cx="12" cy="12" r="9" fill="none" stroke="currentColor" stroke-width="2"/><polyline points="12 7 12 12 15 14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#
);

static LAYERS: Icon = lucide_icon!(
    "layers",
    r#"<polygon points="12 2 2 7 12 12 22 7 12 2" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/><polyline points="2 12 12 17 22 12" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/><polyline points="2 17 12 22 22 17" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/>"#
);

static CHEVRON_RIGHT: Icon = lucide_icon!(
    "chevron-right",
    r#"<polyline points="9 18 15 12 9 6" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#
);

static CHEVRON_LEFT: Icon = lucide_icon!(
    "chevron-left",
    r#"<polyline points="15 18 9 12 15 6" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#
);

pub fn lookup(name: &str) -> Option<&'static Icon> {
    match name {
        "calendar" => Some(&CALENDAR),
        "terminal" => Some(&TERMINAL),
        "bell" => Some(&BELL),
        "git-branch" => Some(&GIT_BRANCH),
        "check" => Some(&CHECK),
        "sparkles" => Some(&SPARKLES),
        "play" => Some(&PLAY),
        "pause" => Some(&PAUSE),
        "search" => Some(&SEARCH),
        "folder" => Some(&FOLDER),
        "zap" => Some(&ZAP),
        "clock" => Some(&CLOCK),
        "layers" => Some(&LAYERS),
        "chevron-right" => Some(&CHEVRON_RIGHT),
        "chevron-left" => Some(&CHEVRON_LEFT),
        _ => None,
    }
}

/// Renders a curated built-in vector icon by name, or falls back to displaying
/// an emoji / short monogram glyph when the string isn't a built-in icon name.
pub fn render_icon(name_or_glyph: &str, size: f32, color: Color) -> El {
    if let Some(ic) = lookup(name_or_glyph) {
        return icon(ic, size).color(color);
    }
    let glyph: String = name_or_glyph.chars().take(2).collect();
    el().size(size, size)
        .center()
        .child(text(glyph).font(type_::LABEL).color(color))
}
