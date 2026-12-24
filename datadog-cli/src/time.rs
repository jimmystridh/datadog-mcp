//! Time arguments: `15m`, `now-2h`, `now`, ISO-8601 dates and times, or Unix seconds/milliseconds.

use anyhow::{bail, Result};
use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};

/// Converts a time argument to Datadog date math for event-platform searches.
pub fn date_math(input: &str) -> String {
    let input = input.trim();
    if relative_seconds(input).is_some() {
        format!("now-{input}")
    } else {
        input.to_string()
    }
}

/// Converts a time argument to Unix seconds, relative to `now`.
pub fn unix_seconds(input: &str, now: i64) -> Result<i64> {
    let input = input.trim();
    if input == "now" {
        return Ok(now);
    }
    if let Some(seconds) = input.strip_prefix("now-").and_then(relative_seconds) {
        return Ok(now - seconds);
    }
    if let Some(seconds) = relative_seconds(input) {
        return Ok(now - seconds);
    }
    if !input.is_empty() && input.bytes().all(|byte| byte.is_ascii_digit()) {
        let value: i64 = input.parse()?;
        return Ok(if input.len() >= 13 {
            value / 1000
        } else {
            value
        });
    }
    if let Ok(time) = DateTime::parse_from_rfc3339(input) {
        return Ok(time.timestamp());
    }
    for format in ["%Y-%m-%dT%H:%M:%S", "%Y-%m-%dT%H:%M", "%Y-%m-%d %H:%M"] {
        if let Ok(time) = NaiveDateTime::parse_from_str(input, format) {
            return Ok(time.and_utc().timestamp());
        }
    }
    if let Ok(date) = NaiveDate::parse_from_str(input, "%Y-%m-%d") {
        return Ok(date
            .and_hms_opt(0, 0, 0)
            .expect("midnight is valid")
            .and_utc()
            .timestamp());
    }
    bail!("unrecognised time '{input}'; use 15m, 2h, 7d, now-1h, now, 2026-10-29T10:00:00Z, or Unix seconds")
}

pub fn now() -> i64 {
    Utc::now().timestamp()
}

fn relative_seconds(input: &str) -> Option<i64> {
    let split = input.find(|c: char| !c.is_ascii_digit())?;
    let (amount, unit) = input.split_at(split);
    let amount: i64 = amount.parse().ok()?;
    let unit_seconds = match unit {
        "s" => 1,
        "m" => 60,
        "h" => 3600,
        "d" => 86_400,
        "w" => 604_800,
        _ => return None,
    };
    amount.checked_mul(unit_seconds)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_800_000_000;

    #[test]
    fn date_math_prefixes_relative_durations_only() {
        assert_eq!(date_math("15m"), "now-15m");
        assert_eq!(date_math("now-2h"), "now-2h");
        assert_eq!(date_math("now"), "now");
        assert_eq!(date_math("2026-10-29T10:00:00Z"), "2026-10-29T10:00:00Z");
    }

    #[test]
    fn unix_seconds_accepts_every_supported_form() {
        assert_eq!(unix_seconds("now", NOW).unwrap(), NOW);
        assert_eq!(unix_seconds("15m", NOW).unwrap(), NOW - 900);
        assert_eq!(unix_seconds("now-2h", NOW).unwrap(), NOW - 7200);
        assert_eq!(unix_seconds("1w", NOW).unwrap(), NOW - 604_800);
        assert_eq!(unix_seconds("1700000000", NOW).unwrap(), 1_700_000_000);
        assert_eq!(unix_seconds("1700000000123", NOW).unwrap(), 1_700_000_000);
        assert_eq!(
            unix_seconds("2023-11-14T22:13:20Z", NOW).unwrap(),
            1_700_000_000
        );
        assert_eq!(unix_seconds("2023-11-14", NOW).unwrap(), 1_699_920_000);
        assert!(unix_seconds("yesterday", NOW).is_err());
        assert!(unix_seconds("15x", NOW).is_err());
    }
}
