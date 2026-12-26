# Migrating timestamps from 0.0.4

The next release replaces `chrono::DateTime<chrono::Utc>` with
`fleetdm_api_client::Timestamp`, a re-export of `jiff::Timestamp`. This is a
breaking Rust API change. The getter names and their `Option` wrappers stay
the same. Callers that only compare or sort instants can usually keep their
existing code.

## Update type annotations and conversions

Import `Timestamp` from the client. No direct Jiff dependency is needed to use
the returned values.

```rust
use fleetdm_api_client::{Timestamp, models::Host};

fn last_seen(host: &Host) -> Timestamp {
    host.seen_time()
}
```

| In 0.0.4 | With Jiff |
| --- | --- |
| `DateTime<Utc>` | `Timestamp` |
| `Option<DateTime<Utc>>` | `Option<Timestamp>` |
| `Utc::now()` | `Timestamp::now()` |
| `instant.timestamp()` | `instant.as_second()` |
| `instant.timestamp_millis()` | `instant.as_millisecond()` |
| `instant.to_rfc3339()` | `instant.to_string()` |
| `DateTime::parse_from_rfc3339(text)?.with_timezone(&Utc)` | `text.parse::<Timestamp>()?` |

Jiff truncates fractional epoch units toward zero. For timestamps before
1970, use `instant.as_nanosecond().div_euclid(1_000_000_000)` if you need
seconds rounded down. This returns an `i128`.

## JSON and missing values

Fleet still sends date-time strings with an offset. Serialization normalizes
the instant to UTC with a `Z` suffix. Fractional precision can change in the
text even when the instant is identical. Compare parsed values if the exact
string representation does not matter.

```rust
use fleetdm_api_client::Timestamp;

let time: Timestamp = "2026-01-01T01:00:00.123456789+01:00".parse()?;
assert_eq!(time.to_string(), "2026-01-01T00:00:00.123456789Z");
```

`Software::last_opened_at()` still treats empty, null and missing values as
`None`. For a script receipt with no timestamp, `created_at_opt()` gives
`None` and the legacy `created_at()` projection returns `Timestamp::UNIX_EPOCH`.

If no other code needs chrono, remove it from your dependencies. Run
`cargo tree -i chrono` to identify any remaining transitive users.
