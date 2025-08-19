# YY文字起こし Transcript Analyzer

This tool is designed to process exported CSV files from the **YY文字起こし** app (a Japanese speech-to-text app for accessibility) and generate reports of total transcript durations.
It summarizes usage by **day** and **month**, allowing you to analyze how much time was transcribed.

---

## Features

- Reads transcript logs (`.csv`) from the `yy字幕` folder.
- Supports **Shift-JIS** encoded input (default from YY文字起こし).
- Less deps
- Extracts:
  - Recording date
  - Recording duration
- Aggregates data:
  - **Daily totals** (all sessions on the same day)
  - **Monthly totals** (all sessions in the month)
- Exports clean CSV reports with:
  - Date
  - Daily total duration
  - Each recording duration
  - Final monthly total

---

## Example Output

For a month, the exported CSV looks like:

```csv
日付,合計時間,各録音時間
2025/08/01,01:35:22,00:30:12,01:05:10
2025/08/02,00:42:10,00:42:10
合計,02:17:32
```

---

## How It Works
1. Place the yy字幕 folder (containing exported .csv files from the app) in the same directory as the binary.
2. Run the program.
3. It will generate monthly reports in CSV format (YYYY-MM.csv).
Example output files:
```
2025-07.csv
2025-08.csv
```

## Usage
```
# Run from project root
cargo run --bin=ytime --release
```
The program will look for:
```
./yy字幕/*.csv
```
And generate:
```
./2025-08.csv
./2025-09.csv
```
