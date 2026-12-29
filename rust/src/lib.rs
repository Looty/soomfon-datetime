//! Date & Time key: big time, date, weekday. Redrawn on the minute, on press and on settings changes.

pub mod clock;
pub mod draw;

use clock::{Language, LocalTime};
use deck_plugin_sdk::{Host, Settings, ToPlugin, log};
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

/// How one key wants to be drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    pub twelve_hour: bool,
    pub language: Language,
}

impl Look {
    pub fn from_settings(settings: &Settings) -> Self {
        let text = |key| settings.get(key).and_then(|v| v.as_str());
        Self { twelve_hour: text("timeFormat") == Some("12h"), language: Language::from_setting(text("language")) }
    }
}

/// The visible keys and the minute they were last drawn for.
#[derive(Default)]
pub struct State {
    keys: HashMap<String, Look>,
    drawn: Option<(u16, u16, u16, u16, u16)>,
}

impl State {
    /// True if the event asks for a redraw right now.
    pub fn handle(&mut self, event: ToPlugin) -> bool {
        match event {
            ToPlugin::WillAppear { context, payload, .. } | ToPlugin::DidReceiveSettings { context, payload, .. } => {
                self.keys.insert(context, Look::from_settings(&payload.settings));
                true
            }
            ToPlugin::WillDisappear { context, .. } => {
                self.keys.remove(&context);
                false
            }
            ToPlugin::KeyDown { .. } | ToPlugin::SystemDidWakeUp => true,
            _ => false,
        }
    }

    /// The shown minute differs from the drawn one, in either direction.
    pub fn stale(&self, now: &LocalTime) -> bool {
        !self.keys.is_empty() && self.drawn != Some(now.shown())
    }

    /// How long to wait for an event; `None` with nothing on screen. Never more than a second:
    /// a long wait would sleep through a clock change or a suspend.
    pub fn wait(&self, now: &LocalTime) -> Option<Duration> {
        (!self.keys.is_empty()).then(|| now.until_next_minute().min(Duration::from_secs(1)))
    }

    /// `(context, image)` for every key, one render per distinct look. A failed render leaves
    /// that key as it is until the next minute.
    pub fn draw(
        &mut self,
        now: &LocalTime,
        mut render: impl FnMut(&LocalTime, Look) -> anyhow::Result<String>,
    ) -> Vec<(String, String)> {
        if self.keys.is_empty() {
            return Vec::new();
        }
        self.drawn = Some(now.shown());
        let mut images: Vec<(Look, Option<String>)> = Vec::new();
        let mut out = Vec::with_capacity(self.keys.len());
        for (context, &look) in &self.keys {
            if !images.iter().any(|(l, _)| *l == look) {
                let image = render(now, look).map_err(|e| log(&format!("render: {e:#}"))).ok();
                images.push((look, image));
            }
            if let Some(image) = images.iter().find(|(l, _)| *l == look).and_then(|(_, i)| i.clone()) {
                out.push((context.clone(), image));
            }
        }
        out
    }
}

/// Runs until the host goes away.
pub fn run(host: Host, events: Receiver<ToPlugin>) {
    let icon = deck_plugin_sdk::plugin_dir().join("images").join("icon.png");
    let mut state = State::default();
    loop {
        let first = match state.wait(&LocalTime::now()) {
            Some(wait) => match events.recv_timeout(wait) {
                Ok(event) => Some(event),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return,
            },
            None => match events.recv() {
                Ok(event) => Some(event),
                Err(_) => return,
            },
        };
        // A burst of events (a scene appearing) costs one redraw.
        let mut forced = false;
        for event in first.into_iter().chain(events.try_iter()) {
            forced |= state.handle(event);
        }
        let now = LocalTime::now();
        if forced || state.stale(&now) {
            for (context, image) in state.draw(&now, |t, look| draw::data_url(t, look, &icon)) {
                host.set_image(&context, &image);
            }
            // About half the process's memory, for a few ms on the next minute's redraw.
            deck_plugin_sdk::render::release();
        }
    }
}
