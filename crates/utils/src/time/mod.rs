//! Times as people read them.

/// How long ago `time` (seconds since the epoch) was: `now`, `5m ago`, `3h ago`, `2d ago`, `4mo ago`, `1y ago`.
pub fn ago(time: i64) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(time);
    match (now - time).max(0) {
        0..60 => "now".into(),
        s @ 60..3600 => format!("{}m ago", s / 60),
        s @ 3600..86_400 => format!("{}h ago", s / 3600),
        s @ 86_400..2_592_000 => format!("{}d ago", s / 86_400),
        s @ 2_592_000..31_536_000 => format!("{}mo ago", s / 2_592_000),
        s => format!("{}y ago", s / 31_536_000),
    }
}

/// How long a span is, to the precision that matters at its size: `120ms`, `3.2s`, `45s`, `5m 3s`,
/// `2h 5m`, `3d 4h`. A unit that is zero is left out (`5m`, not `5m 0s`).
pub fn duration(span: std::time::Duration) -> String {
    let (millis, secs) = (span.as_millis(), span.as_secs());
    let pair = |big: u64, small: u64, big_unit: &str, small_unit: &str| match small {
        0 => format!("{big}{big_unit}"),
        small => format!("{big}{big_unit} {small}{small_unit}"),
    };
    match secs {
        0 => format!("{millis}ms"),
        1..10 => format!("{}.{}s", secs, millis % 1000 / 100),
        10..60 => format!("{secs}s"),
        60..3600 => pair(secs / 60, secs % 60, "m", "s"),
        3600..86_400 => pair(secs / 3600, secs % 3600 / 60, "h", "m"),
        _ => pair(secs / 86_400, secs % 86_400 / 3600, "d", "h"),
    }
}

/// `YYYY-MM-DD HH:MM` in UTC from seconds since the epoch.
pub fn utc(secs: i64) -> String {
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);

    // Civil-from-days (Howard Hinnant).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);

    format!("{year:04}-{month:02}-{day:02} {:02}:{:02}", rem / 3600, rem % 3600 / 60)
}

#[cfg(test)]
mod tests;
