# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Breaking changes

- All typed UTC getters now return Jiff's `Timestamp`, re-exported by this
  crate, in place of `chrono::DateTime<Utc>`. Removed chrono and its RustSec
  advisory exception. See the [migration guide](docs/timestamps.md).
- Numeric report names now require `build_for_server().await` to confirm a
  Fleet 4 server. Fleet 5 treats the same path as a deletion by ID.

### Added

- Added `build_for_server()` for version-aware global policy routes, host
  lookup, report deletion and Apple Business tokens.
- Added a private OpenLDAP integration test for the LDAP sync example.
  The scheduled Fleet compatibility matrix now runs the full test suite.

### Fixed

- Decode Fleet 4 and 5 settings, host summaries, Apple Business assignments
  and OS versions. Split the conflicting logging examples in the pinned
  documentation and check both against the complete response.
- Back off after an immediate retry when Fleet keeps sending `Retry-After: 0`.
- Allow the preview updater to create its directories while keeping test
  logs and credentials private. Isolate session tests from password reset
  requirements and avoid changing global MDM authentication settings.

## [0.0.4] - 2026-12-26

### Added

- Added script submission receipts, PIN-free host unlock, UUID-based MDM
  commands and typed Fleet identifier lookups. Existing call sites can migrate
  from `commands().run()` and `translator().translate()`.
- Added streamed package uploads from disk and `next_bytes()` for downloads.
- Added explicit `clear_enroll_secrets()` for removing all global secrets.

### Fixed

- Handle pending device actions, partial script results, nested enrollment
  secrets, scoped profiles and current certificate, carve, software, VPP,
  report and user responses. Preserve legacy response formats.
- Honor per-request retry overrides, fall back to backoff for expired retry
  dates and preserve custom HTTP clients when overriding the timeout.
- Reject invalid path segments before sending. Mark credentials sensitive and
  omit request URLs and response bodies from client tracing.
- Restrict managed preview tests to the disposable server. Isolate session
  deletion and propagate fixture cleanup failures. Require LDAPS and a
  complete reconciliation plan before the LDAP example changes Fleet users.

### Changed

- Share client state and upload buffers across clones and retries, encode
  queries in one pass and serialize profile batches directly.
- Updated the Rust dependency lockfile, including Tokio 1.55.0 and Rustls
  0.23.49. The minimum supported Rust version remains 1.88.
- Removed the direct `tokio-test` and `once_cell` development dependencies and
  limited Tokio's development features to the ones used by the examples and tests.
