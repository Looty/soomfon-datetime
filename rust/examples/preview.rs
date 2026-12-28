//! Draws given moments to PNG files, for comparing layouts:
//! `cargo run --example preview -- out.png 2026 12 29 20 8 24h he`

use base64::Engine;
use soomfon_datetime::clock::{Language, LocalTime};
use soomfon_datetime::{Look, draw};
use std::path::Path;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [out, year, month, day, hour, minute, format, language] = args.as_slice() else {
        anyhow::bail!("usage: preview out.png year month day hour minute 12h|24h en|he");
    };
    let (year, month, day): (u16, u16, u16) = (year.parse()?, month.parse()?, day.parse()?);
    // Sakamoto's day-of-week.
    let y = year - u16::from(month < 3);
    let offset = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4][usize::from((month - 1) % 12)];
    let weekday = (y + y / 4 - y / 100 + y / 400 + offset + day) % 7;
    let t = LocalTime { year, month, day, weekday, hour: hour.parse()?, minute: minute.parse()?, second: 0, millis: 0 };
    let look = Look { twelve_hour: format == "12h", language: Language::from_setting(Some(language)) };
    let icon = Path::new(env!("CARGO_MANIFEST_DIR")).join("com.soomfondatetime.sdPlugin/images/icon.png");
    let url = draw::data_url(&t, look, &icon)?;
    let data = url.split_once(',').map_or("", |(_, data)| data);
    std::fs::write(out, base64::engine::general_purpose::STANDARD.decode(data)?)?;
    Ok(())
}
