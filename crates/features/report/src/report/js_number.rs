//! Writing numbers as JavaScript's `Number::toString` and costs as `toFixed`.
//!
//! Implements: rust-report/report-cost-text
//! Implements: rust-report/report-sizes

/// One number as JavaScript's `Number::toString` writes it.
///
/// Implements: rust-report/report-sizes
pub(crate) fn number(value: f64) -> String {
    crate::query::json::real_text(value)
}

/// One number as the JSON value JavaScript writes.
///
/// Implements: rust-report/report-sizes
pub(crate) fn json_number(value: f64) -> serde_json::Value {
    serde_json::from_str(&number(value)).expect("a JavaScript number is JSON")
}

/// A non-negative number rounded half up, as JavaScript's `Math.round` does.
///
/// Implements: rust-report/report-usage
pub(crate) fn round(value: f64) -> f64 {
    value.round()
}

/// A duration in milliseconds as TypeScript's `formatDuration` writes it.
///
/// Implements: rust-report/report-usage
pub(crate) fn duration(milliseconds: f64) -> String {
    if milliseconds <= 0.0 {
        return "0s".to_owned();
    }
    let total_seconds = round(milliseconds / 1000.0);
    if total_seconds < 60.0 {
        return format!("{}s", number(total_seconds));
    }
    let minutes = (total_seconds / 60.0).floor();
    let seconds = total_seconds - minutes * 60.0;
    if seconds > 0.0 {
        format!("{}m {}s", number(minutes), number(seconds))
    } else {
        format!("{}m", number(minutes))
    }
}

/// A cost's reported text: `not reported` only when nothing reported a cost.
///
/// Implements: rust-report/report-cost-text
pub(crate) fn reported_cost(total: f64, reported_count: u64) -> String {
    if total == 0.0 && reported_count == 0 {
        return "not reported".to_owned();
    }
    cost(total)
}

/// A total as a dollar amount with JavaScript's `toFixed` decimals.
///
/// Implements: rust-report/report-cost-text
fn cost(total: f64) -> String {
    let decimals = if total >= 0.01 { 2 } else { 4 };
    format!("${}", fixed(total, decimals))
}

/// A number with `decimals` digits, rounding a tie away from zero.
fn fixed(value: f64, decimals: usize) -> String {
    let negative = value < 0.0;
    let scale = 10_f64.powi(i32::try_from(decimals).expect("a digit count fits in an i32"));
    let rounded = (value.abs() * scale).round();
    let digits = format!("{rounded:.0}");
    let (whole, fraction) = if digits.len() <= decimals {
        (
            "0".to_owned(),
            format!("{}{}", "0".repeat(decimals - digits.len()), digits),
        )
    } else {
        let split = digits.len() - decimals;
        (digits[..split].to_owned(), digits[split..].to_owned())
    };
    let text = format!("{whole}.{fraction}");
    if negative { format!("-{text}") } else { text }
}