- Updated CodeQL to v4.39.7 and cargo-semver-checks-action to v2.10.
- Kept public `chrono::DateTime` types for compatibility and disabled chrono's
  default features in library builds. See the [maintenance advisory](https://rustsec.org/advisories/RUSTSEC-2026-0543.html).

## [0.0.3] - 2026-11-29

### Changed

- Updated 38 locked Rust dependencies, including `url` 2.5.9, and raised the
  Tokio dependency requirement to 1.54. The minimum supported Rust version is 1.88.
- Updated the CI checks to CodeQL v4.39.5, cargo-deny-action v2.1.5, and
  cargo-audit 0.23.0.

### Compatibility

- All 116 live tests passed on each of Fleet Community 4.94.1, 4.95.0, and 4.96.0.
  The smoke suite also passed on the Fleet 4.87.0 baseline.
- Public timestamps continue to use `chrono`. This release accepts its
  [unmaintained-crate advisory](https://rustsec.org/advisories/RUSTSEC-2026-0543).

## [0.0.2] - 2026-10-30

### Added

- Host-list options to populate labels and typed per-host policy results, without
  fetching software. Label and policy update times remain optional.
- Typed Host inventory accessors for OS build/platform family, hardware vendor,
  version and marketing name, logical CPU cores/subtype, public IP, primary/all-disk
  capacity, encryption state, Orbit/Desktop versions and detail freshness. Missing
  and null fields remain optional for compatibility with older Fleet responses.
- Generated `raw_api()` wrappers for 25 newly documented Fleet routes, including
  custom host vitals, Apple asset declarations, policy automation activities and
  resets, Microsoft Graph credentials, and host management operations.

### Changed

- Refreshed the pinned Fleet REST API documentation on 2026-10-01. Generated
  coverage now includes all 266 recognized routes; all 241 previous routes remain.
- Refreshed locked Cargo dependencies through 2026-10-30, including Tokio 1.54.1
  and serde_json 1.0.154, while retaining Rust 1.88 support.
- Updated pinned GitHub Actions, including CodeQL v4.39.1 and crates.io
  authentication v1.0.6.

### Fixed

- Pin disposable Fleet previews to matching fleetctl releases and preview
  configuration, avoiding setup failures when testing older Fleet versions.

## [0.0.1] - 2026-09-04

### Added

- Typestate-based client construction with API-token and email/password
  authentication.
- Curated typed endpoints for hosts, users, fleets, teams, labels, reports,
  queries, policies, scripts, software, vulnerabilities, MDM workflows,
  configuration, integrations, and related Fleet operations.
- Generated `raw_api()` wrappers for all 241 routes recognized in the pinned
  Fleet REST API documentation.
- Typed error mapping for authentication, MFA, validation, not-found, Premium,
  rate-limit, connection, timeout, serialization, and response-size failures.
- Configurable HTTP 429 retries with exponential backoff, jitter, and
  `Retry-After` support.
- Streaming downloads for large software packages and metadata-preserving
  in-memory downloads for bounded files.
- Offline mock-server integration tests, route-generation coverage, examples,
  and a deterministic disposable Fleet preview suite.
- CI checks for Rust 1.88 and stable, formatting, Clippy, tests, documentation,
  generated-code drift, and dependency advisories.
- Cross-platform CI, CodeQL scanning, dependency license/source policy,
  post-publication SemVer checks, Dependabot updates, and tag-driven crates.io
  trusted publishing.
- Guarded GitHub releases generated from the matching Keep a Changelog entry.

### Changed

- Renamed the crates.io package from the underscore spelling to
  `fleetdm-api-client`; the Rust crate path remains `fleetdm_api_client`.
- Adopted Rust 2024 with a minimum supported Rust version of 1.88.
- Made edition- and role-dependent configuration sections optional when Fleet
  omits them.
- Kept legacy team/query terminology available where needed while exposing
  current fleet/report routes.

### Fixed

- Corrected request paths, HTTP methods, multipart fields, query encoding, and
  response models across the curated endpoint surface.
- Preserved Fleet server messages, field errors, UUIDs, and rate-limit context.
- Rebuilt multipart requests safely for explicit 429 retries.
- Escaped LDAP usernames before substituting them into DN and search-filter
  templates in the role-synchronization example.
- Made live tests deterministic across Community and Premium/configuration
  capability differences.

### Security

- Require HTTPS for non-loopback Fleet URLs and reject base URLs containing
  credentials, paths, queries, or fragments.
- Disable redirects in the built-in HTTP client to avoid forwarding bearer
  credentials or request bodies to another origin.
- Validate authentication tokens, upload filenames, multipart field names,
  identifiers, and mutually exclusive request state before network I/O.
- Redact sensitive values from `Debug` implementations.
- Limit typed JSON responses to 8 MiB and raw or in-memory file responses to
  64 MiB; software package downloads use streaming instead.
- Do not retry transport failures or non-429 statuses, avoiding accidental
  duplicate mutations after ambiguous failures.
- Removed the tracked local environment file and retired the unused Docker
  Compose setup; disposable live tests now use Fleet Preview exclusively.

[Unreleased]: https://github.com/terjekv/fleetdm-api-client/compare/v0.0.4...HEAD
[0.0.4]: https://github.com/terjekv/fleetdm-api-client/compare/v0.0.3...v0.0.4
[0.0.3]: https://github.com/terjekv/fleetdm-api-client/compare/v0.0.2...v0.0.3
[0.0.2]: https://github.com/terjekv/fleetdm-api-client/compare/v0.0.1...v0.0.2
[0.0.1]: https://github.com/terjekv/fleetdm-api-client/releases/tag/v0.0.1
