# Reference

Hand-written entries for every CLI command, HTTP endpoint, and public `virtual_core` type.

## CLI commands

### `virtual serve`

```text
virtual serve [--listen <ADDR>] [--token <SECRET>] [--config <FILE>]
```

Starts the Rune overlay daemon and embedded HTTP server (default `127.0.0.1:7777`). Preloads surfaces from `--config` JSON if provided. Also runs when `virtual` is invoked with no subcommand.

Concept: [Surfaces](learn.md#surfaces).

### `virtual list`

```text
virtual list [--url <URL>] [--token <SECRET>]
```

Fetches and prints the JSON array of active surfaces from [`GET /v1/surfaces`](reference.md#get-v1surfaces).

Concept: [Surfaces](learn.md#surfaces).

### `virtual put`

```text
virtual put <ID> <JSON_OR_@FILE> [--url <URL>] [--token <SECRET>]
```

Upserts a surface by `ID` via [`PUT /v1/surfaces/{id}`](reference.md#put-v1surfacesid). Prefix the second argument with `@` to read JSON from a file.

Concept: [Surfaces](learn.md#surfaces).

### `virtual rm`

```text
virtual rm <ID> [--url <URL>] [--token <SECRET>]
```

Removes a surface by `ID` via [`DELETE /v1/surfaces/{id}`](reference.md#delete-v1surfacesid).

Concept: [Lifecycle and Visibility](learn.md#lifecycle-and-visibility).

### `virtual events`

```text
virtual events [--url <URL>] [--token <SECRET>]
```

Streams raw Server-Sent Events from [`GET /v1/events`](reference.md#get-v1events) to stdout.

Concept: [Events and Webhooks](learn.md#events-and-webhooks).

---

## HTTP endpoints

### `GET /v1/health`

```http
GET /v1/health
-> 200 OK { "ok": true }
```

Liveness probe returning `{ "ok": true }`. Requires `Authorization: Bearer <token>` when `--token` is set.

Concept: [Surfaces](learn.md#surfaces).

### `GET /v1/surfaces`

```http
GET /v1/surfaces
-> 200 OK [SurfaceSummary, ...]
```

Prunes expired TTL surfaces and returns all active [`SurfaceSummary`](reference.md#surfacesummary) records sorted by `id`.

Concept: [Surfaces](learn.md#surfaces).

### `PUT /v1/surfaces/{id}`

```http
PUT /v1/surfaces/{id}
Body: SurfaceSpec
-> 200 OK SurfaceSummary
```

Creates or replaces surface `id`, increments its revision, and spawns or updates its Rune window.

Concept: [Surfaces](learn.md#surfaces).

### `PATCH /v1/surfaces/{id}`

```http
PATCH /v1/surfaces/{id}
Body: SurfacePatch
-> 200 OK SurfaceSummary | 404 Not Found
```

Applies partial updates (`visible`, `ttl_ms`, `placement`, `component`) to an existing surface.

Concept: [Lifecycle and Visibility](learn.md#lifecycle-and-visibility).

### `GET /v1/surfaces/{id}`

```http
GET /v1/surfaces/{id}
-> 200 OK SurfaceSummary | 404 Not Found
```

Returns a single active [`SurfaceSummary`](reference.md#surfacesummary) or `404 Not Found` if missing or expired.

Concept: [Surfaces](learn.md#surfaces).

### `DELETE /v1/surfaces/{id}`

```http
DELETE /v1/surfaces/{id}
-> 204 No Content | 404 Not Found
```

Removes surface `id`, closes its Rune window, and emits `VirtualEvent::SurfaceRemoved`.

Concept: [Lifecycle and Visibility](learn.md#lifecycle-and-visibility).

### `GET /v1/events`

```http
GET /v1/events
-> 200 OK text/event-stream (VirtualEvent)
```

Streams [`VirtualEvent`](reference.md#virtualevent) JSON payloads over Server-Sent Events with keep-alive.

Concept: [Events and Webhooks](learn.md#events-and-webhooks).

---

## Rust exports (`virtual_core`)

### `SurfaceStore`

```rust
pub struct SurfaceStore { /* ... */ }
```

Thread-safe in-memory surface registry supporting `upsert`, `patch`, `get`, `list`, `remove`, `sweep_expired`, `emit_action`, `emit_dismissed`, and `subscribe`.

Concept: [Surfaces](learn.md#surfaces).

### `SurfaceSpec`

```rust
pub struct SurfaceSpec {
    pub component: ComponentSpec,
    pub placement: Placement,
    pub visible: bool,
    pub ttl_ms: Option<u64>,
    pub theme: Option<ThemeOverride>,
}
```

Complete declarative specification for a surface. Flattens `component` (`kind` tag) at the top level in JSON.

Concept: [Surfaces](learn.md#surfaces).

### `SurfacePatch`

```rust
pub struct SurfacePatch {
    pub visible: Option<bool>,
    pub ttl_ms: Option<Option<u64>>,
    pub placement: Option<Placement>,
    pub component: Option<ComponentSpec>,
}
```

Partial update payload accepted by [`PATCH /v1/surfaces/{id}`](reference.md#patch-v1surfacesid).

Concept: [Lifecycle and Visibility](learn.md#lifecycle-and-visibility).

### `SurfaceSummary`

```rust
pub struct SurfaceSummary {
    pub id: String,
    pub spec: SurfaceSpec,
    pub revision: u64,
}
```

Stored surface state paired with its `id` and monotonic `revision`.

Concept: [Lifecycle and Visibility](learn.md#lifecycle-and-visibility).

### `ComponentSpec`

```rust
pub enum ComponentSpec {
    Notch(NotchSpec),
    TopBar(TopBarSpec),
    Sidebar(SidebarSpec),
    ProgressBar(ProgressBarSpec),
    Dock(DockSpec),
    FlyoutMenu(FlyoutMenuSpec),
}
```

Tagged union (`"kind"`: `"notch"`, `"top-bar"`, `"sidebar"`, `"progress-bar"`, `"dock"`, `"flyout-menu"`) defining the rendered component.

Concept: [Components](learn.md#components).

### `Placement`

```rust
pub struct Placement {
    pub anchor: Option<Anchor>,
    pub monitor: MonitorTarget,
    pub offset: [f32; 2],
    pub width: Option<f32>,
    pub height: Option<f32>,
}
```

Optional positioning and sizing overrides for a surface.

Concept: [Anchors and Monitors](learn.md#anchors-and-monitors).

### `Anchor`

```rust
pub enum Anchor {
    TopCenter, TopLeft, TopRight,
    BottomCenter, BottomLeft, BottomRight,
    LeftEdge, RightEdge, Center, Cursor,
}
```

Semantic screen anchor (`kebab-case` in JSON).

Concept: [Anchors and Monitors](learn.md#anchors-and-monitors).

### `Edge`

```rust
pub enum Edge { Top, Bottom, Left, Right }
```

Screen edge (`kebab-case` in JSON) used by `progress-bar` and `sidebar`.

Concept: [Components](learn.md#components), [Anchors and Monitors](learn.md#anchors-and-monitors).

### `MonitorTarget`

```rust
pub enum MonitorTarget {
    Named(String),
    Index(usize),
}
```

Target display (`"primary"`, `"cursor"`, or zero-based index).

Concept: [Anchors and Monitors](learn.md#anchors-and-monitors).

### `ThemeOverride`

```rust
pub struct ThemeOverride {
    pub accent: Option<String>,
    pub opacity: Option<f32>,
}
```

Optional per-surface accent color (`#RRGGBB` or named token) and background opacity (`0.2..=1.0`).

Concept: [Design Tokens and Icons](learn.md#design-tokens-and-icons).

### `VirtualEvent`

```rust
pub enum VirtualEvent {
    SurfaceUpserted { id: String, revision: u64 },
    SurfaceRemoved { id: String },
    ActionTriggered { surface_id: String, action_id: String },
    SurfaceDismissed { id: String, reason: String },
}
```

Event payload broadcast on [`GET /v1/events`](reference.md#get-v1events).

Concept: [Events and Webhooks](learn.md#events-and-webhooks).
