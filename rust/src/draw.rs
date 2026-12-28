//! The key picture, laid out like the Node plugin's `render.ps1`.
//! Nothing drawing-related outlives a call.

use crate::{Look, clock};
use anyhow::Result;
use clock::LocalTime;
use deck_plugin_sdk::render::{Align, Bitmap, Canvas, Color, Rect, TextStyle};
use std::path::Path;

/// The size of `images/icon.png`, the background.
pub const SIZE: u32 = 144;

/// The old layout was tuned with GDI+ `MeasureString`, which reports lines wider than DirectWrite:
/// a little per glyph, plus this many ems around them. Both measured on Segoe UI Bold.
const GDI_SCALE: f32 = 1.035;
const GDI_PADDING: f32 = 0.3;

fn pixels(points: f32) -> f32 {
    points * 96.0 / 72.0
}

/// One line centred in `band` as GDI+ placed it: it sits higher than DirectWrite by `rise` ems,
/// and is cut off at the band's edges (descenders of the big date line included).
fn line(canvas: &mut Canvas, text: &str, band: Rect, rise: f32, style: &TextStyle) {
    canvas.push_clip(band);
    canvas.text(text, Rect { y: band.y - style.size * rise, ..band }, style);
    canvas.pop_clip();
}

/// The script's loop: from `start` points down in steps of 2 until the line fits `max_width`.
fn fit(canvas: &mut Canvas, text: &str, style: &mut TextStyle, start: u16, min: u16, max_width: f32) -> u16 {
    let mut points = start;
    loop {
        style.size = pixels(points.into());
        let width = canvas.measure(text, style).0 * GDI_SCALE + style.size * GDI_PADDING;
        if width <= max_width || points <= min {
            return points;
        }
        points -= 2;
    }
}

/// `data:image/png;base64,...` for one look at one moment.
pub fn data_url(t: &LocalTime, look: Look, icon: &Path) -> Result<String> {
    let mut canvas = Canvas::new(SIZE, SIZE)?;
    let w = SIZE as f32;
    let h = SIZE as f32;
    canvas.clear(Color::BLACK);
    // A missing or broken icon leaves the black background.
    if let Some(base) = std::fs::read(icon).ok().and_then(|bytes| Bitmap::decode(&bytes).ok()) {
        canvas.image(&base, Rect::new(0.0, 0.0, w, h), 1.0);
    }
    let (time, ampm) = clock::format_time(t, look.twelve_hour);

    let mut style = TextStyle::default();
    let time_points = fit(&mut canvas, &time, &mut style, 60, 18, w * 0.94);
    line(&mut canvas, &time, Rect::new(0.0, h * 0.20, w, h * 0.32), 0.07, &style);

    if !ampm.is_empty() {
        let badge = TextStyle {
            size: pixels((f32::from(time_points) * 0.42).round_ties_even()),
            color: Color::rgb(220, 220, 220),
            align: Align::End,
            ..TextStyle::default()
        };
        let right = w * 0.98 - badge.size * GDI_PADDING / 2.0;
        line(&mut canvas, ampm, Rect::new(w * 0.58, h * 0.04, right - w * 0.58, h * 0.16), 0.07, &badge);
    }

    let rtl = look.language.is_rtl();
    // The last number is how far a Latin line sits below the old layout: the date's "p" and "g"
    // reach 8 px into where the weekday's capitals were.
    let lines = [
        (look.language.date(t), 26, 235, 0.50, 0.92, 0.0),
        (look.language.weekday(t).to_string(), 22, 215, 0.66, 0.95, 8.0),
    ];
    for (text, start, grey, top, budget, drop) in lines {
        let mut style = TextStyle { color: Color::rgb(grey, grey, grey), rtl, ..TextStyle::default() };
        fit(&mut canvas, &text, &mut style, start, 14, w * budget);
        let band = Rect::new(0.0, h * top, w, h * 0.16);
        if rtl {
            line(&mut canvas, &text, band, 0.04, &style);
        } else {
            // Not clipped to the band, which would cut the descenders off.
            canvas.text(&text, Rect { y: band.y + drop - style.size * 0.04, ..band }, &style);
        }
    }
    canvas.data_url()
}
