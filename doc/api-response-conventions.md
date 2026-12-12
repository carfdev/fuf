# API response conventions

**Confirmed convention for future HTTP endpoints.** The application returns typed results and errors; presentation maps them to a consistent JSON shape. This convention does not introduce an HTTP API or select a framework.

| Result | JSON example |
| --- | --- |
| Success | `{ "data": { "id": 42 } }` |
| Paginated success with a next page | `{ "data": [{ "id": 42 }], "pagination": { "nextCursor": "example-cursor" } }` |
| Error | `{ "error": { "code": "invalid_page_limit", "message": "The page limit is invalid." } }` |

Use `camelCase` for every JSON field name, including fields inside the response payload. Keep Rust fields in `snake_case` and convert at the presentation boundary. For example, `next_cursor` becomes `nextCursor` and `recorded_at` becomes `recordedAt`.

The envelope is shared; the pagination mechanism is not mandatory across endpoints. The audit query uses a cursor internally. HTTP status mapping, cursor serialization, and individual endpoint contracts remain [open](open-decisions.md#integrations-and-engineering).
