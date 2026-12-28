//! Local time and its formatting. Only `now` touches Windows.

use std::time::Duration;
use windows::Win32::System::SystemInformation::GetLocalTime;

/// A wall-clock moment in the local time zone.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LocalTime {
    pub year: u16,
    /// 1 to 12.
    pub month: u16,
    pub day: u16,
    /// 0 is Sunday.
    pub weekday: u16,
    pub hour: u16,
    pub minute: u16,
    pub second: u16,
    pub millis: u16,
}

impl LocalTime {
    /// Read on every call, so clock and time zone changes show up at once.
    pub fn now() -> Self {
        // SAFETY: no arguments, returns a plain struct.
        let t = unsafe { GetLocalTime() };
        Self {
            year: t.wYear,
            month: t.wMonth,
            day: t.wDay,
            weekday: t.wDayOfWeek,
            hour: t.wHour,
            minute: t.wMinute,
            second: t.wSecond,
            millis: t.wMilliseconds,
        }
    }

    /// What the key shows: changes whenever the drawing would.
    pub fn shown(&self) -> (u16, u16, u16, u16, u16) {
        (self.year, self.month, self.day, self.hour, self.minute)
    }

    /// Time to the next minute boundary, plus a margin so we don't land just before it.
    pub fn until_next_minute(&self) -> Duration {
        let into = u64::from(self.second) * 1000 + u64::from(self.millis);
        Duration::from_millis(60_000u64.saturating_sub(into) + 120)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Language {
    #[default]
    En,
    He,
}

const WEEKDAYS_EN: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const MONTHS_EN: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const WEEKDAYS_HE: [&str; 7] = ["יום ראשון", "יום שני", "יום שלישי", "יום רביעי", "יום חמישי", "יום שישי", "יום שבת"];
const MONTHS_HE: [&str; 12] =
    ["ינואר", "פברואר", "מרץ", "אפריל", "מאי", "יוני", "יולי", "אוגוסט", "ספטמבר", "אוקטובר", "נובמבר", "דצמבר"];

impl Language {
    /// Unknown or missing: English.
    pub fn from_setting(value: Option<&str>) -> Self {
        if value == Some("he") { Self::He } else { Self::En }
    }

    pub fn is_rtl(self) -> bool {
        self == Self::He
    }

    /// `Aug 6` / `6 באוגוסט`.
    pub fn date(self, t: &LocalTime) -> String {
        let month = usize::from(t.month.clamp(1, 12) - 1);
        match self {
            Self::En => format!("{} {}", MONTHS_EN[month], t.day),
            Self::He => format!("{} ב{}", t.day, MONTHS_HE[month]),
        }
    }

    pub fn weekday(self, t: &LocalTime) -> &'static str {
        let day = usize::from(t.weekday % 7);
        match self {
            Self::En => WEEKDAYS_EN[day],
            Self::He => WEEKDAYS_HE[day],
        }
    }
}

/// The time and the AM/PM badge (empty in 24h).
pub fn format_time(t: &LocalTime, twelve_hour: bool) -> (String, &'static str) {
    if twelve_hour {
        let hour = match t.hour % 12 {
            0 => 12,
            h => h,
        };
        (format!("{hour}:{:02}", t.minute), if t.hour < 12 { "AM" } else { "PM" })
    } else {
        (format!("{:02}:{:02}", t.hour, t.minute), "")
    }
}
