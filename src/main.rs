use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime};
use encoding_rs::SHIFT_JIS;
use std::collections::HashMap;
use std::fmt::Write;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

#[derive(Debug)]
struct Record {
    date: NaiveDateTime,
    duration: Duration,
}

#[inline]
fn parse_duration(mut s: &str) -> Option<Duration> {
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

#[inline]
fn parse_num(s: &str) -> Option<(u64, &str)> {
    let s = s.trim_start();
    let num_end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    if num_end == 0 {
        return None;
    }
    s[..num_end].parse().ok().map(|n| (n, &s[num_end..]))
}

fn process_file(path: &Path, buf: &mut Vec<u8>) -> std::io::Result<Record> {
    let file = fs::File::open(path)?;
    let mut reader = BufReader::new(file);

    // Skip the first line
    reader.skip_until(b'\n')?;

    // date
    reader.read_until(b'\n', buf)?;
    let date_str = SHIFT_JIS.decode_without_bom_handling(buf).0;
    let date = NaiveDateTime::parse_from_str(
        date_str
            .strip_prefix("開催日時:")
            .ok_or(std::io::ErrorKind::InvalidData)?
            .trim(),
        "%Y/%m/%d %H:%M:%S",
    )
    .map_err(|_| std::io::ErrorKind::InvalidData)?; // convert parse error

    buf.clear();

    // duration
    reader.read_until(b'\n', buf)?;
    let dur_str = SHIFT_JIS.decode_without_bom_handling(buf).0;
    let duration = parse_duration(
        dur_str
            .strip_prefix("録音時間:")
            .ok_or(std::io::ErrorKind::InvalidData)?,
    )
    .ok_or(std::io::ErrorKind::InvalidData)?;

    Ok(Record { date, duration })
}

#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

fn main() -> std::io::Result<()> {
    let _profiler = dhat::Profiler::new_heap();
    // Determine the folder where the binary is located
    // let exe_path = std::env::current_exe()?;
    // let exe_dir = exe_path.parent().unwrap_or_else(|| Path::new("."));

    // Dev Only
    let exe_dir = std::env::current_dir()?;

    // Use the binary folder as base for your "y字幕" folder
    let dir_path: PathBuf = exe_dir.join("y字幕");

    let dir_entries = fs::read_dir(dir_path)?;
    let files: Vec<_> = dir_entries
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().extension().map_or(false, |ext| ext == "csv"))
        .collect();

    let mut records = Vec::with_capacity(files.len());
    let mut buf: Vec<u8> = Vec::with_capacity(32);

    for entry in files {
        let path = entry.path();
        match process_file(&path, &mut buf) {
            Ok(record) => records.push(record),
            _ => eprintln!("ファイルの処理中にエラーが発生しました: {:?}", path),
        }
        buf.clear();
    }

    export_to_csv(&records, &exe_dir)?;

    Ok(())
}

fn export_to_csv(records: &[Record], out_dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(out_dir)?;
    let mut scratch = String::with_capacity(32); // reused buffer for formatting

    // 月ごとにグループ化
    let mut monthly: HashMap<(i32, u32), Vec<&Record>> = HashMap::new();
    for rec in records {
        let key = (rec.date.year(), rec.date.month());
        monthly.entry(key).or_default().push(rec);
    }

    for ((year, month), recs) in monthly {
        let filename = out_dir.join(format!("{}-{:02}.csv", year, month));
        let mut wtr = csv::WriterBuilder::new()
            .flexible(true)
            .from_path(filename)?;

        // ヘッダ
        wtr.write_record(&["日付", "合計時間", "各録音時間"])?;

        // 日ごとにまとめ、日合計を計算
        let mut daily: HashMap<NaiveDate, (Vec<&Record>, Duration)> = HashMap::new();
        for rec in recs {
            let entry = daily.entry(rec.date.date()).or_default();
            entry.0.push(rec);
            entry.1 = entry.1 + rec.duration;
        }

        // 日付でソート
        let mut days: Vec<_> = daily.keys().collect();
        days.sort();

        let mut monthly_total = Duration::zero();

        for day in days {
            let (recs_in_day, daily_total) = &daily[day];
            monthly_total = monthly_total + *daily_total;

            // allocate exactly: 1 (date) + 1 (total) + recordings
            let mut record_buffer = Vec::with_capacity(2 + recs_in_day.len());

            // 日付
            scratch.clear();
            write!(&mut scratch, "{}", day.format("%Y/%m/%d"))
                .map_err(|_| std::io::ErrorKind::InvalidInput)?;
            record_buffer.push(scratch.clone());

            // 日合計
            scratch.clear();
            let (th, tm, ts) = duration_hms(*daily_total);
            write!(&mut scratch, "{}:{:02}:{:02}", th, tm, ts)
                .map_err(|_| std::io::ErrorKind::InvalidInput)?;
            record_buffer.push(scratch.clone());

            // 各録音時間
            for r in recs_in_day {
                scratch.clear();
                let (h, m, s) = duration_hms(r.duration);
                write!(&mut scratch, "{}:{:02}:{:02}", h, m, s)
                    .map_err(|_| std::io::ErrorKind::InvalidInput)?;
                record_buffer.push(scratch.clone());
            }

            wtr.write_record(&record_buffer)?;
        }

        // 月合計
        scratch.clear();
        let (mh, mm, ms) = duration_hms(monthly_total);
        write!(&mut scratch, "{}:{:02}:{:02}", mh, mm, ms)
            .map_err(|_| std::io::ErrorKind::InvalidInput)?;
        wtr.write_record(&["合計".to_string(), scratch.clone()])?;

        wtr.flush()?;
    }

    Ok(())
}

// Helper function to convert chrono::Duration to h/m/s
fn duration_hms(d: Duration) -> (i64, i64, i64) {
    let h = d.num_hours();
    let m = (d - Duration::hours(h)).num_minutes();
    let s = (d - Duration::hours(h) - Duration::minutes(m)).num_seconds();
    (h, m, s)
}
