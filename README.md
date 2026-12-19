# soomfon-datetime

A tiny StreamDock plugin that shows the current time and date on a key of a
[Soomfon Stream Controller](https://soomfon.com/products/soomfon-stream-controller-se-with-6-macro-keys-dashboard-customizable-lcd-buttons-white)
(or any device running Soomfon/HotSpot/Mirabox "Stream Controller" software —
they're the same plugin ecosystem under the hood).

The key shows three lines, matching the reference look: the **time** big at the top, the date (`Aug 6`) in the middle, and the full weekday name (`Thursday`) at the bottom. Refresh is once per minute on the minute boundary — no busy
per-second loop in the process, the display just updates when the minute
rolls over.

| 24-hour | 12-hour | Hebrew |
| --- | --- | --- |
| ![24h demo](docs/demo-24h.png) | ![12h demo](docs/demo-12h.png) | ![Hebrew demo](docs/demo-hebrew.png) |

- **24h (default)** — `18:13` / `Aug 6` / `Thursday`
- **12h** — `6:13 PM`: the time is just as big, with a small `PM` badge in the key's top-right corner (kept separate so it never crowds the time)
- **Language** — English (default) or Hebrew, for the date and weekday
  (Hebrew is drawn right to left)
- Format and language are chosen **per key** in the Property Inspector — put a
  24h clock and a 12h clock on the same device, each with its own settings
- Press the key to refresh right now (it otherwise waits for the minute)

## How it works

Stream Controller / StreamDock plugins are `.sdPlugin` folders dropped into
the app's `plugins` directory, using a protocol very close to Elgato's Stream
Deck SDK. This one:

1. Runs as a small Node.js process (`plugin/index.js`), launched by the app's
   bundled Node runtime via the `CodePathWin` + `Nodejs` manifest fields.
2. Formats the current time/date in pure JS (`plugin/clock.js` — the only
   plugin logic, unit-tested in `scripts/test-format.js`).
3. Renders the three lines onto the key's background image with a small PowerShell
   + `System.Drawing` script (`plugin/render.ps1`) — the device's native
   title overlay doesn't respect font size/position reliably on this
   controller type, so the plugin draws its own image and pushes the whole
   thing via `setImage` instead of `setTitle` (same trick the sibling
   `soomfon-*` plugins use).
4. Re-renders once per minute, scheduled for the next minute boundary
   (`msUntilNextMinute`), and immediately whenever a key appears or its
   settings change.

Everything is per-action-instance (`context`), so each key carries its own
12h/24h setting and they never interfere.

## Install

### 1. Get the plugin onto the device

1. Clone this repo (or download it).
2. Copy the `com.soomfondatetime.sdPlugin` folder into your Stream
   Controller plugins directory:
   `%APPDATA%\HotSpot\StreamDock\plugins\`
3. Install its one dependency:
   ```
   cd com.soomfondatetime.sdPlugin\plugin
   npm install
   ```
4. Restart Stream Controller.
5. Find **"Date & Time"** in the action list under the **Date & Time**
   category, and drag it onto a key slot.

### 2. Configure it

Open the key's settings panel (Property Inspector) and pick the **Time
format**: 24-hour (`18:13`) or 12-hour (`6:13 PM`), and the **Language**:
English or Hebrew.

## Requirements

- Windows (renders via PowerShell + System.Drawing)
- Stream Controller / StreamDock software with Node.js plugin support
  (bundles its own Node 20 runtime — no separate Node install needed for the
  app itself, but `npm install` at setup time needs Node/npm on your PATH)

## Development

- `node scripts/test-format.js` — pure formatting logic tests (no device)
- `node scripts/test-e2e.js` — boots the real plugin against a fake host and
  verifies it renders 24h/12h keys, honors per-key settings, and stops
  rendering keys that disappeared
- `node scripts/render-demos.js` — regenerates the README demo images
- `python scripts/gen-background.py` — regenerates `images/icon.png` (the
  dark base image the text is drawn on; requires Pillow)

## Known trade-offs

- The key refreshes once per minute (no live seconds). This is deliberate:
  a minute-resolution clock only needs one render per minute, and each
  render is a PowerShell + System.Drawing pass — doing that every second
  would keep a `powershell.exe` busy permanently for zero visible benefit.
- If something looks wrong, check
  `com.soomfondatetime.sdPlugin\plugin\log.txt` (created next to the plugin
  on first use) — it logs every render failure and the plugin's stderr.
  Render failures never crash the plugin or loop: a failed render logs and
  leaves the current image in place; the next minute tries again.

## License

MIT — see [LICENSE](LICENSE).
