# Fleet API Route Coverage

Last updated: 2026-10-01
Spec source: https://raw.githubusercontent.com/fleetdm/fleet/main/docs/API/rest-api.md
Vendored reference: `docs/fleet-rest-api-main.md`

## Status

- Spec routes (unique documented operations): `266`
- Generated `FleetClient::raw_api()` route wrappers: `266`
- Routes missing a generated wrapper: `0`

## Notes

- The pinned `GET /api/v1/fleet/config` example separates the upstream
  Firehose and filesystem alternatives. Sending both as duplicate `logging`
  members would make the result ambiguous. The contract tests decode the
  complete response with each alternative and reject conflicting keys.

- `FleetClient::raw_api()` (`src/endpoints/raw_api.rs`) has a generated wrapper for every route recognized by the pinned documentation parser.
- `raw_api` preserves response bytes (up to the 64 MiB in-memory safety limit) and headers and supports JSON, raw byte, multipart, and DELETE request bodies.
- This is syntactic route coverage, not a claim that each route's payload semantics have a curated typed model or live compatibility test.
- Ergonomic typed endpoint modules cover commonly used workflows and intentionally do not mirror every documented route.
- See [architecture](architecture.md) for the distinction between curated and generated APIs.
- The 2026-10-01 refresh added 25 routes and removed none. See the
  [coverage checklist](endpoint_coverage_checklist.md) for the route changes.
