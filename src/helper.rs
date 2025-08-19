use chrono::Duration;

#[inline]
pub fn parse_duration(mut s: &str) -> Option<Duration> {
    s = s.trim();
    let mut total = Duration::zero();

    while !s.is_empty() {
        let (num, rest) = parse_num(s)?;
        s = rest.trim_start();

        if s.starts_with("分") {
            total = total + Duration::minutes(num as i64);
            s = &s["分".len()..];
        } else if s.starts_with("時間") || s.starts_with("時") {
            total = total + Duration::hours(num as i64);
            s = &s["時間".len()..];
        } else if s.starts_with("秒") {
            total = total + Duration::seconds(num as i64);
            s = &s["秒".len()..];
        } else {
            return None;
        }

        s = s.trim_start();
    }

    Some(total)
}

// Helper function to convert chrono::Duration to h/m/s
#[inline]
pub fn duration_hms(d: Duration) -> (i64, i64, i64) {
    let h = d.num_hours();
    let m = (d - Duration::hours(h)).num_minutes();
    let s = (d - Duration::hours(h) - Duration::minutes(m)).num_seconds();
    (h, m, s)
}

#[inline]
pub fn parse_num(s: &str) -> Option<(u64, &str)> {
    let s = s.trim_start();
    let num_end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    if num_end == 0 {
        return None;
    }
    s[..num_end].parse().ok().map(|n| (n, &s[num_end..]))
}

#[inline(always)]
pub fn write_int(buf: &mut [u8], cursor: &mut usize, val: i64, pad: bool) {
    if pad && val < 10 {
        buf[*cursor] = b'0';
        *cursor += 1;
    }
    let mut itoa_buf = itoa::Buffer::new();
    let s = itoa_buf.format(val);
    buf[*cursor..*cursor + s.len()].copy_from_slice(s.as_bytes());
    *cursor += s.len();
}

#[inline(always)]
pub fn write_duration(buf: &mut [u8], cursor: &mut usize, h: i64, m: i64, s: i64) {
    write_int(buf, cursor, h, false);
    buf[*cursor] = b':';
    *cursor += 1;
    write_int(buf, cursor, m, true);
    buf[*cursor] = b':';
    *cursor += 1;
    write_int(buf, cursor, s, true);
}
