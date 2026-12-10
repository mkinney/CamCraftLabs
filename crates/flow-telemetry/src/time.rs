//! UTC times as seconds since 1970-01-01: reads the `YYYY-MM-DDTHH:MM:SSZ`
//! form GitHub returns and `YYYY-MM-DD` dates, and writes dates back. Only
//! the proleptic Gregorian calendar and UTC; no time zones. Original code
//! (a year loop, no date library).

const DAY: i64 = 86_400;

fn is_leap(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

fn days_in_month(y: i64, m: i64) -> i64 {
    match m {
        2 if is_leap(y) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Days from 1970-01-01 to the given date; years 1970 to 9999.
fn days_from_date(y: i64, m: i64, d: i64) -> Result<i64, String> {
    if !(1970..=9999).contains(&y) || !(1..=12).contains(&m) {
        return Err(format!("date {y:04}-{m:02}-{d:02} is out of range"));
    }
    if d < 1 || d > days_in_month(y, m) {
        return Err(format!("date {y:04}-{m:02}-{d:02} has no such day"));
    }
    let mut days = 0;
    for year in 1970..y {
        days += if is_leap(year) { 366 } else { 365 };
    }
    for month in 1..m {
        days += days_in_month(y, month);
    }
    Ok(days + d - 1)
}

fn num(s: &str, what: &str, text: &str) -> Result<i64, String> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("`{text}`: the {what} is not a number"));
    }
    s.parse::<i64>()
        .map_err(|e| format!("`{text}`: the {what}: {e}"))
}

/// Reads `YYYY-MM-DD` as midnight UTC of that day.
pub fn parse_date(text: &str) -> Result<i64, String> {
    let parts: Vec<&str> = text.split('-').collect();
    if parts.len() != 3 || parts[0].len() != 4 || parts[1].len() != 2 || parts[2].len() != 2 {
        return Err(format!("`{text}` is not a YYYY-MM-DD date"));
    }
    let y = num(parts[0], "year", text)?;
    let m = num(parts[1], "month", text)?;
    let d = num(parts[2], "day", text)?;
    Ok(days_from_date(y, m, d)? * DAY)
}

/// Reads GitHub's `YYYY-MM-DDTHH:MM:SSZ` (fractional seconds are dropped).
pub fn parse_timestamp(text: &str) -> Result<i64, String> {
    let body = text
        .strip_suffix('Z')
        .ok_or_else(|| format!("`{text}` is not a UTC time (no trailing Z)"))?;
    let (date, clock) = body
        .split_once('T')
        .ok_or_else(|| format!("`{text}` has no T between date and time"))?;
    let clock = clock.split('.').next().unwrap_or(clock);
    let hms: Vec<&str> = clock.split(':').collect();
    if hms.len() != 3 {
        return Err(format!("`{text}`: the time is not HH:MM:SS"));
    }
    let h = num(hms[0], "hour", text)?;
    let mi = num(hms[1], "minute", text)?;
    let s = num(hms[2], "second", text)?;
    if h > 23 || mi > 59 || s > 60 {
        return Err(format!("`{text}`: the time is out of range"));
    }
    Ok(parse_date(date)? + h * 3600 + mi * 60 + s)
}

/// Reads a range bound: a date (midnight UTC) or a full timestamp.
pub fn parse_bound(text: &str) -> Result<i64, String> {
    if text.contains('T') {
        parse_timestamp(text)
    } else {
        parse_date(text)
    }
}

/// The date of a time as `YYYY-MM-DD`, with `HH:MMZ` added when the time is
/// not midnight.
pub fn format_date(t: i64) -> String {
    let mut days = t.div_euclid(DAY);
    let secs = t.rem_euclid(DAY);
    let mut y = 1970;
    loop {
        let len = if is_leap(y) { 366 } else { 365 };
        if days < len {
            break;
        }
        days -= len;
        y += 1;
    }
    let mut m = 1;
    while days >= days_in_month(y, m) {
        days -= days_in_month(y, m);
        m += 1;
    }
    let date = format!("{y:04}-{m:02}-{:02}", days + 1);
    if secs == 0 {
        date
    } else {
        format!("{date} {:02}:{:02}Z", secs / 3600, secs % 3600 / 60)
    }
}

#[cfg(test)]
mod time_tests {
    use super::*;

    #[test]
    fn reads_known_dates() {
        assert_eq!(parse_date("1970-01-01"), Ok(0));
        // 2000-03-01: 30 years (7 leap) + Jan + 29 days of the leap February.
        assert_eq!(parse_date("2000-03-01"), Ok((30 * 365 + 7 + 31 + 29) * DAY));
        assert_eq!(parse_date("2026-12-01"), Ok(1_796_083_200));
        assert_eq!(parse_timestamp("2026-12-10T02:22:28Z"), Ok(1_796_869_348));
        assert_eq!(
            parse_timestamp("2026-12-10T02:22:28.123Z"),
            Ok(1_796_869_348)
        );
    }

    #[test]
    fn refuses_bad_input() {
        assert!(parse_date("2026-02-29").is_err());
        assert!(parse_date("2028-02-29").is_ok());
        assert!(parse_date("1900-02-28").is_err());
        assert!(parse_date("2026-13-01").is_err());
        assert!(parse_date("26-12-01").is_err());
        assert!(parse_date("2026-1x-01").is_err());
        assert!(parse_timestamp("2026-12-10T02:22:28").is_err());
        assert!(parse_timestamp("2026-12-10 02:22:28Z").is_err());
        assert!(parse_timestamp("2026-12-10T24:00:00Z").is_err());
    }

    #[test]
    fn round_trips() {
        for d in ["1970-01-01", "2000-02-29", "2026-12-08", "2099-12-31"] {
            assert_eq!(parse_date(d).map(format_date).as_deref(), Ok(d));
        }
        let t = parse_timestamp("2026-12-10T02:22:28Z").unwrap_or_default();
        assert_eq!(format_date(t), "2026-12-10 02:22Z");
        assert_eq!(parse_bound("2026-12-10T02:22:28Z"), Ok(t));
        assert_eq!(parse_bound("2026-12-10"), parse_date("2026-12-10"));
    }
}
