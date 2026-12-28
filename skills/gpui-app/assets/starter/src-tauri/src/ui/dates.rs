//! Days, the way they are where the reader is.

use time::{OffsetDateTime, UtcOffset};

/// From seconds since 1970, as 2026-01-31.
pub fn day_of(seconds: i64) -> String {
    let at = OffsetDateTime::from_unix_timestamp(seconds).unwrap_or(OffsetDateTime::UNIX_EPOCH);
    let here = at.to_offset(UtcOffset::local_offset_at(at).unwrap_or(UtcOffset::UTC)).date();
    format!("{}-{:02}-{:02}", here.year(), u8::from(here.month()), here.day())
}
