// Date & Time plugin backend.
//
// Renders the current time (big) with the date below onto the key image and
// pushes it via setImage — the device's native title overlay ignores font
// size/position on this controller type, so we draw the text ourselves
// (same trick the sibling soomfon-* plugins use) with a PowerShell +
// System.Drawing render script.
//
// Refresh is once per minute, scheduled for the next minute boundary (never
// a busy 1s interval — a clock needs second resolution on the screen, not in
// the process). Each key has its own 12h/24h setting, applied per context.

const path = require('path');
const fs = require('fs');
const { spawnSync } = require('child_process');
const { Plugins, Actions, log } = require('./utils/plugin');
const { formatTime, formatDate, formatWeekday, isRtl, msUntilNextMinute } = require('./clock');

const BASE_IMAGE = path.join(__dirname, '..', 'images', 'icon.png');
const RENDER_SCRIPT = path.join(__dirname, 'render.ps1');
const RENDER_OUT = path.join(__dirname, '..', 'images', 'rendered.png');
// Use an absolute path to powershell.exe: the host may spawn this process
// with a minimal PATH that doesn't resolve the bare command.
const POWERSHELL = path.join(process.env.SystemRoot || 'C:\\Windows', 'System32', 'WindowsPowerShell', 'v1.0', 'powershell.exe');

const DEFAULTS = { timeFormat: '24h', language: 'en' };

function renderImage(time, ampm, date, weekday, rtl) {
  // Delete any previous output first so a failed/silent render can never be
  // mistaken for a fresh one — readFileSync below will just throw instead.
  fs.rmSync(RENDER_OUT, { force: true });
  const result = spawnSync(POWERSHELL, [
    '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', RENDER_SCRIPT,
    '-Time', time, '-AmPm', ampm, '-Date', date, '-Weekday', weekday, '-Rtl', rtl ? '1' : '0',
    '-BasePath', BASE_IMAGE, '-OutPath', RENDER_OUT,
  ], { windowsHide: true, timeout: 10_000 }); // never let a wedged powershell.exe block the plugin forever
  if (result.error || result.status !== 0) {
    throw new Error(`render.ps1 failed: status=${result.status} error=${result.error} stderr=${result.stderr?.toString()}`);
  }
  const png = fs.readFileSync(RENDER_OUT);
  return 'data:image/png;base64,' + png.toString('base64');
}

const plugin = new Plugins();

// context -> per-key settings (as last seen from willAppear/didReceiveSettings).
const contexts = new Map();

// Render one image per distinct timeFormat + language among the active keys and
// push it to every key with that look (keys that share a look share one render).
const lookOf = (s) => `${s.timeFormat}|${s.language}`;
function renderAll() {
  if (contexts.size === 0) return;
  const looks = new Map([...contexts.values()].map((s) => [lookOf(s), s]));
  const now = new Date();
  for (const [look, { timeFormat, language }] of looks) {
    const { text, ampm } = formatTime(now, timeFormat);
    const date = formatDate(now, language);
    const weekday = formatWeekday(now, language);
    let dataUrl;
    try {
      dataUrl = renderImage(text, ampm, date, weekday, isRtl(language));
    } catch (err) {
      log('renderAll: ' + err.message);
      return; // leave whatever image is already showing rather than guess
    }
    for (const [context, settings] of contexts) {
      if (lookOf(settings) === look) plugin.setImage(context, dataUrl);
    }
  }
}

let minuteTimer = null;
function scheduleNextMinute() {
  if (minuteTimer) clearTimeout(minuteTimer);
  // Reschedule from every tick (not a fixed interval) so drift can't push
  // renders past the boundary, and so a manual refresh never desyncs it.
  minuteTimer = setTimeout(() => {
    minuteTimer = null;
    renderAll();
    scheduleNextMinute();
  }, msUntilNextMinute());
}

plugin.clock = new Actions({
  _willAppear({ context, payload }) {
    // The host sends the persisted settings along with willAppear — honor
    // them immediately (didReceiveSettings may or may not follow).
    contexts.set(context, { ...DEFAULTS, ...(payload?.settings || {}) });
    renderAll();
    scheduleNextMinute();
  },
  _willDisappear({ context }) {
    contexts.delete(context);
  },
  // Settings changed in the Property Inspector (e.g. 12h <-> 24h).
  didReceiveSettings({ context, payload }) {
    contexts.set(context, { ...DEFAULTS, ...(payload?.settings || {}) });
    renderAll();
  },
  // Press the key to refresh right now (otherwise it waits for the minute).
  keyDown() {
    renderAll();
  },
});
