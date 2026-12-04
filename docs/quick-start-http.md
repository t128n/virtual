# Quick start: HTTP API

Start the `virtual` daemon and push a live `notch` surface over HTTP.

## 1. Start the daemon

Run [`virtual serve`](reference.md#virtual-serve) to launch the overlay loop and bind the local HTTP server on `127.0.0.1:7777`:

```bash
cargo run -- serve
```

Verify the server is listening with [`GET /v1/health`](reference.md#get-v1health):

```bash
curl -sS http://127.0.0.1:7777/v1/health
```

## 2. Create a surface

Send a [`ComponentSpec::Notch`](reference.md#componentspec) payload to [`PUT /v1/surfaces/{id}`](reference.md#put-v1surfacesid):

```json
{
  "kind": "notch",
  "title": "Design Review · Eng",
  "subtitle": "Google Meet · Starting in 5m",
  "badge": "5m",
  "icon": "calendar",
  "expanded": true,
  "actions": [
    { "id": "join", "label": "Join Call", "icon": "play" }
  ]
}
```

```bash
curl -sS -X PUT http://127.0.0.1:7777/v1/surfaces/meeting \
  -H 'content-type: application/json' \
  -d '{
    "kind": "notch",
    "title": "Design Review · Eng",
    "badge": "5m",
    "icon": "calendar"
  }'
```

## 3. Stream interaction events

Listen to [`GET /v1/events`](reference.md#get-v1events) for click and dismissal notifications:

```bash
curl -N http://127.0.0.1:7777/v1/events
```

## Next

Read [Learn](learn.md) to understand [surfaces](learn.md#surfaces), [components](learn.md#components), and [anchors and monitors](learn.md#anchors-and-monitors).
