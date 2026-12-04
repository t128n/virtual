# Glossary

- **Surface**: A named, independent, always-on-top overlay window managed by `virtual`.
- **Component**: One of the six pre-built UI schemas (`notch`, `top-bar`, `sidebar`, `progress-bar`, `dock`, `flyout-menu`) rendered inside a surface.
- **Anchor**: A semantic screen edge or point (`top-center`, `left-edge`, `cursor`, etc.) used to position a surface without hardcoding pixel coordinates.
- **Monitor Target**: Which display (`primary`, `cursor`, or a zero-based index) a surface is placed on.
- **Revision**: A monotonically increasing integer assigned to a surface on every `PUT` or `PATCH`.
- **TTL**: Time-to-live in milliseconds (`ttl_ms`), after which a surface automatically removes itself and emits a dismissal event.
- **Event**: A JSON notification (`VirtualEvent`) emitted over Server-Sent Events (`GET /v1/events`) when surfaces change or interactive items are clicked.
- **Webhook**: An optional HTTP `POST` URL attached to an interactive item, called when that item is clicked.
