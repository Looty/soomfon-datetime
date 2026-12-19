// Renders the README/demo images (docs/demo-*.png) from the plugin icon,
// exactly like the plugin does at runtime.
// Run:  node scripts/render-demos.js
const { spawnSync } = require('child_process');
const fs = require('fs');
const path = require('path');

const root = path.resolve(__dirname, '..');
const plugin = path.join(root, 'com.soomfondatetime.sdPlugin', 'plugin');
const image = path.join(root, 'com.soomfondatetime.sdPlugin', 'images', 'icon.png');
const powershell = path.join(process.env.SystemRoot || 'C:\\Windows', 'System32', 'WindowsPowerShell', 'v1.0', 'powershell.exe');
fs.mkdirSync(path.join(root, 'docs'), { recursive: true });

for (const [file, time, ampm, date, weekday, rtl] of [
  ['demo-24h.png', '18:13', '', 'Aug 6', 'Thursday', '0'],
  ['demo-12h.png', '6:13', 'PM', 'Aug 6', 'Thursday', '0'],
  ['demo-hebrew.png', '18:13', '', '6 באוגוסט', 'יום חמישי', '1'],
]) {
  const output = path.join(root, 'docs', file);
  const result = spawnSync(powershell, [
    '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', path.join(plugin, 'render.ps1'),
    '-Time', time, '-AmPm', ampm, '-Date', date, '-Weekday', weekday, '-BasePath', image, '-OutPath', output, '-Rtl', rtl,
  ]);
  if (result.error || result.status !== 0) throw new Error(result.stderr?.toString() || result.error);
  console.log('wrote', output);
}
