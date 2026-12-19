// End-to-end test: simulates the Stream Controller host to verify the plugin
// actually renders keys and pushes images over the websocket bridge.
// Run:  node scripts/test-e2e.js   (requires the plugin's node_modules: ws)
const assert = require('assert');
const { spawn } = require('child_process');
const fs = require('fs');
const path = require('path');
const { WebSocketServer } = require('../com.soomfondatetime.sdPlugin/plugin/node_modules/ws');

const PLUGIN_DIR = path.resolve(__dirname, '..', 'com.soomfondatetime.sdPlugin', 'plugin');
const ACTION = 'com.soomfondatetime.clock';

const sent = []; // every message the plugin sends to the (fake) host
let wss;

function waitFor(predicate, ms = 15000) {
  const start = Date.now();
  return new Promise((resolve, reject) => {
    const tick = () => {
      if (predicate()) return resolve();
      if (Date.now() - start > ms) return reject(new Error('timed out waiting for plugin message'));
      setTimeout(tick, 50);
    };
    tick();
  });
}

(async () => {
  wss = new WebSocketServer({ host: '127.0.0.1', port: 0 });
  await new Promise((resolve) => wss.on('listening', resolve));
  const port = wss.address().port;
  let client = null;
  wss.on('connection', (ws) => {
    client = ws;
    ws.on('message', (raw) => {
      const data = JSON.parse(raw.toString());
      sent.push(data);
      if (data.event === 'setImage') { /* host just records it */ }
    });
  });

  const child = spawn('node', [
    'index.js', '-port', String(port), '-pluginUUID', 'test.plugin.uuid',
    '-registerEvent', 'registerPlugin', '-info', '{}',
  ], { cwd: PLUGIN_DIR, windowsHide: true, stdio: ['ignore', 'ignore', 'pipe'] });
  let stderr = '';
  child.stderr.on('data', (d) => { stderr += d; });

  try {
    // 1. registration handshake
    await waitFor(() => sent.some((m) => m.event === 'registerPlugin' && m.uuid === 'test.plugin.uuid'));

    // 2. a key appears with 24h settings -> expect an image pushed for it
    client.send(JSON.stringify({ action: ACTION, event: 'willAppear', context: 'ctx-24h', payload: { settings: { timeFormat: '24h' } } }));
    await waitFor(() => sent.some((m) => m.event === 'setImage' && m.context === 'ctx-24h'));
    const img24 = sent.find((m) => m.event === 'setImage' && m.context === 'ctx-24h').payload.image;
    assert(img24.startsWith('data:image/png;base64,'), 'setImage should carry a PNG data URL');
    const png24 = Buffer.from(img24.slice('data:image/png;base64,'.length), 'base64');
    // PNG header: 89 50 4E 47 0D 0A 1A 0A then IHDR width/height
    assert.strictEqual(png24.readUInt32BE(16), 144, 'image width should be 144');
    assert.strictEqual(png24.readUInt32BE(20), 144, 'image height should be 144');

    // 3. a second key with 12h settings -> different image
    client.send(JSON.stringify({ action: ACTION, event: 'willAppear', context: 'ctx-12h', payload: { settings: { timeFormat: '12h' } } }));
    await waitFor(() => sent.some((m) => m.event === 'setImage' && m.context === 'ctx-12h'));
    const img12 = sent.find((m) => m.event === 'setImage' && m.context === 'ctx-12h').payload.image;
    assert.notStrictEqual(img12, img24, '12h render must differ from 24h render');

    // 3b. a Hebrew key with the same time format gets its own image
    client.send(JSON.stringify({ action: ACTION, event: 'willAppear', context: 'ctx-he', payload: { settings: { timeFormat: '12h', language: 'he' } } }));
    await waitFor(() => sent.some((m) => m.event === 'setImage' && m.context === 'ctx-he'));
    const imgHe = sent.find((m) => m.event === 'setImage' && m.context === 'ctx-he').payload.image;
    assert.notStrictEqual(imgHe, img12, 'Hebrew render must differ from English render');
    client.send(JSON.stringify({ action: ACTION, event: 'willDisappear', context: 'ctx-he' }));

    // 4. settings change on the 24h key -> it should be re-rendered as 12h too
    client.send(JSON.stringify({ action: ACTION, event: 'didReceiveSettings', context: 'ctx-24h', payload: { settings: { timeFormat: '12h' } } }));
    await waitFor(() => {
      const imgs = sent.filter((m) => m.event === 'setImage' && m.context === 'ctx-24h');
      return imgs.length >= 2 && imgs[imgs.length - 1].payload.image === img12;
    });

    // 5. disappearing key stops it from being re-rendered: press (keyDown) after
    //    removal must NOT push another image for ctx-24h
    client.send(JSON.stringify({ action: ACTION, event: 'willDisappear', context: 'ctx-24h' }));
    const countBefore = sent.filter((m) => m.event === 'setImage' && m.context === 'ctx-24h').length;
    client.send(JSON.stringify({ action: ACTION, event: 'keyDown', context: 'ctx-24h' }));
    await new Promise((r) => setTimeout(r, 600)); // give any stray render time to arrive
    const countAfter = sent.filter((m) => m.event === 'setImage' && m.context === 'ctx-24h').length;
    assert.strictEqual(countAfter, countBefore, 'disappeared key must not be re-rendered');

    // 6. a render failure must not kill the plugin (README promises this):
    //    hide render.ps1, trigger a render, then confirm the plugin still
    //    responds to a brand-new key once the script is back.
    const renderPs1 = path.join(PLUGIN_DIR, 'render.ps1');
    fs.renameSync(renderPs1, renderPs1 + '.bak');
    try {
      client.send(JSON.stringify({ action: ACTION, event: 'keyDown', context: 'ctx-12h' }));
      await new Promise((r) => setTimeout(r, 1500)); // give the failing render time to happen + log
    } finally {
      fs.renameSync(renderPs1 + '.bak', renderPs1);
    }
    client.send(JSON.stringify({ action: ACTION, event: 'willAppear', context: 'ctx-after-fail', payload: { settings: { timeFormat: '24h' } } }));
    await waitFor(() => sent.some((m) => m.event === 'setImage' && m.context === 'ctx-after-fail'));

    console.log('test-e2e.js: plugin booted, registered, rendered 24h + 12h keys (144x144 PNGs), handled settings change, stopped rendering disappeared keys, survived a render failure');
  } finally {
    child.kill();
    wss.close();
    if (stderr) console.error('plugin stderr:\n' + stderr);
  }
})().catch((err) => {
  console.error('test-e2e.js FAILED:', err.message);
  process.exit(1);
});
