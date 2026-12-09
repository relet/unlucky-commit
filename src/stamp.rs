//! Date and time based hash prefixes.

/// Parses git's `<unix seconds> <+/-HHMM>` and returns local (Y, M, D, h, m).
fn local_fields(git_date: &str) -> Option<(i64, i64, i64, i64, i64)> {
    let mut parts = git_date.split_whitespace();
    let secs: i64 = parts.next()?.parse().ok()?;
    let tz = parts.next()?;
    let sign = if tz.starts_with('-') { -1 } else { 1 };
    let digits: i64 = tz.get(1..)?.parse().ok()?;
    let local = secs + sign * ((digits / 100) * 3600 + (digits % 100) * 60);

    let days = local.div_euclid(86400);
    let rem = local.rem_euclid(86400);
    // Civil-from-days (Howard Hinnant's algorithm).
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    Some((y, m, d, rem / 3600, rem % 3600 / 60))
}

/// `0261209` for 2026-12-09: the year without its millennium, then month and day.
pub fn date_prefix(git_date: &str) -> Option<String> {
    let (y, m, d, _, _) = local_fields(git_date)?;
    Some(format!("{:03}{:02}{:02}", y % 1000, m, d))
}

/// `261209` for 2026-12-09.
pub fn day_prefix(git_date: &str) -> Option<String> {
    let (y, m, d, _, _) = local_fields(git_date)?;
    Some(format!("{:02}{:02}{:02}", y % 100, m, d))
}

/// `26c091017` (YY, month as one hex digit, DD, HH, mm) for 2026-12-09 10:17.
pub fn time_prefix(git_date: &str) -> Option<String> {
    let (y, m, d, h, min) = local_fields(git_date)?;
    Some(format!("{:02}{:x}{:02}{:02}{:02}", y % 100, m, d, h, min))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats() {
        // 2026-12-09 09:17:57 UTC, shown in UTC+1
        assert_eq!(date_prefix("1796807877 +0100").unwrap(), "0261209");
        assert_eq!(time_prefix("1796807877 +0100").unwrap(), "26c091017");
    }

    #[test]
    fn day() {
        assert_eq!(day_prefix("1796807877 +0100").unwrap(), "261209");
    }

    #[test]
    fn local_offset_crosses_midnight() {
        assert_eq!(date_prefix("1796860799 -0500").unwrap(), "0261209");
        assert_eq!(date_prefix("1796860799 +0100").unwrap(), "0261210");
    }
}
