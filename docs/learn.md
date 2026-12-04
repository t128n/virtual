# Learn `virtual`

Desktop scripts and background agents lack a lightweight way to surface live status on screen without stealing window focus or fighting OS window managers. `virtual` solves this by running a single always-on-top overlay daemon on macOS, Linux, and Windows, driven over localhost HTTP and a matching CLI.

## Surfaces

Drawing multiple floating HUDs inside one fullscreen transparent window forces manual hit-testing and breaks OS click-through when passive indicators sit alongside interactive controls.

A **Surface** is a named, independent, borderless `always_on_top` window managed by [`SurfaceStore`](reference.md#surfacestore). Each surface has a string identifier and a [`SurfaceSpec`](reference.md#surfacespec) created or replaced via [`PUT /v1/surfaces/{id}`](reference.md#put-v1surfacesid):

```json
{
  "kind": "progress-bar",
  "edge": "left",
  "value": 0.72,
  "full_span": true
}
```

Separating surfaces into independent windows lets passive surfaces stay click-through while interactive surfaces receive pointer events without stealing focus from your active application.

Next, [Components](#components) defines the six typed UI shapes a surface can render.

## Components

Sending raw layout trees or custom DSLs over HTTP couples every script to internal rendering primitives and produces inconsistent visuals.

A **Component** is one of six typed schemas in [`ComponentSpec`](reference.md#componentspec):

- `notch`: top-center Dynamic Island pill with optional expanded drawer and actions.
- `top-bar`: horizontal strip in `ticker` or `slots` mode.
- `sidebar`: collapsible `left` or `right` panel with key-value, progress, and action rows.
- `progress-bar`: edge-pinned determinate or indeterminate bar.
- `dock`: horizontal or vertical launcher tile strip with active dots and badges.
- `flyout-menu`: anchored menu with shortcuts, separators, and auto-dismiss on selection or `Escape`.

```json
{
  "kind": "dock",
  "items": [
    { "id": "term", "label": "Terminal", "icon": "terminal", "active": true }
  ]
}
```

Next, [Anchors and Monitors](#anchors-and-monitors) explains how surfaces position themselves across displays without hardcoded pixel coordinates.

## Anchors and Monitors

Hardcoding pixel coordinates breaks across Retina, 4K, and multi-monitor setups on macOS, Linux, and Windows.

An **Anchor** ([`Anchor`](reference.md#anchor)) and **Monitor Target** ([`MonitorTarget`](reference.md#monitortarget)) inside [`Placement`](reference.md#placement) position a surface relative to a display edge or cursor:

```json
{
  "kind": "top-bar",
  "mode": "ticker",
  "placement": {
    "anchor": "top-left",
    "monitor": "primary",
    "offset": [20.0, 14.0],
    "width": 460.0
  },
  "items": [
    { "tag": "LIVE", "text": "Build #412 running", "accent": "#5E6AD2" }
  ]
}
```

<details>
<summary>Aside: How bounds clamping works</summary>

`resolve_geometry` clamps every surface's computed origin to the target display rectangle so menus and offsets never overflow offscreen.

</details>

Next, [Lifecycle and Visibility](#lifecycle-and-visibility) covers partial updates and automatic expiration.

## Lifecycle and Visibility

Re-sending an entire component payload just to hide a surface or extend its lifetime forces callers to cache state they may not own.

Every surface tracks a **Revision** and optional **TTL** (`ttl_ms`). Use [`PATCH /v1/surfaces/{id}`](reference.md#patch-v1surfacesid) with a [`SurfacePatch`](reference.md#surfacepatch) to toggle `visible`, adjust `placement`, or reset `ttl_ms`, and [`DELETE /v1/surfaces/{id}`](reference.md#delete-v1surfacesid) to close the window immediately:

```json
{
  "kind": "flyout-menu",
  "ttl_ms": 5000,
  "items": [
    { "type": "item", "id": "run", "label": "Run Build", "shortcut": "⌘R" }
  ]
}
```

Next, [Events and Webhooks](#events-and-webhooks) describes how scripts react when users click items or dismiss menus.

## Events and Webhooks

Shelling out directly from an overlay daemon mixes UI rendering with arbitrary command execution and OS-specific quoting bugs.

`virtual` emits structured **Events** ([`VirtualEvent`](reference.md#virtualevent)) over [`GET /v1/events`](reference.md#get-v1events) (Server-Sent Events) and optionally POSTs to a per-item **Webhook** URL:

```json
{
  "kind": "notch",
  "title": "Deploy ready",
  "expanded": true,
  "actions": [
    { "id": "promote", "label": "Promote", "webhook": "http://127.0.0.1:9000/hook" }
  ]
}
```

Next, [Design Tokens and Icons](#design-tokens-and-icons) covers built-in vector icons and theme overrides.

## Design Tokens and Icons

Shipping raw SVG paths in every JSON payload bloats scripts and duplicates icon definitions.

Every surface uses the dark-first Linear / OpenCode-Rune palette by default, with optional [`ThemeOverride`](reference.md#themeoverride) (`accent` hex/name and `opacity`). Icon fields accept any built-in vector icon name (`calendar`, `terminal`, `bell`, `git-branch`, `check`, `sparkles`, `play`, `pause`, `search`, `folder`, `zap`, `clock`, `layers`, `chevron-right`, `chevron-left`) or fall back to an emoji or short text monogram.
