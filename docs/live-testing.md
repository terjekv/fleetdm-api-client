# Live testing

Live tests validate the client against a real Fleet server. The normal workflow
uses Fleet's local preview environment and is disposable; external-server runs
require additional care.

## Coverage

The suite covers 27 endpoint modules. The strongest areas are authentication, hosts, certificates, setup
experience, software, and users.

The suite exercises:

- token and password authentication, public auth, SSO error paths, password
  changes, session behavior, and typed authentication failures;
- list, filter, sorting, pagination, detail, create, update, and delete behavior;
- deterministic report, label, policy, script, user, and optional Premium fleet
  fixtures;
- reports and live queries against a preview host;
- software, vulnerability, MDM, certificate, configuration, integration, and
  setup-experience response compatibility;
- Community/Premium and optional-integration error classification.

A passing test may deliberately stop after verifying that Fleet reports an
optional feature as unavailable. The default Community preview cannot exercise
successful Premium, configured SSO, SMTP/SES, APNs, ABM/VPP, SCIM, or real-device
MDM workflows. Generated raw route coverage is tested offline rather than by
calling every documented route live.

The fixture manager and authenticated tests select curated routes using
`build_for_server()`. A Community preview can return an explicit MDM-disabled
response or an email-configuration error. Tests check the applicable error
before accepting that outcome.

For the LDAP example, run the [private LDAPS test](ldap-role-sync.md#local-integration-test)
separately. It needs no Fleet credentials.

## Prerequisites

- Docker with a running daemon
- `curl`
- `tar`
- `mktemp`
- `shasum` or `sha256sum`
- Rust 1.88 or newer

## Disposable preview

Preview requires `http://localhost:1337`. An inherited `FLEET_URL` or
`--fleet-url` pointing elsewhere stops the run before startup. Unset external
credentials before running the full preview suite.

```bash
scripts/live-test.sh
```

The script:

1. resolves the requested Fleet release (or the latest release by default) and
   selects its matching `fleetctl`;
2. downloads its archive and published checksum;
3. verifies the archive before execution;
4. starts `fleetctl preview` on loopback with the server image and preview
   configuration pinned to that release;
5. authenticates through this Rust client;
6. seeds deterministic fixtures and records their exact IDs in a temporary
   manifest;
7. runs live tests serially;
8. restores the fixture host and deletes seeded resources, including after test
   failures;
9. stops the preview unless `--keep-running` was requested.

Useful variants:

```bash
# Small stable subset
scripts/live-test.sh --smoke

# Specific Fleet version
scripts/live-test.sh --tag=v4.87.0

# Current Fleet main preview
scripts/live-test.sh --tag=main

# One test or module name filter
scripts/live-test.sh --test-filter=live::hosts

# Reset preview state before starting
scripts/live-test.sh --reset

# Exercise Premium paths with an authorized test license
scripts/live-test.sh --license-key="your-test-license"
```

The full suite defaults to one test thread because tests share and mutate server
state. Increase `--test-threads` only after verifying the selected tests are
independent.

Released version tags accept `v4.87.0`, `4.87.0`, or `fleet-v4.87.0`.
Non-release tags such as `main` use the latest released `fleetctl` and the preview
configuration from `main`; compatibility with unreleased server changes is not
guaranteed.

## External Fleet servers

The safe external path is the read-only smoke suite:

```bash
FLEET_URL="https://fleet.example.com" \
FLEET_EMAIL="admin@example.com" \
FLEET_PASSWORD="secret" \
  scripts/live-test.sh --external --smoke
```

Supply explicit credentials and an HTTPS origin, or a loopback HTTP origin.
Choose exactly one of `--smoke` and `--allow-destructive`. The latter enables
fixture creation and mutating tests.

```bash
FLEET_URL="https://fleet.example.com" \
FLEET_EMAIL="admin@example.com" \
FLEET_PASSWORD="secret" \
  scripts/live-test.sh --external --allow-destructive
```

That command can create, update and delete Fleet resources. Use only a
dedicated test instance. External fixture setup leaves existing hosts in place.
The session deletion test uses a newly authenticated fixture user and checks
the session IDs before deleting one.

## Compatibility matrix

Run the pinned baseline and latest Fleet release:

```bash
scripts/live-compat-matrix.sh
```

The matrix defaults to smoke coverage. Set `FLEET_COMPAT_MODE=full` to run all
tests for each version. The scheduled GitHub Actions workflow runs the full suite on
Fleet 4.87 and latest.

## Secrets and diagnostics

Credentials are passed through environment variables, not command-line
arguments. Temporary token and fixture manifests are deleted during cleanup.
Never commit preview logs, manifests, API tokens, Fleet license keys, or external
server credentials.

Only the Fleet preview subprocess uses a `022` umask so the updater can
create its required `0755` directories. The harness retains `077` when writing
logs and manifests.

The script keeps temporary files private and omits preview logs from failure
output. If restoring a host fails, cleanup retains the fixture fleet, attempts
independent deletions and reports failure. Check Fleet for remaining fixtures
before repeating a failed run.
