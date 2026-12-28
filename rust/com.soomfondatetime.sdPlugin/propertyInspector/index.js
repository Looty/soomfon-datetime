// Standard Elgato-style PI entry point: the host loads this HTML page and
// calls window.connectElgatoStreamDeckSocket(port, uuid, registerEvent, info, actionInfo).
// Same signature/order as the sibling soomfon-* plugins' PIs.

const DEFAULTS = { timeFormat: '24h', language: 'en' };

const $timeFormat = document.getElementById('timeFormat');
const $language = document.getElementById('language');

let ws = null;
let context = null;
let settings = { ...DEFAULTS };

function applySettings(newSettings) {
  settings = { ...DEFAULTS, ...newSettings };
  $timeFormat.value = settings.timeFormat;
  $language.value = settings.language;
}

function save() {
  if (!ws || ws.readyState !== WebSocket.OPEN) return;
  ws.send(JSON.stringify({ event: 'setSettings', context, payload: settings }));
}

$timeFormat.addEventListener('change', () => {
  settings.timeFormat = $timeFormat.value;
  save();
});

$language.addEventListener('change', () => {
  settings.language = $language.value;
  save();
});

function connectElgatoStreamDeckSocket(inPort, inUUID, inRegisterEvent, inInfo, inActionInfo) {
  context = inUUID;
  let actionInfo = {};
  try { actionInfo = JSON.parse(inActionInfo); } catch { }
  if (actionInfo?.payload?.settings) applySettings(actionInfo.payload.settings);

  ws = new WebSocket('ws://127.0.0.1:' + inPort);
  ws.onopen = () => {
    ws.send(JSON.stringify({ event: inRegisterEvent, uuid: inUUID }));
  };
  ws.onmessage = (e) => {
    const data = JSON.parse(e.data);
    if (data.event === 'didReceiveSettings') {
      applySettings(data.payload?.settings || {});
    }
  };
}

// Make it reachable as a global the same way action.js does (some hosts look
// up window.connectElgatoStreamDeckSocket explicitly rather than relying on
// the top-level function declaration alone).
window.connectElgatoStreamDeckSocket = connectElgatoStreamDeckSocket;
