use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime};
use encoding_rs::SHIFT_JIS;
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::io::{BufRead, BufReader, BufWriter};
use std::path::{Path, PathBuf};

use crate::helper::{duration_hms, parse_duration, write_duration, write_int};

mod helper;

const INPUT_FOLDER: &'static str = "yy字幕";

#[derive(Debug)]
struct Record {
    date: NaiveDateTime,
    duration: Duration,
}

fn main() -> std::io::Result<()> {
    // Determine the folder where the binary is located
    let exe_path = std::env::current_exe()?;
    let exe_dir = exe_path.parent().unwrap_or_else(|| Path::new("."));

    // Dev Only
    // let exe_dir = std::env::current_dir()?;

    // Use the binary folder as base for your "yy字幕" folder
    let dir_path: PathBuf = exe_dir.join(INPUT_FOLDER);

    let dir_entries = fs::read_dir(dir_path)?;
    let files: Vec<_> = dir_entries
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().extension().map_or(false, |ext| ext == "csv"))
        .collect();

    let mut records = Vec::with_capacity(files.len());
    let mut buf: Vec<u8> = Vec::with_capacity(64);

    for entry in files {
        let path = entry.path();
        match process_file(&path, &mut buf) {
            Ok(record) => records.push(record),
            Err(e) => eprintln!("ファイルの処理中にエラーが発生しました: {:?} {}", path, e),
        }
        buf.clear();
    }

    export_to_csv_fast(&records, &exe_dir)?;

    Ok(())
}

fn process_file(path: &Path, buf: &mut Vec<u8>) -> std::io::Result<Record> {
    let file = fs::File::open(path)?;
    let mut reader = BufReader::new(file);

    // Skip first line
    reader.skip_until(b'\n')?;

    // Read date + duration lines into the same buffer
    buf.clear();
    reader.read_until(b'\n', buf)?; // date line
    reader.read_until(b'\n', buf)?; // duration line

    let text = SHIFT_JIS.decode_without_bom_handling(buf).0;
    let mut lines = text.lines();

    // parse date
    let date_line = lines
        .next()
        .ok_or(std::io::ErrorKind::InvalidData)?
        .strip_prefix("開催日時:")
        .ok_or(std::io::ErrorKind::InvalidData)?
        .trim();
    let date = NaiveDateTime::parse_from_str(date_line, "%Y/%m/%d %H:%M:%S")
        .map_err(|_| std::io::ErrorKind::InvalidData)?;

    // parse duration
    let duration_line = lines
        .next()
        .ok_or(std::io::ErrorKind::InvalidData)?
        .strip_prefix("録音時間:")
        .ok_or(std::io::ErrorKind::InvalidData)?;
    let duration = parse_duration(duration_line).ok_or(std::io::ErrorKind::InvalidData)?;

    Ok(Record { date, duration })
}

fn export_to_csv_fast(records: &[Record], out_dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(out_dir)?;

    // 月ごとにグループ化
    let mut monthly: HashMap<(i32, u32), Vec<&Record>> = HashMap::new();
    for rec in records {
        let key = (rec.date.year(), rec.date.month());
        monthly.entry(key).or_default().push(rec);
    }

    let mut scratch = [0u8; 1024 * 3]; // per-row buffer

    for ((year, month), recs) in monthly {
        let filename = out_dir.join(format!("{}-{:02}.csv", year, month));
        let file = fs::File::create(filename)?;
        let mut wtr = BufWriter::new(file);

        // ヘッダ
        const HEADER: &'static str = "日付,合計時間,各録音時間\n";
        wtr.write_all(HEADER.as_bytes())?;

        // 日ごとにまとめ
        let mut daily: HashMap<NaiveDate, (Vec<&Record>, Duration)> = HashMap::new();
        for rec in recs {
            let entry = daily.entry(rec.date.date()).or_default();
            entry.0.push(rec);
            entry.1 = entry.1 + rec.duration;
        }

        let mut days: Vec<_> = daily.keys().collect();
        days.sort();

        let mut monthly_total = Duration::zero();

        for day in days {
            let (recs_in_day, daily_total) = &daily[day];
            monthly_total = monthly_total + *daily_total;

            let mut cursor = 0;

            // 日付
            write_int(&mut scratch, &mut cursor, day.year() as i64, false);
            scratch[cursor] = b'/';
            cursor += 1;
            write_int(&mut scratch, &mut cursor, day.month() as i64, true);
            scratch[cursor] = b'/';
            cursor += 1;
            write_int(&mut scratch, &mut cursor, day.day() as i64, true);
            scratch[cursor] = b',';
            cursor += 1;

            // 日合計
            let (th, tm, ts) = duration_hms(*daily_total);
            write_duration(&mut scratch, &mut cursor, th, tm, ts);

            // 各録音時間
            for r in recs_in_day {
                scratch[cursor] = b',';
                cursor += 1;
                let (h, m, s) = duration_hms(r.duration);
                write_duration(&mut scratch, &mut cursor, h, m, s);
            }

            scratch[cursor] = b'\n';
            cursor += 1;
            wtr.write_all(&scratch[..cursor])?;
        }

        // 月合計
        let mut cursor = 0;
        const TOTAL_LABEL: &'static str = "合計,";
        scratch[cursor..cursor + TOTAL_LABEL.len()].copy_from_slice(TOTAL_LABEL.as_bytes());
        cursor += TOTAL_LABEL.len();

        let (mh, mm, ms) = duration_hms(monthly_total);
        write_duration(&mut scratch, &mut cursor, mh, mm, ms);

        scratch[cursor] = b'\n';
        cursor += 1;
        wtr.write_all(&scratch[..cursor])?;

        wtr.flush()?;
    }

    Ok(())
}
