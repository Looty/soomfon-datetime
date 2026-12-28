//! The cases of `scripts/test-format.js`, then scheduling and event handling.

use soomfon_datetime::clock::{Language, LocalTime, format_time};
use soomfon_datetime::{Look, State};
use deck_plugin_sdk::{ActionPayload, ToPlugin, serde_json};
use std::time::Duration;

fn at(year: u16, month: u16, day: u16, hour: u16, minute: u16) -> LocalTime {
    // Sakamoto's day-of-week, so the tests don't have to spell it out.
    let offsets = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if month < 3 { year - 1 } else { year };
    let weekday = (y + y / 4 - y / 100 + y / 400 + offsets[usize::from(month - 1)] + day) % 7;
    LocalTime { year, month, day, weekday, hour, minute, second: 0, millis: 0 }
}

fn time(hour: u16, minute: u16, twelve: bool) -> (String, &'static str) {
    format_time(&at(2026, 8, 6, hour, minute), twelve)
}

#[test]
fn time_24h() {
    assert_eq!(time(18, 13, false), ("18:13".into(), ""));
    assert_eq!(time(0, 5, false), ("00:05".into(), ""));
    assert_eq!(time(9, 0, false), ("09:00".into(), ""));
}

#[test]
fn time_12h() {
    assert_eq!(time(18, 13, true), ("6:13".into(), "PM"));
    assert_eq!(time(6, 13, true), ("6:13".into(), "AM"));
    assert_eq!(time(12, 0, true), ("12:00".into(), "PM"));
    assert_eq!(time(0, 0, true), ("12:00".into(), "AM"));
    assert_eq!(time(9, 5, true), ("9:05".into(), "AM"));
    assert_eq!(time(11, 59, true), ("11:59".into(), "AM"));
    assert_eq!(time(12, 59, true), ("12:59".into(), "PM"));
    assert_eq!(time(13, 0, true), ("1:00".into(), "PM"));
    assert_eq!(time(23, 59, true), ("11:59".into(), "PM"));
    assert_eq!(time(0, 59, true), ("12:59".into(), "AM"));
}

#[test]
fn date_and_weekday() {
    let en = Language::En;
    assert_eq!(en.date(&at(2026, 8, 6, 18, 13)), "Aug 6");
    assert_eq!(en.date(&at(2026, 1, 1, 0, 0)), "Jan 1");
    assert_eq!(en.date(&at(2026, 12, 31, 23, 59)), "Dec 31");
    assert_eq!(en.weekday(&at(2026, 8, 6, 18, 13)), "Thursday");
    assert_eq!(en.weekday(&at(2026, 1, 1, 0, 0)), "Thursday");
    assert_eq!(en.weekday(&at(2026, 12, 31, 23, 59)), "Thursday");
    assert_eq!(en.weekday(&at(2026, 1, 4, 12, 0)), "Sunday");
}

#[test]
fn hebrew_and_fallback() {
    let he = Language::from_setting(Some("he"));
    assert_eq!(he.date(&at(2026, 8, 6, 18, 13)), "6 באוגוסט");
    assert_eq!(he.weekday(&at(2026, 8, 6, 18, 13)), "יום חמישי");
    assert_eq!(he.weekday(&at(2026, 1, 3, 12, 0)), "יום שבת");
    assert!(he.is_rtl());
    assert!(!Language::En.is_rtl());
    assert_eq!(Language::from_setting(Some("xx")).date(&at(2026, 8, 6, 18, 13)), "Aug 6");
    assert_eq!(Language::from_setting(None), Language::En);
}

/// Lowest row of the key with text on it.
fn lowest_ink(t: &LocalTime, language: Language) -> usize {
    use base64::Engine;
    use deck_plugin_sdk::render::{Bitmap, Canvas, Rect};
    let look = Look { twelve_hour: false, language };
    // No icon: a plain black background.
    let url = soomfon_datetime::draw::data_url(t, look, std::path::Path::new("none")).unwrap();
    let png = base64::engine::general_purpose::STANDARD.decode(url.split_once(',').unwrap().1).unwrap();
    let mut canvas = Canvas::new(144, 144).unwrap();
    canvas.image(&Bitmap::decode(&png).unwrap(), Rect::new(0.0, 0.0, 144.0, 144.0), 1.0);
    let px = canvas.rgba().unwrap();
    (0..144).rev().find(|y| (0..144).any(|x| px.data[(y * 144 + x) * 4] > 48)).unwrap()
}

