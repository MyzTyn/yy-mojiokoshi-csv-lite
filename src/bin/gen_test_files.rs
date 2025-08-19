use encoding_rs::SHIFT_JIS;
use rand::Rng;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

// Generate Test files
fn main() -> std::io::Result<()> {
    let out_dir = Path::new("test_records");
    fs::create_dir_all(out_dir)?;

    let mut rng = rand::rng();

    for i in 0..50_000 {
        let filename = out_dir.join(format!("file_{:06}.csv", i));
        let mut file = File::create(filename)?;

        let year = 2025;
        let month = rng.random_range(1..=8);
        let day = rng.random_range(1..=28);
        let hour = rng.random_range(0..24);
        let min = rng.random_range(0..60);
        let sec = rng.random_range(0..60);
        let duration_secs = rng.random_range(1..=3600);

        let lines = format!(
            "会議名:\n開催日時:{:04}/{:02}/{:02} {:02}:{:02}:{:02}\n録音時間:{}秒\n",
            year, month, day, hour, min, sec, duration_secs
        );

        let (encoded, _, _) = SHIFT_JIS.encode(lines.as_str());
        file.write_all(&encoded)?;
    }

    println!("100,000 Shift-JIS test files generated in {:?}", out_dir);
    Ok(())
}
