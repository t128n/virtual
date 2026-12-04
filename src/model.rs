#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Anchor {
    TopCenter,
    TopLeft,
    TopRight,
    BottomCenter,
    BottomLeft,
    BottomRight,
    LeftEdge,
    RightEdge,
    Center,
    Cursor,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Edge {
    Top,
    Bottom,
    Left,
    Right,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MonitorTarget {
    Named(String),
    Index(usize),
}

impl Default for MonitorTarget {
    fn default() -> Self {
        Self::Named("primary".to_string())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Placement {
    pub anchor: Option<Anchor>,
    #[serde(default)]
    pub monitor: MonitorTarget,
    #[serde(default)]
    pub offset: [f32; 2],
    pub width: Option<f32>,
    pub height: Option<f32>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ThemeOverride {
    pub accent: Option<String>,
    pub opacity: Option<f32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ActionTarget {
    pub id: String,
    #[serde(default)]
    pub webhook: Option<String>,
    #[serde(default)]
    pub payload: Option<serde_json::Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NotchSpec {
    pub title: String,
    #[serde(default)]
    pub subtitle: Option<String>,
    #[serde(default)]
    pub badge: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub expanded: bool,
    #[serde(default)]
    pub actions: Vec<NotchAction>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NotchAction {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub webhook: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TopBarMode {
    Ticker,
    Slots,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TickerItem {
    pub text: String,
    #[serde(default)]
    pub tag: Option<String>,
    #[serde(default)]
    pub accent: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TopBarSpec {
    pub mode: TopBarMode,
    #[serde(default)]
    pub items: Vec<TickerItem>,
    #[serde(default)]
    pub left: Option<String>,
    #[serde(default)]
    pub center: Option<String>,
    #[serde(default)]
    pub right: Option<String>,
    #[serde(default)]
    pub active_index: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SidebarSpec {
    pub title: String,
    #[serde(default = "default_sidebar_side")]
    pub side: Edge,
    #[serde(default)]
    pub collapsed: bool,
    #[serde(default)]
    pub sections: Vec<SidebarSection>,
}

fn default_sidebar_side() -> Edge {
    Edge::Left
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SidebarSection {
    #[serde(default)]
    pub heading: Option<String>,
    #[serde(default)]
    pub rows: Vec<SidebarRow>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum SidebarRow {
    KeyValue {
        label: String,
        value: String,
        #[serde(default)]
        badge: Option<String>,
    },
    Progress {
        label: String,
        value: f32,
    },
    Action {
        id: String,
        label: String,
        #[serde(default)]
        icon: Option<String>,
        #[serde(default)]
        webhook: Option<String>,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProgressBarSpec {
    #[serde(default)]
    pub value: Option<f32>,
    #[serde(default)]
    pub indeterminate: bool,
    #[serde(default = "default_progress_edge")]
    pub edge: Edge,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default = "default_true")]
    pub full_span: bool,
}

fn default_progress_edge() -> Edge {
    Edge::Top
}

fn default_true() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DockSpec {
    #[serde(default)]
    pub vertical: bool,
    #[serde(default)]
    pub items: Vec<DockItem>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DockItem {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub badge: Option<u32>,
    #[serde(default)]
    pub active: bool,
    #[serde(default)]
    pub webhook: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FlyoutMenuSpec {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub items: Vec<FlyoutItem>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum FlyoutItem {
    Item {
        id: String,
        label: String,
        #[serde(default)]
        icon: Option<String>,
        #[serde(default)]
        shortcut: Option<String>,
        #[serde(default)]
        disabled: bool,
        #[serde(default)]
        webhook: Option<String>,
    },
    Separator,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum ComponentSpec {
    Notch(NotchSpec),
    TopBar(TopBarSpec),
    Sidebar(SidebarSpec),
    ProgressBar(ProgressBarSpec),
    Dock(DockSpec),
    FlyoutMenu(FlyoutMenuSpec),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SurfaceSpec {
    #[serde(flatten)]
    pub component: ComponentSpec,
    #[serde(default)]
    pub placement: Placement,
    #[serde(default = "default_true")]
    pub visible: bool,
    #[serde(default)]
    pub ttl_ms: Option<u64>,
    #[serde(default)]
    pub theme: Option<ThemeOverride>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SurfacePatch {
    #[serde(default)]
    pub visible: Option<bool>,
    #[serde(default)]
    pub ttl_ms: Option<Option<u64>>,
    #[serde(default)]
    pub placement: Option<Placement>,
    #[serde(default)]
    pub component: Option<ComponentSpec>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SurfaceSummary {
    pub id: String,
    pub spec: SurfaceSpec,
    pub revision: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "kebab-case")]
pub enum VirtualEvent {
    SurfaceUpserted { id: String, revision: u64 },
    SurfaceRemoved { id: String },
    ActionTriggered { surface_id: String, action_id: String },
    SurfaceDismissed { id: String, reason: String },
}
