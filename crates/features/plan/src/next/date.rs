//! Turning epoch milliseconds into the UTC date the brief records.

/// The `YYYY-MM-DD` UTC date of an epoch-millisecond time.
///
/// Implements: rust-plan/change-folder-files
pub(crate) fn utc_date(now_ms: i64) -> String {
    let days = now_ms.div_euclid(86_400_000);
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}")
}

/// The `YYYY-MM-DDTHH:MM:SS.mmmZ` UTC time of an epoch-millisecond time, as
/// JavaScript's `toISOString` writes it.
///
/// Implements: rust-plan/queue-approve
pub(crate) fn utc_timestamp(now_ms: i64) -> String {
    let days = now_ms.div_euclid(86_400_000);
    let millis = now_ms.rem_euclid(86_400_000);
    let (year, month, day) = civil_from_days(days);
    let hour = millis / 3_600_000;
    let minute = (millis % 3_600_000) / 60_000;
    let second = (millis % 60_000) / 1_000;
    let millisecond = millis % 1_000;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{millisecond:03}Z")
}

/// The civil date a count of days from 1970-01-01 gives.
///
/// Implements: rust-plan/change-folder-files
pub(crate) fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = if month_prime < 10 {
        month_prime + 3
    } else {
        month_prime - 9
    };
    if month <= 2 {
        year += 1;
    }
    (year, month, day)
}