#[test]
fn english_descenders_are_whole_and_hebrew_stays_put() {
    // "Sep", "Tuesday": p and y hang below the line.
    let t = at(2026, 9, 29, 20, 8);
    let low = lowest_ink(&t, Language::En);
    assert!((130..=134).contains(&low), "tail of the y is cut off: ink ends at row {low}");
    assert!(lowest_ink(&t, Language::He) < 118);
}

#[test]
fn next_minute() {
    let ms = |second, millis| LocalTime { second, millis, ..at(2026, 8, 6, 18, 13) }.until_next_minute();
    assert_eq!(ms(0, 0), Duration::from_millis(60_120));
    assert_eq!(ms(59, 900), Duration::from_millis(220));
    assert_eq!(ms(30, 500), Duration::from_millis(29_620));
}

fn appear(context: &str, settings: &str) -> ToPlugin {
    let payload = ActionPayload { settings: serde_json::from_str(settings).unwrap(), ..Default::default() };
    ToPlugin::WillAppear { action: "a".into(), context: context.into(), device: "d".into(), payload }
}

fn gone(context: &str) -> ToPlugin {
    ToPlugin::WillDisappear { action: "a".into(), context: context.into(), device: "d".into(), payload: Default::default() }
}

#[test]
fn redraws_when_the_shown_minute_changes() {
    let mut state = State::default();
    let now = LocalTime { second: 30, ..at(2026, 8, 6, 18, 13) };
    assert_eq!(state.wait(&now), None, "nothing on screen: no timer");
    assert!(!state.stale(&now));
    assert!(state.handle(appear("k", "{}")));
    assert_eq!(state.draw(&now, |_, _| Ok("img".into())).len(), 1);
    assert!(!state.stale(&LocalTime { second: 59, ..now }));
    assert!(state.stale(&at(2026, 8, 6, 18, 14)), "next minute");
    assert!(state.stale(&at(2026, 8, 6, 17, 13)), "clock or time zone moved back");
    assert!(state.stale(&at(2026, 8, 7, 18, 13)), "same time, another day");
    assert_eq!(state.wait(&now), Some(Duration::from_secs(1)), "never sleeps through a suspend");
    let late = LocalTime { second: 59, millis: 900, ..now };
    assert_eq!(state.wait(&late), Some(Duration::from_millis(220)));
    assert!(!state.handle(gone("k")));
    assert_eq!(state.wait(&now), None);
}

#[test]
fn keys_that_look_alike_share_a_render() {
    let mut state = State::default();
    state.handle(appear("a", r#"{"timeFormat":"12h","language":"he"}"#));
    state.handle(appear("b", r#"{"timeFormat":"12h","language":"he","extra":1}"#));
    state.handle(appear("c", r#"{"timeFormat":24,"language":null}"#));
    let mut looks = Vec::new();
    let out = state.draw(&at(2026, 8, 6, 18, 13), |_, look| {
        looks.push(look);
        Ok(format!("{look:?}"))
    });
    assert_eq!(out.len(), 3);
    assert_eq!(looks.len(), 2);
    assert!(looks.contains(&Look::default()), "bad values fall back to 24h English");
    assert!(looks.contains(&Look { twelve_hour: true, language: Language::He }));
}

#[test]
fn which_events_redraw() {
    let mut state = State::default();
    let key = || ToPlugin::KeyDown { action: "a".into(), context: "k".into(), device: "d".into(), payload: Default::default() };
    assert!(state.handle(key()));
    assert!(state.handle(ToPlugin::SystemDidWakeUp));
    assert!(!state.handle(ToPlugin::Unknown));
    assert!(state.draw(&at(2026, 8, 6, 18, 13), |_, _| Ok(String::new())).is_empty());
}
